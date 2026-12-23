//! `GET /events/xuat?format=xlsx|csv&loai=thang&y=2026&m=12` hoặc `&loai=tuan&y=2026&w=51`: xuất Lịch tiệc tháng / tuần.
//! Quyền: `events.export` (lớp chặn theo đường dẫn, `apps.rs`) và quyền xem đúng trang đó (kiểm ở đây).

use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use serde::Deserialize;

use crate::api::export::ExportParams;
use crate::event_visual::api::{BeoWeek, PartTiles, PartyMonth};
use crate::event_visual::stage_text::stage_caption;
use crate::server::export::{audit::DATASET_EVENTS, http as export, Table};

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ExportQuery {
    format: String,
    loai: String,
    y: Option<i32>,
    m: Option<u32>,
    w: Option<u32>,
}

fn buoi(sang: bool) -> String {
    if sang { "Sáng" } else { "Chiều" }.to_string()
}

fn lech(skew: Option<&str>) -> String {
    match skew {
        Some("left") => "Lệch trái",
        Some("right") => "Lệch phải",
        _ => "",
    }
    .to_string()
}

/// yyyy-mm-dd -> dd/mm/yyyy
fn ngay(iso: &str) -> String {
    let mut p = iso.splitn(3, '-');
    match (p.next(), p.next(), p.next()) {
        (Some(y), Some(m), Some(d)) => format!("{d}/{m}/{y}"),
        _ => iso.to_string(),
    }
}

