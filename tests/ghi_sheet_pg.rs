//! Ghi ngược lên Google Sheet với PostgreSQL thật và một Sheet giả trong bộ nhớ (làm đúng các lệnh batchUpdate app gửi).
//! Bỏ qua (pass) khi không có TEST_DATABASE_URL. Test TỰ XÓA và tạo lại schema `public` của database thử.
#![cfg(feature = "ssr")]

use std::sync::Mutex;

use chrono::{Duration, NaiveDate};
use maintenance_dashboard::api::equipment::EquipmentInput;
use maintenance_dashboard::api::ghi_sheet::LoaiViec;
use maintenance_dashboard::server::ghi_sheet::google::{Bang, NoiDung};
use maintenance_dashboard::server::ghi_sheet::{duyet, ghi, hang_cho};
use maintenance_dashboard::server::history::{self, NewEntry};
use maintenance_dashboard::server::sheet_sources::{self, SheetSourceRow};
use maintenance_dashboard::server::sheet_sync::db as sync;
use maintenance_dashboard::server::sheets::SheetError;
use maintenance_dashboard::server::{auto_plan, equipment};
use serde_json::Value;
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

struct Gia {
    o: Mutex<Vec<Vec<String>>>,
    lenh: Mutex<Vec<Value>>,
    /// Nhận lệnh nhưng trả lỗi mạng sau khi đã làm (mất câu trả lời giữa đường)
    mat_tra_loi: Mutex<bool>,
}

impl Gia {
    fn moi(d: &[&[&str]]) -> Self {
        Gia { o: Mutex::new(d.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()), lenh: Mutex::new(vec![]), mat_tra_loi: Mutex::new(false) }
    }
    fn bang(&self) -> Vec<Vec<String>> {
        self.o.lock().unwrap().iter().map(|r| r.iter().map(|c| if c.starts_with('=') { "CT".to_string() } else { c.clone() }).collect()).collect()
    }
    fn so_lenh(&self) -> usize {
        self.lenh.lock().unwrap().len()
    }
    fn dat(&self, dong: usize, cot: usize, v: &str) {
        self.o.lock().unwrap()[dong][cot] = v.to_string();
    }
    fn lam(&self, l: &Value) {
        let mut o = self.o.lock().unwrap();
        let n = |v: &Value| v.as_u64().unwrap() as usize;
        let (ten, x) = l.as_object().unwrap().iter().next().unwrap();
        match ten.as_str() {
            "updateCells" => {
                assert!(x["fields"].as_str().unwrap().starts_with("userEnteredValue"));
                let (r, c) = (n(&x["start"]["rowIndex"]), n(&x["start"]["columnIndex"]));
                let v = &x["rows"][0]["values"][0]["userEnteredValue"];
                let t = match v["numberValue"].as_i64() {
                    Some(k) => (NaiveDate::from_ymd_opt(1899, 12, 30).unwrap() + Duration::days(k)).format("%d/%m/%Y").to_string(),
                    None => v["stringValue"].as_str().unwrap_or("").to_string(),
                };
                if o[r].len() <= c {
                    o[r].resize(c + 1, String::new());
                }
                o[r][c] = t;
            }
            "insertDimension" => o.insert(n(&x["range"]["startIndex"]), vec![]),
            "appendDimension" => (0..n(&x["length"])).for_each(|_| o.push(vec![])),
            "deleteDimension" => {
                o.remove(n(&x["range"]["startIndex"]));
            }
            "copyPaste" => {
                let c = n(&x["source"]["startColumnIndex"]);
                let v = o[n(&x["source"]["startRowIndex"])][c].clone();
                let r = n(&x["destination"]["startRowIndex"]);
                if o[r].len() <= c {
                    o[r].resize(c + 1, String::new());
                }
                o[r][c] = v;
            }
            k => panic!("lệnh lạ {k}"),
        }
    }
}

