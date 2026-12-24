//! Dữ liệu chung (Cài đặt › Nguồn dữ liệu › Dữ liệu chung): danh sách do Admin đặt, nguồn Google Sheet Chỉ đọc hoặc Hai chiều,
//! đồng bộ vào app, xem, tìm, thêm, sửa, xóa mục, xử lý mã trùng. Mọi hàm chỉ dành cho Admin. Đã chốt: `docs/giao-dien/quan-tri.md`, "Ô Dữ liệu chung".
//! So sánh nguồn, lịch sử, khôi phục: hàm máy chủ ở `src/tool/api.rs`, kiểu dữ liệu ở đây. Ghi ngược Sheet qua Chờ duyệt ghi Sheet.

use std::collections::BTreeMap;

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;
use crate::api::import::IssueDto;
use crate::api::sheet_sync::SyncPreview;

/// `sheet_sources.kind` của mọi nguồn Dữ liệu chung.
pub const KIND: &str = "common_data";
/// Mục trên một trang của "Xem mục" (bản vẽ XemMuc).
pub const MOI_TRANG: i64 = 50;
/// Số cột riêng tối đa của một danh sách.
pub const COT_THEM_TOI_DA: usize = 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kieu {
    #[default]
    Chu,
    So,
    Ngay,
    LuaChon,
}

impl Kieu {
    pub const ALL: [Kieu; 4] = [Kieu::Chu, Kieu::So, Kieu::Ngay, Kieu::LuaChon];

    pub fn ten(self) -> &'static str {
        match self {
            Kieu::Chu => "Chữ",
            Kieu::So => "Số",
            Kieu::Ngay => "Ngày",
            Kieu::LuaChon => "Lựa chọn",
        }
    }
}

/// Một cột của danh sách. `key` cố định sau khi tạo; đổi tên cột không ảnh hưởng dữ liệu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cot {
    /// Cột gốc: tên cột trong bảng `dlc_muc`. Cột riêng: `c1`, `c2`… (rỗng = cột mới, máy chủ đặt khóa).
    pub key: String,
    pub ten: String,
    pub kieu: Kieu,
    pub bat_buoc: bool,
    /// "Dùng để tìm"
    pub tim: bool,
    pub goc: bool,
    /// Cột riêng đã bỏ: không hiện, không đồng bộ; khóa không dùng lại.
    pub bo: bool,
}

/// 9 cột gốc: (khóa, tên, kiểu, bắt buộc ghép, mặc định dùng để tìm).
pub const COT_GOC: [(&str, &str, Kieu, bool, bool); 9] = [
    ("ma", "ID Hạng mục", Kieu::Chu, true, true),
    ("ma_cty", "ID công ty", Kieu::Chu, false, true),
    ("ngay", "Ngày", Kieu::Ngay, false, false),
    ("du_an", "Dự án", Kieu::Chu, false, false),
    ("hang_muc", "Hạng mục", Kieu::LuaChon, false, false),
    ("loai", "Loại", Kieu::LuaChon, false, false),
    ("ten", "Tên hạng mục", Kieu::Chu, true, true),
    ("model", "Model/quy cách", Kieu::Chu, false, true),
    ("vi_tri", "Vị trí", Kieu::Chu, false, true),
];