fn tam(t: Option<&PartTiles>) -> String {
    let Some(t) = t else { return String::new() };
    let (a, b) = stage_caption(t);
    [t.size.as_str(), a.as_str(), b.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · ")
}

fn bang(ten: &str, tieu_de: String, cot: &[(&str, f64)], rows: Vec<Vec<String>>, so: Vec<usize>) -> Table {
    Table {
        sheet_name: ten.to_string(),
        preamble: vec![vec![tieu_de]],
        headers: cot.iter().map(|c| c.0.to_string()).collect(),
        rows,
        widths: cot.iter().map(|c| c.1).collect(),
        centered_from: None,
        number_cols: so,
    }
}

pub fn bang_thang(pm: &PartyMonth) -> Table {
    let cot = [
        ("NGÀY", 13.0),
        ("GIỜ", 16.0),
        ("BUỔI", 9.0),
        ("TIỆC", 42.0),
        ("TÊN DỰ KIẾN", 42.0),
        ("SẢNH", 18.0),
        ("CHI TIẾT SẢNH", 24.0),
        ("SỐ KHÁCH", 11.0),
        ("PHIẾU BEO", 12.0),
        ("SÂN KHẤU", 14.0),
    ];
    let rows = pm
        .parties
        .iter()
        .map(|p| {
            vec![
                ngay(&p.date),
                p.time_text.clone(),
                buoi(p.morning),
                p.name.clone(),
                p.planned_name.clone(),
                p.hall_label.clone(),
                p.hall_detail.clone(),
                p.guests.to_string(),
                if p.beo.is_some() { "Có" } else { "Chưa có" }.to_string(),
                lech(p.skew.as_deref()),
            ]
        })
        .collect();
    bang("Lịch tiệc tháng", format!("Lịch tiệc tháng {}/{}", pm.month.month, pm.month.year), &cot, rows, vec![7])
}

pub fn bang_tuan(w: &BeoWeek) -> Table {
    let cot = [
        ("NGÀY", 13.0),
        ("THỨ", 9.0),
        ("GIỜ", 16.0),
        ("BUỔI", 9.0),
        ("TIỆC", 46.0),
        ("SẢNH", 18.0),
        ("CHI TIẾT SẢNH", 24.0),
        ("SÂN KHẤU", 40.0),
        ("CATWALK", 40.0),
        ("GHI CHÚ SÂN KHẤU", 20.0),
    ];
    let mut days: Vec<_> = w.days.iter().collect();
    days.sort_by(|a, b| a.date.cmp(&b.date));
    let rows = days
        .into_iter()
        .flat_map(|d| {
            d.cards.iter().map(|c| {
                vec![
                    ngay(&d.date),
                    d.label.clone(),
                    c.time.clone(),
                    buoi(c.morning),
                    c.title.clone(),
                    c.hall_label.clone(),
                    c.hall_detail.clone(),
                    tam(c.tiles.stage.as_ref()),
                    tam(c.tiles.catwalk.as_ref()),
                    lech(c.skew.as_deref()),
                ]
            })
        })
        .collect();
    bang("Lịch tiệc tuần", format!("Lịch tiệc tuần {} · {} – {}", w.week, w.from, w.to), &cot, rows, Vec::new())
}

pub async fn export_handler(Query(q): Query<ExportQuery>, headers: HeaderMap) -> Response {
    let Some(user) = super::auth::http_user(&headers).await else {
        return export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập để tải dữ liệu.");
    };
    let feature = match q.loai.as_str() {
        "thang" => "events.month",
        "tuan" => "events.week",
        _ => return export::text_error(StatusCode::BAD_REQUEST, "Không có bộ dữ liệu này."),
    };
    match crate::api::auth::feature_allowed(&user, feature).await {
        Ok(true) => {}
        Ok(false) => return export::text_error(StatusCode::FORBIDDEN, "Bạn không được xem lịch này."),
        Err(_) => return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi hệ thống, vui lòng thử lại sau."),
    }
    let xlsx = match q.format.as_str() {
        "csv" => false,
        "xlsx" => true,
        _ => return export::text_error(StatusCode::BAD_REQUEST, "Định dạng không hợp lệ (chọn csv hoặc xlsx)."),
    };
    let made = if feature == "events.month" {
        super::parties::party_month(q.y, q.m).await.map(|pm| (bang_thang(&pm), format!("lich-tiec-thang-{}-{:02}", pm.month.year, pm.month.month)))
    } else {
        super::parties::beo_week(q.y, q.w).await.map(|w| (bang_tuan(&w), format!("lich-tiec-tuan-{}-{:02}", w.year, w.week)))
    };
    let Ok((table, name)) = made else {
        return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi hệ thống, vui lòng thử lại sau.");
    };
    // Nhật ký tải ghi đúng tên bảng: "Lịch tiệc tháng 12/2026", "Lịch tiệc tuần 51 · …"
    let log = ExportParams { status: table.preamble[0][0].clone(), ..Default::default() };
    export::send(crate::server::db::pool(), user.id, &user.username, DATASET_EVENTS, &name, table, xlsx, &log).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event_visual::api::{BeoCard, BeoDay, StageTiles};

    #[test]
    fn bang_tuan_xep_theo_ngay_va_ghi_du_cot() {
        let card = |title: &str, skew: Option<&str>| BeoCard {
            id: 1, time: "11:00–14:00".into(), title: title.into(), hall_label: "FELIX 3".into(), hall_detail: "6 LINES".into(), morning: true,
            skew: skew.map(Into::into),
            tiles: StageTiles { stage: Some(PartTiles { large: 7, small: 1, divisible: true, size: "6 × 3,6 m".into() }), catwalk: None },
        };
        let day = |date: &str, cards| BeoDay { date: date.into(), label: "Thứ 7".into(), display: String::new(), is_today: false, cards, totals: None };
        let w = BeoWeek {
            year: 2026, week: 51, from: "14/12".into(), to: "20/12/2026".into(), prev: (2026, 50), next: (2026, 52), outside: false, today: String::new(),
            days: vec![day("2026-12-19", vec![card("B", Some("left"))]), day("2026-12-15", vec![card("A", None)])], total: 2,
        };
        let t = bang_tuan(&w);
        assert_eq!(t.preamble[0][0], "Lịch tiệc tuần 51 · 14/12 – 20/12/2026");
        assert_eq!((t.rows[0][0].as_str(), t.rows[0][4].as_str(), t.rows[1][4].as_str()), ("15/12/2026", "A", "B"));
        assert!(t.rows[0][7].starts_with("6 × 3,6 m · "), "{}", t.rows[0][7]);
        assert_eq!((t.rows[0][8].as_str(), t.rows[1][9].as_str()), ("", "Lệch trái"));
        assert!(t.rows.iter().all(|r| r.len() == t.headers.len()) && t.widths.len() == t.headers.len());
    }
}