impl Bang for Gia {
    async fn doc(&self) -> Result<NoiDung, SheetError> {
        let ct = self.o.lock().unwrap().iter().map(|r| r.iter().map(|c| if c.starts_with('=') { c.clone() } else { String::new() }).collect()).collect();
        Ok(NoiDung { chu: self.bang(), cong_thuc: ct, ..Default::default() })
    }
    async fn tab(&self) -> Result<Option<(i64, usize)>, SheetError> {
        Ok(Some((7, self.o.lock().unwrap().len())))
    }
    async fn gui(&self, lenh: Vec<Value>) -> Result<(), SheetError> {
        lenh.iter().for_each(|l| self.lam(l));
        self.lenh.lock().unwrap().extend(lenh);
        if std::mem::take(&mut *self.mat_tra_loi.lock().unwrap()) {
            return Err(SheetError::Network);
        }
        Ok(())
    }
}

async fn nguon(pool: &PgPool, kind: &str) -> SheetSourceRow {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO sheet_sources (kind, label, sheet_id, sheet_range, header_row) VALUES ($1, $1 || ' thử', 'id-gia-khong-co-that-' || replace($1, '_', '-'), 'A:Z', 1) RETURNING id",
    )
    .bind(kind)
    .fetch_one(pool)
    .await
    .unwrap();
    sheet_sources::get(pool, id).await.unwrap().unwrap()
}

fn tb(code: &str, vi_tri: &str, tan_suat: &str) -> EquipmentInput {
    EquipmentInput {
        code: code.into(),
        name: "Loa thử".into(),
        group: "ÂM THANH".into(),
        type_label: "LOA".into(),
        location: vi_tri.into(),
        model_code: String::new(),
        frequency_label: tan_suat.into(),
    }
}

async fn phien(pool: &PgPool, code: &str) -> (Uuid, i64) {
    sqlx::query_as("SELECT id, (extract(epoch from updated_at) * 1000000)::bigint FROM equipment WHERE code = $1").bind(code).fetch_one(pool).await.unwrap()
}

async fn vi_tri(pool: &PgPool, code: &str) -> (String, String) {
    sqlx::query_as("SELECT COALESCE(location, ''), frequency_label FROM equipment WHERE code = $1").bind(code).fetch_one(pool).await.unwrap()
}

async fn trang_thai(pool: &PgPool) -> Vec<(String, String)> {
    sqlx::query_as("SELECT viec || ' ' || ma || ' ' || CASE WHEN viec = 'SUA' THEN khoa ELSE '' END, trang_thai FROM sheet_cho_ghi ORDER BY 1, luc").fetch_all(pool).await.unwrap()
}

async fn chon(pool: &PgPool) -> Vec<hang_cho::Viec> {
    let ids: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM sheet_cho_ghi WHERE trang_thai IN ('CHO_DUYET', 'XUNG_DOT')").fetch_all(pool).await.unwrap();
    hang_cho::theo_id(pool, &ids).await.unwrap()
}