/// Các cột gốc; `tim` = khóa cột đang bật "Dùng để tìm" (`None` = mặc định).
pub fn cot_goc(tim: Option<&[String]>) -> Vec<Cot> {
    COT_GOC
        .iter()
        .map(|&(key, ten, kieu, bat_buoc, mac_dinh)| Cot {
            key: key.into(),
            ten: ten.into(),
            kieu,
            bat_buoc,
            tim: tim.map_or(mac_dinh, |t| t.iter().any(|k| k == key)),
            goc: true,
            bo: false,
        })
        .collect()
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NguonTom {
    pub id: String,
    pub ten: String,
    /// "Hai chiều": thêm, sửa, xóa mục trong app được ghi lên Sheet
    pub hai_chieu: bool,
    /// Khóa các cột đã ghép (cột không ghép thì không có chỗ ghi trên Sheet)
    pub cot: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DanhSach {
    pub id: String,
    pub ten: String,
    /// Cột gốc rồi cột riêng (không gồm cột đã bỏ)
    pub cot: Vec<Cot>,
    pub nguon: Vec<NguonTom>,
    /// Mục đang dùng (không tính Ngừng)
    pub so_muc: i64,
    /// Số mã có ở từ hai nguồn trở lên
    pub so_trung: i64,
}

impl DanhSach {
    /// "9 cột gốc" / "9 cột gốc + 2 cột thêm"
    pub fn cot_text(&self) -> String {
        match self.cot.iter().filter(|c| !c.goc).count() {
            0 => "9 cột gốc".into(),
            n => format!("9 cột gốc + {n} cột thêm"),
        }
    }
}

/// Nguồn đang khai ở cửa sổ Thêm nguồn / Sửa nguồn.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NguonInput {
    /// Rỗng = nguồn mới.
    pub id: String,
    pub danh_sach_id: String,
    pub ten: String,
    pub link: String,
    pub tab: String,
    pub hang_tieu_de: i32,
    /// Phút; 0 = chỉ khi bấm.
    pub tu_dong_bo: i32,
    /// Khóa cột → tiêu đề trong Sheet (chỉ các cột có ghép).
    pub ghep: BTreeMap<String, String>,
    pub hai_chieu: bool,
}

/// Kết quả "Kiểm tra kết nối" ở bước 1: danh sách tab, các tiêu đề, dòng mẫu, gợi ý ghép.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DocThu {
    pub ok: bool,
    pub message: String,
    pub tabs: Vec<String>,
    /// Tab đã đọc (rỗng = chưa đọc được tab nào)
    pub tab: String,
    /// Tiêu đề khác nhau, theo thứ tự cột
    pub tieu_de: Vec<String>,
    /// Ô của dòng dữ liệu đầu tiên, cùng thứ tự với `tieu_de`
    pub mau: Vec<String>,
    /// Số thứ tự dòng mẫu trong Sheet
    pub dong_mau: usize,
    pub goi_y: BTreeMap<String, String>,
}

/// Bước 3: xem trước nguồn mới, chưa ghi gì.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct XemTruoc {
    pub ok: bool,
    pub message: String,
    pub dong_doc: usize,
    pub se_them: usize,
    /// (tên nguồn, số mã trùng với nguồn đó)
    pub trung: Vec<(String, i64)>,
    pub dong_loi: usize,
    /// Sửa nguồn: mục đang dùng không còn trong nội dung mới, sẽ chuyển sang Ngừng
    pub se_ngung: i64,
    /// 5 dòng đầu sau khi ghép, cùng thứ tự với cột của danh sách
    pub dau: Vec<Vec<String>>,
    pub loi: Vec<IssueDto>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TinhTrang {
    #[default]
    TatCa,
    DangDung,
    TrungMa,
    /// Có thay đổi chưa ghi xong lên Google Sheet
    ChoGhi,
    Ngung,
}

impl TinhTrang {
    pub const ALL: [TinhTrang; 5] = [TinhTrang::TatCa, TinhTrang::DangDung, TinhTrang::TrungMa, TinhTrang::ChoGhi, TinhTrang::Ngung];

    pub fn ten(self) -> &'static str {
        match self {
            TinhTrang::TatCa => "Tất cả",
            TinhTrang::DangDung => "Đang dùng",
            TinhTrang::TrungMa => "Trùng mã",
            TinhTrang::ChoGhi => "Chờ ghi",
            TinhTrang::Ngung => "Ngừng",
        }
    }

    pub fn ma(self) -> &'static str {
        match self {
            TinhTrang::TatCa => "tat_ca",
            TinhTrang::DangDung => "dang_dung",
            TinhTrang::TrungMa => "trung_ma",
            TinhTrang::ChoGhi => "cho_ghi",
            TinhTrang::Ngung => "ngung",
        }
    }
}

/// Bộ lọc của "Xem mục" (cũng là tham số của đường dẫn xuất file).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocMuc {
    pub ds: String,
    pub tim: String,
    pub nguon: String,
    pub loai: String,
    pub du_an: String,
    pub tinh_trang: TinhTrang,
    /// Từ 1
    pub trang: i64,
}

