//! Bộ lập lịch nền: chạy các nguồn Google Sheet đã đến hạn theo chu kỳ Admin đặt (Cài đặt → Nguồn dữ liệu).
//!
//! Cách chạy: vòng lặp một luồng; mỗi lượt lấy khóa tư vấn của Postgres (để nhiều bản cùng chạy không đồng bộ chồng nhau),
//! chạy lần lượt các nguồn đến hạn, rồi ngủ đến lần đến hạn sớm nhất (15 giây đến 10 phút). Khi Admin đổi chu kỳ thì `wake()`
//! đánh thức vòng lặp. Không nguồn nào có lịch thì chỉ kiểm tra 10 phút một lần.
//!
//! Giới hạn cần biết: chỉ chạy khi tiến trình máy chủ đang chạy. Nơi chạy tự ngủ khi không có truy cập (như gói miễn phí của
//! Render) thì lịch tạm dừng, và các nguồn quá hạn được chạy bù ngay khi máy chủ thức dậy.

use std::time::Duration;

use sqlx::types::Uuid;
use sqlx::PgPool;
use tokio::sync::Notify;

use super::sync_schedule::{self, clamp_wait};

static WAKE: Notify = Notify::const_new();

/// Khóa tư vấn Postgres dành cho bộ lập lịch (giá trị tùy ý, cố định).
const LOCK_KEY: i64 = 7_310_221;
/// Mỗi nguồn được chạy tối đa bấy nhiêu giây (đọc sheet + ghi database).
const RUN_TIMEOUT: Duration = Duration::from_secs(180);

pub fn wake() {
    WAKE.notify_one();
}

pub fn spawn(pool: PgPool) {
    tokio::spawn(async move {
        // Đợi vài giây cho máy chủ lên hẳn rồi mới chạy lượt đầu
        tokio::time::sleep(Duration::from_secs(20)).await;
        loop {
            let wait = tick(&pool).await;
            tokio::select! {
                _ = tokio::time::sleep(wait) => {}
                _ = WAKE.notified() => {}
            }
        }
    });
}

/// Một lượt: trả về thời gian chờ trước lượt sau.
pub async fn tick(pool: &PgPool) -> Duration {
    let mut conn = match pool.acquire().await {
        Ok(c) => c,
        Err(e) => {
            tracing::warn!("lập lịch: chưa lấy được kết nối database: {e}");
            return Duration::from_secs(60);
        }
    };
    let got: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock($1)").bind(LOCK_KEY).fetch_one(&mut *conn).await.unwrap_or(false);
    if !got {
        return Duration::from_secs(60);
    }

    run_due_sources(pool).await;
    crate::sua_chua::sync::tick(pool).await;
    crate::ho_so::sync::tick(pool).await;
    let wait = next_wait(pool).await;

    let _ = sqlx::query("SELECT pg_advisory_unlock($1)").bind(LOCK_KEY).execute(&mut *conn).await;
    wait
}

async fn next_wait(pool: &PgPool) -> Duration {
    let a = sync_schedule::secs_until_next(pool).await.ok().flatten();
    let b = crate::sua_chua::sync::secs_until_next(pool).await;
    let c = crate::ho_so::sync::secs_until_next(pool).await;
    clamp_wait([a, b, c].into_iter().flatten().reduce(f64::min))
}

async fn run_due_sources(pool: &PgPool) {
    let due = match sync_schedule::due(pool).await {
        Ok(d) => d,
        Err(e) => {
            tracing::warn!("lập lịch: không đọc được danh sách đến hạn: {e}");
            return;
        }
    };
    if due.is_empty() {
        return;
    }
    let actor = match sync_schedule::system_actor(pool).await {
        Ok(Some(a)) => a,
        _ => {
            tracing::warn!("lập lịch: chưa có tài khoản Admin để ghi nhật ký, bỏ qua lượt này");
            return;
        }
    };
    for (id, kind, label) in due {
        let res = tokio::time::timeout(RUN_TIMEOUT, run_one(pool, actor, id, &kind)).await;
        let (ok, msg) = match res {
            Ok(Some(r)) => r,
            Ok(None) => {
                // Same data kind is being synced elsewhere: leave the source due, retry next round, record nothing.
                tracing::info!("tự đồng bộ \"{label}\" ({kind}): đang đồng bộ ở nơi khác, để lượt sau");
                continue;
            }
            Err(_) => (false, "Quá thời gian chờ (hơn 3 phút).".to_string()),
        };
        tracing::info!("tự đồng bộ \"{label}\" ({kind}): {} - {msg}", if ok { "ok" } else { "lỗi" });
        note_skipped(&kind, &label, ok, &msg);
        sync_schedule::record(pool, id, ok, &msg, true).await;
    }
}