#[tokio::test]
async fn ghi_nguoc_len_sheet() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");
    let ad: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('quan_tri', 'Quản trị thử', 'x', 'ADMIN') RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();

    // ================= Danh sách thiết bị =================
    let sheet = Gia::moi(&[
        &["ID THIẾT BỊ", "NHÓM THIẾT BỊ", "LOẠI", "GHI RIÊNG", "TÊN THIẾT BỊ", "VỊ TRÍ", "MODEL", "TẦN SUẤT BẢO TRÌ"],
        &["A0001", "ÂM THANH", "LOA", "riêng 1", "Loa thử", "Sảnh A", "", "6 tháng"],
        &["A0002", "ÂM THANH", "LOA", "riêng 2", "Loa thử", "Sảnh A", "", ""],
        &[],
        &["", "", "", "dòng ghi chú cuối", "", "", "", ""],
    ]);
    let dong_bo = |src: SheetSourceRow, rows: Vec<Vec<String>>| {
        let pool = pool.clone();
        async move { sync::run_rows(&pool, ad, &src, &rows, true).await.unwrap() }
    };

    // Chưa khai nguồn nào: thêm trong app không tạo hàng chờ
    sqlx::query("INSERT INTO equipment_groups (name) VALUES ('ÂM THANH')").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO equipment (code, name, group_id, type_label, frequency_label) SELECT 'M1', 'Mẫu', id, 'LOA', 'Chưa đặt' FROM equipment_groups").execute(&pool).await.unwrap();
    equipment::create(&pool, ad, &tb("A0000", "", "1 năm")).await.unwrap();
    assert!(trang_thai(&pool).await.is_empty());

    let src = nguon(&pool, "equipment").await;
    dong_bo(src.clone(), sheet.bang()).await;

    // Thêm mới: tự ghi một dòng ngay dưới dòng dữ liệu cuối, không đụng cột riêng và dòng ghi chú
    equipment::create(&pool, ad, &tb("a0003", "Sảnh B", "3 tháng")).await.unwrap();
    ghi::tu_chay(&pool, &src, &sheet).await.unwrap();
    let b = sheet.bang();
    assert_eq!(b[3], ["A0003", "ÂM THANH", "LOA", "", "Loa thử", "Sảnh B", "", "3 tháng"]);
    assert_eq!(b[5][3], "dòng ghi chú cuối", "chèn dòng, không ghi đè: {b:?}");
    assert_eq!(b[0].len(), 8, "không thêm cột");
    assert_eq!(trang_thai(&pool).await, [("THEM A0003 ".to_string(), "DA_GHI".to_string())]);
    // Chạy lại không thêm lần nữa
    ghi::tu_chay(&pool, &src, &sheet).await.unwrap();
    assert_eq!(sheet.bang().len(), 6);

    // Mất câu trả lời của Google sau khi đã ghi: dòng vẫn chờ, lượt sau nhận ra đã có, không thêm trùng
    equipment::create(&pool, ad, &tb("A0004", "", "1 năm")).await.unwrap();
    *sheet.mat_tra_loi.lock().unwrap() = true;
    ghi::tu_chay(&pool, &src, &sheet).await.unwrap();
    let d = duyet::danh_sach(&pool).await.unwrap();
    assert_eq!((d.cho_ghi.len(), d.cho_ghi[0].so), (1, 1));
    assert!(d.cho_ghi[0].loi.contains("Không kết nối được Google"), "{}", d.cho_ghi[0].loi);
    ghi::tu_chay(&pool, &src, &sheet).await.unwrap();
    assert_eq!(sheet.bang().iter().filter(|r| r.first().is_some_and(|c| c == "A0004")).count(), 1);
    assert!(duyet::danh_sach(&pool).await.unwrap().cho_ghi.is_empty());

    // Sửa: chờ duyệt, chưa ghi gì lên Sheet
    let truoc = sheet.so_lenh();
    let (id, v) = phien(&pool, "A0001").await;
    equipment::update(&pool, ad, id, v, &tb("", "Sảnh C", "3 tháng")).await.unwrap();
    ghi::tu_chay(&pool, &src, &sheet).await.unwrap();
    assert_eq!(sheet.so_lenh(), truoc, "chưa duyệt thì không ghi");
    // Sửa tiếp: vẫn một dòng cho mỗi trường, giá trị cũ là của Sheet
    let (id, v) = phien(&pool, "A0001").await;
    equipment::update(&pool, ad, id, v, &tb("", "Sảnh D", "3 tháng")).await.unwrap();
    let d = duyet::danh_sach(&pool).await.unwrap();
    let mut x: Vec<_> = d.items.iter().map(|i| (i.loai, i.truong.as_str(), i.cu.as_str(), i.moi.as_str(), i.xung_dot)).collect();
    x.sort_by_key(|i| i.1);
    assert_eq!(x, [(LoaiViec::Sua, "Tần suất", "6 tháng", "3 tháng", false), (LoaiViec::Sua, "Vị trí", "Sảnh A", "Sảnh D", false)]);
    assert_eq!(d.items[0].nguon, "equipment thử");

    // Đồng bộ trong lúc chờ: app lấy nội dung của Sheet; duyệt xong thì cả hai bên là nội dung mới, chỉ hai ô đổi
    dong_bo(src.clone(), sheet.bang()).await;
    assert_eq!(vi_tri(&pool, "A0001").await.0, "Sảnh A");
    let k = ghi::duyet(&pool, &src, &sheet, chon(&pool).await, ad).await.unwrap();
    assert_eq!((k.da_ghi, k.xung_dot, k.loi.len()), (2, 0, 0));
    assert_eq!(sheet.so_lenh(), truoc + 2);
    assert_eq!(sheet.bang()[1], ["A0001", "ÂM THANH", "LOA", "riêng 1", "Loa thử", "Sảnh D", "", "3 tháng"]);
    assert_eq!(vi_tri(&pool, "A0001").await, ("Sảnh D".to_string(), "3 tháng".to_string()));

    // Sửa rồi sửa về như cũ: không còn gì chờ duyệt
    for vt in ["Sảnh E", "Sảnh D"] {
        let (id, v) = phien(&pool, "A0001").await;
        equipment::update(&pool, ad, id, v, &tb("", vt, "3 tháng")).await.unwrap();
    }
    assert!(chon(&pool).await.is_empty());

    // Xung đột: Sheet cũng bị sửa. Giữ bản app / Giữ bản Sheet
    let (id, v) = phien(&pool, "A0001").await;
    equipment::update(&pool, ad, id, v, &tb("", "App 1", "1 năm")).await.unwrap();
    sheet.dat(1, 5, "Sheet 1");
    sheet.dat(1, 7, "2 tháng");
    ghi::tu_chay(&pool, &src, &sheet).await.unwrap();
    let d = duyet::danh_sach(&pool).await.unwrap();
    assert!(d.items.len() == 2 && d.items.iter().all(|i| i.xung_dot), "{:?}", d.items);
    let ds = chon(&pool).await;
    let (vt, ts): (Vec<_>, Vec<_>) = ds.into_iter().partition(|v| v.khoa == "location");
    // Sheet lại đổi tiếp sau khi Admin nhìn: hỏi lại, không ghi đè
    sheet.dat(1, 5, "Sheet 2");
    let k = ghi::duyet(&pool, &src, &sheet, vt, ad).await.unwrap();
    assert_eq!((k.da_ghi, k.xung_dot), (0, 1));
    let vt = chon(&pool).await.into_iter().filter(|v| v.khoa == "location").collect::<Vec<_>>();
    assert_eq!(vt[0].tren_sheet, "Sheet 2");
    assert_eq!(ghi::duyet(&pool, &src, &sheet, vt, ad).await.unwrap().da_ghi, 1);
    assert_eq!(sheet.bang()[1][5], "App 1");
    ghi::bo(&pool, &ts[0], ad).await.unwrap(); // `ts` lấy lúc đang xung đột
    assert_eq!(vi_tri(&pool, "A0001").await, ("App 1".to_string(), "2 tháng".to_string()), "giữ bản Sheet: app theo Sheet");
    assert_eq!(sheet.bang()[1][7], "2 tháng");

    // Bỏ thay đổi: app quay về giá trị cũ
    let (id, v) = phien(&pool, "A0001").await;
    equipment::update(&pool, ad, id, v, &tb("", "App 1", "1 năm")).await.unwrap();
    ghi::bo(&pool, &chon(&pool).await[0], ad).await.unwrap();
    assert_eq!(vi_tri(&pool, "A0001").await.1, "2 tháng");

    // Ô công thức và ID trùng trên Sheet: không ghi, nói rõ lý do
    let (id, v) = phien(&pool, "A0002").await;
    equipment::update(&pool, ad, id, v, &tb("", "Sảnh F", "Chưa đặt")).await.unwrap();
    sheet.dat(2, 5, "=X1");
    sqlx::query("UPDATE sheet_cho_ghi SET cu = 'CT' WHERE trang_thai = 'CHO_DUYET'").execute(&pool).await.unwrap();
    let k = ghi::duyet(&pool, &src, &sheet, chon(&pool).await, ad).await.unwrap();
    assert!(k.da_ghi == 0 && k.loi[0].contains("công thức"), "{:?}", k);
    sheet.dat(1, 0, "A0002");
    let k = ghi::duyet(&pool, &src, &sheet, chon(&pool).await, ad).await.unwrap();
    assert!(k.da_ghi == 0 && k.loi[0].contains("trùng ID"), "{:?}", k);
    // 3a: Sheet có hai dòng trùng ID thì không nhận dòng nào, thiết bị trong app giữ nguyên
    let p = dong_bo(src.clone(), sheet.bang()).await;
    assert!(!p.not_in_sheet.contains(&"A0002".to_string()), "{:?}", p.not_in_sheet);
    assert_eq!(vi_tri(&pool, "A0002").await.0, "Sảnh F");
    sqlx::query("DELETE FROM sheet_cho_ghi").execute(&pool).await.unwrap();

    // ================= Lịch sử bảo trì =================
    let ls = nguon(&pool, "maintenance_log").await;
    let today = auto_plan::today(&pool).await.unwrap();
    let ngay = |b: i64| (today - Duration::days(b)).format("%d/%m/%Y").to_string();
    let (n9, n5) = (ngay(9), ngay(5));
    let so = Gia::moi(&[
        &["NGÀY BẢO TRÌ", "ID THIẾT BỊ", "TÊN THIẾT BỊ", "HÌNH THỨC", "NỘI DUNG BẢO TRÌ", "NGƯỜI THỰC HIỆN", "NGƯỜI HỖ TRỢ", "GHI CHÚ"],
        &[&n9, "A0001", "=VLOOKUP(B2,X:Y,2,0)", "Định kỳ", "Vệ sinh", "An", "", ""],
        &[&n9, "A0001", "=VLOOKUP(B3,X:Y,2,0)", "Định kỳ", "Vệ sinh", "Bình", "", ""],
        &[&n9, "A0001", "=VLOOKUP(B4,X:Y,2,0)", "Định kỳ", "Vệ sinh", "Chi", "", ""],
    ]);
    dong_bo(ls.clone(), so.bang()).await;
    let lan = |content: &str, back: i64| NewEntry {
        code: "A0003".into(),
        date: ngay(back),
        form: "Đột xuất".into(),
        content: content.into(),
        performed_by: "An".into(),
        helper: String::new(),
        note: String::new(),
    };
    let con = |pool: PgPool| async move {
        sqlx::query_as::<_, (String, String)>("SELECT COALESCE(performed_by, ''), split_part(fingerprint, '#', 2) FROM maintenance_log_entries WHERE equipment_code = 'A0001' ORDER BY 2")
            .fetch_all(&pool)
            .await
            .unwrap()
    };

    // Thêm lần bảo trì: ghi một dòng cuối, cột công thức thì chép công thức; đồng bộ lại không nhân đôi
    history::add_entry(&pool, ad, lan("Thay cầu chì", 5), today).await.unwrap();
    ghi::tu_chay(&pool, &ls, &so).await.unwrap();
    let b = so.o.lock().unwrap().clone();
    assert_eq!(b[4], [n5.as_str(), "A0003", "=VLOOKUP(B4,X:Y,2,0)", "Đột xuất", "Thay cầu chì", "An"]);
    let p = dong_bo(ls.clone(), so.bang()).await;
    assert_eq!((p.new_rows, p.unchanged_rows), (0, 4));

    // Thêm rồi xóa ngay khi chưa ghi: không có gì để ghi hay duyệt
    history::add_entry(&pool, ad, lan("Nhập nhầm", 4), today).await.unwrap();
    let id: Uuid = sqlx::query_scalar("SELECT id FROM maintenance_log_entries WHERE content = 'Nhập nhầm'").fetch_one(&pool).await.unwrap();
    assert!(!history::delete_entry(&pool, ad, &id.to_string()).await.unwrap().contains("chờ Admin"));
    ghi::tu_chay(&pool, &ls, &so).await.unwrap();
    assert_eq!(so.bang().len(), 5);

    // Xóa dòng giữa trong ba dòng giống hệt: duyệt thì đúng dòng đó mất ở cả hai bên, đồng bộ lại không hiện ra dòng thừa
    let id: Uuid = sqlx::query_scalar("SELECT id FROM maintenance_log_entries WHERE performed_by = 'Bình'").fetch_one(&pool).await.unwrap();
    assert!(history::delete_entry(&pool, ad, &id.to_string()).await.unwrap().contains("chờ Admin duyệt"));
    let d = duyet::danh_sach(&pool).await.unwrap();
    assert_eq!((d.items.len(), d.items[0].loai, d.items[0].cu.as_str()), (1, LoaiViec::Xoa, format!("{n9} (Vệ sinh)").as_str()));
    dong_bo(ls.clone(), so.bang()).await;
    assert_eq!(con(pool.clone()).await.len(), 3, "trong lúc chờ, đồng bộ lấy lại nội dung Sheet");
    *so.mat_tra_loi.lock().unwrap() = true;
    assert!(ghi::duyet(&pool, &ls, &so, chon(&pool).await, ad).await.is_err(), "mất câu trả lời sau khi Sheet đã xóa");
    assert_eq!(so.bang().len(), 4);
    let k = ghi::duyet(&pool, &ls, &so, chon(&pool).await, ad).await.unwrap();
    assert_eq!((k.da_ghi, so.bang().len()), (1, 4), "làm lại không xóa thêm dòng nào");
    let hai = [("An".to_string(), "1".to_string()), ("Chi".to_string(), "2".to_string())];
    assert_eq!(con(pool.clone()).await, hai);
    let p = dong_bo(ls.clone(), so.bang()).await;
    assert_eq!(p.new_rows, 0);
    assert_eq!(con(pool.clone()).await, hai);

    // Bỏ thay đổi: lần bảo trì hiện lại trong app, Sheet để nguyên
    let id: Uuid = sqlx::query_scalar("SELECT id FROM maintenance_log_entries WHERE performed_by = 'Chi'").fetch_one(&pool).await.unwrap();
    history::delete_entry(&pool, ad, &id.to_string()).await.unwrap();
    assert_eq!(con(pool.clone()).await.len(), 1);
    ghi::bo(&pool, &chon(&pool).await[0], ad).await.unwrap();
    assert_eq!(con(pool.clone()).await, hai);

    // Sheet đã sửa người thực hiện sau khi app đọc: xung đột, giữ bản app thì mới xóa
    history::delete_entry(&pool, ad, &id.to_string()).await.unwrap();
    so.dat(2, 5, "Dũng");
    let k = ghi::duyet(&pool, &ls, &so, chon(&pool).await, ad).await.unwrap();
    assert_eq!((k.da_ghi, k.xung_dot, so.bang().len()), (0, 1, 4));
    let k = ghi::duyet(&pool, &ls, &so, chon(&pool).await, ad).await.unwrap();
    assert_eq!((k.da_ghi, so.bang().len()), (1, 3));
    assert_eq!(con(pool.clone()).await, hai[..1]);
    assert!(so.lenh.lock().unwrap().iter().all(|l| l.get("insertDimension").is_none_or(|x| x["range"]["dimension"] == "ROWS")), "không bao giờ thêm cột");
}