impl LocMuc {
    pub fn query(&self) -> String {
        crate::api::export::build(&[
            ("ds", self.ds.clone()),
            ("tim", self.tim.clone()),
            ("nguon", self.nguon.clone()),
            ("loai", self.loai.clone()),
            ("du_an", self.du_an.clone()),
            ("tinh_trang", self.tinh_trang.ma().to_string()),
        ])
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Muc {
    pub id: String,
    /// Chữ hiển thị, cùng thứ tự với cột của danh sách
    pub o: Vec<String>,
    pub nguon: String,
    pub nguon_id: String,
    /// `DangDung` | `TrungMa` | `ChoGhi` | `Ngung`
    pub tinh_trang: TinhTrang,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrangMuc {
    pub danh_sach: DanhSach,
    pub muc: Vec<Muc>,
    /// Số mục theo từng tình trạng (thứ tự `TinhTrang::ALL`) của bộ lọc đang chọn
    pub dem: [i64; 5],
    pub loai: Vec<String>,
    pub du_an: Vec<String>,
}

/// Mục đang nhập ở cửa sổ Thêm mục / Sửa mục.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MucInput {
    /// Rỗng = mục mới
    pub id: String,
    /// Nguồn sẽ ghi vào (mục mới)
    pub nguon: String,
    /// Khóa cột → chữ đã nhập (chỉ các cột đã ghép của nguồn)
    pub o: BTreeMap<String, String>,
}

/// Một mã có ở từ hai nguồn trở lên.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NhomTrung {
    pub ma: String,
    /// Vị trí các cột khác nhau giữa các nguồn (theo cột của danh sách)
    pub khac: Vec<usize>,
    pub muc: Vec<Muc>,
}

/// Mã trùng trên một trang của "Xử lý mã trùng".
pub const TRUNG_MOI_TRANG: i64 = 10;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrangTrung {
    pub danh_sach: DanhSach,
    pub nhom: Vec<NhomTrung>,
    pub tong: i64,
}

/// Xem trước "Trả về trước lần này".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TraVe {
    pub ok: bool,
    pub message: String,
    /// Mục trở lại nội dung cũ
    pub sua: usize,
    /// Mục đã ngừng, dùng lại
    pub them_lai: usize,
    /// Mục tạo ở lần này, sẽ xóa
    pub xoa: usize,
}

/// Bộ lọc của "Lịch sử và khôi phục".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LocLan {
    /// Rỗng = mọi danh sách
    pub ds: String,
    pub ngay: i32,
    /// Từ 1
    pub trang: i64,
}

impl Default for LocLan {
    fn default() -> Self {
        LocLan { ds: String::new(), ngay: 7, trang: 1 }
    }
}

/// Một lần có thay đổi.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lan {
    pub id: String,
    pub luc: String,
    pub danh_sach: String,
    pub nguon: String,
    /// "Tự động" hoặc tên người chạy
    pub nguoi: String,
    /// "Gỡ nguồn"; rỗng = đồng bộ
    pub ghi_chu: String,
    pub them: i32,
    pub sua: i32,
    pub ngung: i32,
    pub loi: i32,
    /// Nguồn còn dùng và là "Hai chiều": trả về được
    pub hai_chieu: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrangLan {
    pub lan: Vec<Lan>,
    pub tong: i64,
}

/// Một mục đổi trong một lần.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ThayDoi {
    pub ma: String,
    pub ten: String,
    /// "Tạo mục" · "Ngừng" · `Vị trí: "a" → "b"`
    pub doi: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BanCu {
    pub luc: String,
    /// "Đồng bộ · Kho chính"
    pub boi: String,
    pub doi: String,
    pub hien_tai: bool,
    /// Để "Khôi phục bản này"; rỗng = không khôi phục được (bản hiện tại, bản đã ngừng)
    pub khoa: String,
}

/// Lịch sử một mục (mã trùng ở hai nguồn thì mỗi nguồn một mục).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MucLichSu {
    pub ma: String,
    pub ten: String,
    pub nguon: String,
    pub hai_chieu: bool,
    pub ban: Vec<BanCu>,
}

/// Tab của "So sánh nguồn".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KieuSo {
    #[default]
    Khac,
    ChiA,
    ChiB,
    Giong,
}