/// E3 (a): lượt tự đồng bộ của nhóm đã chuyển gặp lỗi database thì ghi câu báo ở mục D;
/// lượt sau chạy xong thì xóa câu báo.
fn note_skipped(kind: &str, label: &str, ok: bool, msg: &str) {
    use crate::server::databases::{checks, lookup};
    let code = match kind {
        "equipment" => lookup::THIET_BI,
        "maintenance_log" => lookup::BAO_TRI,
        "repair_log" => lookup::SUA_CHUA,
        k if crate::nang_luong::cot::la_nang_luong(k) => "so_lieu_nang_luong",
        crate::api::du_lieu_chung::KIND => crate::server::du_lieu_chung::NHOM,
        _ => return,
    };
    let db_error = msg.starts_with("Lỗi database") || msg.contains("chỉ xem") || msg.contains("Quá thời gian");
    if ok {
        checks::set_skipped(code, label, None);
    } else if db_error {
        checks::set_skipped(code, &format!("Tự đồng bộ «{label}»"), Some(msg.to_string()));
    }
}

/// Chạy một nguồn như khi Admin bấm "Đồng bộ app" rồi lưu. Trả về (thành công?, câu mô tả);
/// `None` = đang có lượt đồng bộ khác giữ khoá (không phải lỗi, để lượt sau).
pub async fn run_one(pool: &PgPool, actor: Uuid, id: Uuid, kind: &str) -> Option<(bool, String)> {
    use crate::server::sheet_sync::db::{fetch, run_labeled, RunOpts, SyncError};
    use crate::server::sheet_sources;

    let summary = |p: &crate::api::sheet_sync::SyncPreview| {
        if p.ok {
            (true, p.summary_line())
        } else if !p.confirm_reason.is_empty() {
            // Large change: the scheduler never confirms by itself, so it stops until an admin syncs by hand.
            (false, format!("Lượt tự động dừng: {} Hãy đồng bộ tay và xác nhận.", p.message))
        } else {
            (false, p.message.clone())
        }
    };
    if kind == "banquet" {
        let src = match sheet_sources::get(pool, id).await {
            Ok(Some(s)) => s,
            Ok(None) => return Some((false, "Không tìm thấy nguồn".to_string())),
            Err(e) => return Some((false, format!("Lỗi database: {e}"))),
        };
        let values = match fetch(&src).await {
            Ok(v) => v,
            Err(SyncError::Blocked(m)) => {
                crate::server::source_issues::record_unreadable(pool, &src, true, true, &m).await;
                return Some((false, m));
            }
            Err(SyncError::Db(e)) => return Some((false, format!("Lỗi database: {e}"))),
            // `fetch` only reads Google and never takes the lock; arm kept for exhaustiveness.
            Err(SyncError::Busy) => return None,
        };
        crate::server::source_issues::ensure_gid(pool, &src, false).await;
        return match crate::event_visual::sync::run_rows_as(pool, actor, &src, values, true, true).await {
            Ok(p) => Some(summary(&p)),
            Err(SyncError::Busy) => None,
            Err(e) => Some((false, e.to_string())),
        };
    }
    let chung = kind == crate::api::du_lieu_chung::KIND;
    if chung || crate::nang_luong::cot::la_nang_luong(kind) {
        let src = match sheet_sources::get(pool, id).await {
            Ok(Some(s)) => s,
            Ok(None) => return Some((false, "Không tìm thấy nguồn".to_string())),
            Err(e) => return Some((false, format!("Lỗi database: {e}"))),
        };
        let ket_qua = if chung {
            crate::server::du_lieu_chung::dong_bo::chay_nguon(pool, actor, &src, true, false, true).await
        } else {
            crate::nang_luong::sync::chay_nguon(pool, actor, &src, true, false, true).await
        };
        return match ket_qua {
            Ok(p) => Some(summary(&p)),
            Err(SyncError::Busy) => None,
            Err(e) => Some((false, e.to_string())),
        };
    }
    match run_labeled(pool, actor, id, &RunOpts::auto(), true).await {
        Ok(p) => Some(summary(&p)),
        Err(SyncError::Busy) => None,
        Err(e) => Some((false, e.to_string())),
    }
}