/// Đổi ID thiết bị (chốt 24/12/2026): Sheet còn ID cũ vẫn về đúng thiết bị, không nhân đôi dòng; Admin duyệt thì ô ID đổi.
#[tokio::test]
async fn doi_id_roi_ghi_len_sheet() {
    use maintenance_dashboard::server::auth::users::{AuthUser, Role};
    use maintenance_dashboard::server::doi_ma::{chay, soan};
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");
    let ad: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('quan_tri', 'Quản trị thử', 'x', 'ADMIN') RETURNING id").fetch_one(&pool).await.unwrap();
    let me = AuthUser { id: ad, username: "quan_tri".into(), full_name: "Quản trị thử".into(), role: Role::Admin, must_change_password: false, department_id: None, xem_thu: false };
    let (ds, ls) = (nguon(&pool, "equipment").await, nguon(&pool, "maintenance_log").await);
    let sheet = Gia::moi(&[
        &["ID THIẾT BỊ", "NHÓM THIẾT BỊ", "LOẠI", "GHI RIÊNG", "TÊN THIẾT BỊ", "VỊ TRÍ", "MODEL", "TẦN SUẤT BẢO TRÌ"],
        &["A1", "ÂM THANH", "LOA", "riêng 1", "Loa cũ", "Sảnh A", "", "6 tháng"],
        &["A2", "ÂM THANH", "LOA", "riêng 2", "Loa hai", "Sảnh A", "", ""],
    ]);
    let ngay = (auto_plan::today(&pool).await.unwrap() - Duration::days(9)).format("%d/%m/%Y").to_string();
    let so = Gia::moi(&[
        &["NGÀY BẢO TRÌ", "ID THIẾT BỊ", "TÊN THIẾT BỊ", "HÌNH THỨC", "NỘI DUNG BẢO TRÌ", "NGƯỜI THỰC HIỆN", "NGƯỜI HỖ TRỢ", "GHI CHÚ"],
        &[&ngay, "A1", "Loa", "Định kỳ", "Vệ sinh", "An", "", ""],
        &[&ngay, "a1", "Loa", "Định kỳ", "Vệ sinh", "An", "", ""],
        &[&ngay, "A2", "Loa", "Định kỳ", "Vệ sinh", "An", "", ""],
    ]);
    let dong_bo = |src: &SheetSourceRow, rows: Vec<Vec<String>>| {
        let (pool, src) = (pool.clone(), src.clone());
        async move { sync::run_rows(&pool, ad, &src, &rows, true).await.unwrap() }
    };
    dong_bo(&ds, sheet.bang()).await;
    dong_bo(&ls, so.bang()).await;
    let dem = || async { sqlx::query_as::<_, (String, i64)>("SELECT upper(equipment_code), count(*) FROM maintenance_log_entries GROUP BY 1 ORDER BY 1").fetch_all(&pool).await.unwrap() };
    let co = |v: &[(&str, i64)]| v.iter().map(|x| (x.0.to_string(), x.1)).collect::<Vec<_>>();
    assert_eq!(dem().await, co(&[("A1", 2), ("A2", 1)]));

    let (id, _) = phien(&pool, "A1").await;
    soan::sua(&pool, ad, &id.to_string(), "kt-at-loa-00001", "Loa mới").await.unwrap();
    let x = chay::xem(&pool, ad).await.unwrap();
    assert_eq!((x.so_ma, x.so_ten, x.bao_tri, x.sheet.len(), x.chan.as_str()), (1, 1, 2, 2, ""));
    let k = chay::chay(&pool, &me, &x.dau).await.unwrap();
    assert!(k.ok, "{}", k.message);
    let moi = "KT-AT-LOA-00001";
    assert_eq!(dem().await, co(&[("A2", 1), (moi, 2)]));

    // Sheet chưa đổi gì: đồng bộ không sinh thiết bị A1, không kéo tên cũ về, không nhân đôi lịch sử
    let p = dong_bo(&ds, sheet.bang()).await;
    assert_eq!((p.new_rows, p.not_in_sheet.len()), (0, 0));
    let tb: Vec<(String, String)> = sqlx::query_as("SELECT code, name FROM equipment ORDER BY code").fetch_all(&pool).await.unwrap();
    assert_eq!(tb, [("A2".to_string(), "Loa hai".to_string()), (moi.to_string(), "Loa mới".to_string())]);
    let p = dong_bo(&ls, so.bang()).await;
    assert_eq!((p.new_rows, p.unchanged_rows), (0, 3));
    assert_eq!(dem().await, co(&[("A2", 1), (moi, 2)]));

    // Chưa duyệt thì Sheet giữ nguyên; duyệt thì đúng các ô ID và ô tên đổi
    ghi::tu_chay(&pool, &ds, &sheet).await.unwrap();
    assert_eq!((sheet.so_lenh(), so.so_lenh()), (0, 0));
    let (cua_ds, cua_ls): (Vec<_>, Vec<_>) = chon(&pool).await.into_iter().partition(|v| v.kind == "equipment");
    assert_eq!((cua_ds.len(), cua_ls.len()), (2, 1));
    let k = ghi::duyet(&pool, &ds, &sheet, cua_ds, ad).await.unwrap();
    assert_eq!((k.da_ghi, k.xung_dot, k.loi.len()), (2, 0, 0), "{k:?}");
    assert_eq!(sheet.bang()[1], [moi, "ÂM THANH", "LOA", "riêng 1", "Loa mới", "Sảnh A", "", "6 tháng"]);
    assert_eq!(sheet.bang()[2][0], "A2");
    let k = ghi::duyet(&pool, &ls, &so, cua_ls, ad).await.unwrap();
    assert_eq!((k.da_ghi, k.loi.len()), (1, 0), "{k:?}");
    assert_eq!(so.bang().iter().map(|r| r[1].clone()).collect::<Vec<_>>(), ["ID THIẾT BỊ", moi, moi, "A2"]);
    let p = dong_bo(&ds, sheet.bang()).await;
    assert_eq!((p.new_rows, p.updated_rows), (0, 0));
    let p = dong_bo(&ls, so.bang()).await;
    assert_eq!((p.new_rows, p.unchanged_rows), (0, 3), "Sheet ghi ID mới vẫn là đúng các dòng cũ");

    // Người khác gõ thêm dòng bằng ID cũ: về đúng thiết bị
    so.o.lock().unwrap().push([ngay.as_str(), "A1", "", "Đột xuất", "Thay loa", "Bình"].map(String::from).to_vec());
    assert_eq!(dong_bo(&ls, so.bang()).await.new_rows, 1);
    assert_eq!(dem().await, co(&[("A2", 1), (moi, 3)]));
}