impl KieuSo {
    pub const ALL: [KieuSo; 4] = [KieuSo::Khac, KieuSo::ChiA, KieuSo::ChiB, KieuSo::Giong];

    pub fn ten(self) -> &'static str {
        match self {
            KieuSo::Khac => "Cùng mã, khác giá trị",
            KieuSo::ChiA => "Chỉ có ở A",
            KieuSo::ChiB => "Chỉ có ở B",
            KieuSo::Giong => "Giống nhau",
        }
    }

    pub fn ma(self) -> &'static str {
        match self {
            KieuSo::Khac => "khac",
            KieuSo::ChiA => "chi_a",
            KieuSo::ChiB => "chi_b",
            KieuSo::Giong => "giong",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocSoSanh {
    pub ds: String,
    /// id nguồn
    pub a: String,
    pub b: String,
    pub kieu: KieuSo,
    /// Từ 1
    pub trang: i64,
}

impl LocSoSanh {
    pub fn query(&self) -> String {
        crate::api::export::build(&[("ds", self.ds.clone()), ("a", self.a.clone()), ("b", self.b.clone()), ("kieu", self.kieu.ma().to_string())])
    }
}

/// Một dòng so sánh. Tab "khác giá trị": mỗi cột khác nhau một dòng; tab khác: `cot` rỗng, `a` = Tên hạng mục.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DongSo {
    pub ma: String,
    pub cot: String,
    pub a: String,
    pub b: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SoSanh {
    pub ten_ds: String,
    pub ten_a: String,
    pub ten_b: String,
    /// Số mã theo thứ tự `KieuSo::ALL`
    pub dem: [i64; 4],
    pub dong: Vec<DongSo>,
}

/// Số trang của `tong` mục (ít nhất 1).
pub fn so_trang(tong: i64) -> i64 {
    ((tong + MOI_TRANG - 1) / MOI_TRANG).max(1)
}

/// Các số trang hiện ở thanh phân trang; 0 = dấu "…".
pub fn cac_trang(dang: i64, tong: i64) -> Vec<i64> {
    let mut v: Vec<i64> = Vec::new();
    for t in 1..=tong {
        if t == 1 || t == tong || (t - dang).abs() <= 1 || (dang == 1 && t == 3) {
            if v.last().is_some_and(|l| *l != 0 && t - l > 1) {
                v.push(0);
            }
            v.push(t);
        }
    }
    v
}

#[cfg(feature = "ssr")]
fn loi_db(e: sqlx::Error) -> ServerFnError {
    tracing::error!("Dữ liệu chung: lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại.")
}

/// Mọi danh sách kèm số mục, số nguồn, số mã trùng.
#[server]
pub async fn dlc_danh_sach() -> Result<Vec<DanhSach>, ServerFnError> {
    crate::api::auth::require_admin().await?;
    crate::server::du_lieu_chung::danh_sach::tat_ca(crate::server::db::pool()).await.map_err(loi_db)
}

/// Tạo danh sách (`id` rỗng) hoặc sửa tên, cột.
#[server]
pub async fn dlc_luu_danh_sach(id: String, ten: String, #[server(default)] cot: Vec<Cot>) -> Result<MutationResult, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    crate::server::du_lieu_chung::danh_sach::luu(crate::server::db::pool(), me.id, &id, &ten, cot).await.map_err(loi_db)
}

/// Bước 1: đọc danh sách tab, hàng tiêu đề và dòng mẫu của file Sheet.
#[server]
pub async fn dlc_doc_thu(nguon: NguonInput) -> Result<DocThu, ServerFnError> {
    crate::api::auth::require_admin().await?;
    crate::server::du_lieu_chung::nguon::doc_thu(crate::server::db::pool(), &nguon).await.map_err(loi_db)
}

/// Bước 3: đọc cả tab, ghép cột, đếm; không ghi gì.
#[server]
pub async fn dlc_xem_truoc(nguon: NguonInput) -> Result<XemTruoc, ServerFnError> {
    crate::api::auth::require_admin().await?;
    crate::server::du_lieu_chung::nguon::xem_truoc(crate::server::db::pool(), &nguon).await.map_err(loi_db)
}

/// "Lưu và đồng bộ": lưu nguồn rồi đồng bộ ngay lượt đầu.
#[server]
pub async fn dlc_luu_nguon(nguon: NguonInput) -> Result<MutationResult, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    crate::server::du_lieu_chung::nguon::luu(crate::server::db::pool(), me.id, &nguon).await.map_err(loi_db)
}

/// Nội dung đang lưu của một nguồn, để sửa.
#[server]
pub async fn dlc_nguon(id: String) -> Result<Option<NguonInput>, ServerFnError> {
    crate::api::auth::require_admin().await?;
    crate::server::du_lieu_chung::nguon::dang_luu(crate::server::db::pool(), &id).await.map_err(loi_db)
}

/// Nút "Kiểm tra dữ liệu" / xem trước của "Đồng bộ app".
#[server]
pub async fn preview_common_sync(source_id: String) -> Result<SyncPreview, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    crate::server::du_lieu_chung::dong_bo::bam_tay(crate::server::db::pool(), me.id, &source_id, false, false).await.map_err(loi_db)
}

/// Nút "Đồng bộ app". `confirm` = đã tick xác nhận thay đổi lớn.
#[server]
pub async fn commit_common_sync(source_id: String, confirm: bool) -> Result<SyncPreview, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    crate::server::du_lieu_chung::dong_bo::bam_tay(crate::server::db::pool(), me.id, &source_id, true, confirm).await.map_err(loi_db)
}

/// Một trang của "Xem mục". `None` = không có danh sách này.
#[server]
pub async fn dlc_muc(loc: LocMuc) -> Result<Option<TrangMuc>, ServerFnError> {
    crate::api::auth::require_admin().await?;
    crate::server::du_lieu_chung::muc::trang(crate::server::db::pool(), &loc).await.map_err(loi_db)
}

/// Lưu, xóa mục chạy trong tác vụ riêng: người dùng đóng trang giữa chừng thì app và hàng chờ ghi Sheet vẫn khớp nhau.
#[cfg(feature = "ssr")]
pub async fn chay_het<T, F>(viec: F) -> Result<T, ServerFnError>
where
    T: Send + 'static,
    F: std::future::Future<Output = Result<T, sqlx::Error>> + Send + 'static,
{
    match tokio::spawn(viec).await {
        Ok(r) => r.map_err(loi_db),
        Err(e) => {
            tracing::error!("Dữ liệu chung: tác vụ dừng: {e}");
            Err(ServerFnError::new("Lỗi hệ thống, vui lòng thử lại."))
        }
    }
}

/// Thêm mục (`id` rỗng) hoặc sửa mục của một nguồn Hai chiều.
#[server]
pub async fn dlc_luu_muc(muc: MucInput) -> Result<MutationResult, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    chay_het(async move { crate::server::du_lieu_chung::sua::luu(crate::server::db::pool(), me.id, &muc).await }).await
}

/// Xóa mục: chờ duyệt ở "Chờ duyệt ghi Sheet".
#[server]
pub async fn dlc_xoa_muc(id: String) -> Result<MutationResult, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    chay_het(async move { crate::server::du_lieu_chung::sua::xoa(crate::server::db::pool(), me.id, &id).await }).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_trang_va_thanh_phan_trang() {
        assert_eq!((so_trang(0), so_trang(50), so_trang(51), so_trang(8420)), (1, 1, 2, 169));
        assert_eq!(cac_trang(1, 1), [1]);
        assert_eq!(cac_trang(1, 169), [1, 2, 3, 0, 169]);
        assert_eq!(cac_trang(80, 169), [1, 0, 79, 80, 81, 0, 169]);
        assert_eq!(cac_trang(3, 4), [1, 2, 3, 4]);
    }

    #[test]
    fn cot_goc_theo_cau_da_chot() {
        let c = cot_goc(None);
        assert_eq!(c.len(), 9);
        assert_eq!(c.iter().filter(|c| c.bat_buoc).map(|c| c.ten.as_str()).collect::<Vec<_>>(), ["ID Hạng mục", "Tên hạng mục"]);
        assert_eq!(c.iter().filter(|c| c.tim).count(), 5);
        assert_eq!(cot_goc(Some(&["ten".to_string()])).iter().filter(|c| c.tim).count(), 1);
    }
}
