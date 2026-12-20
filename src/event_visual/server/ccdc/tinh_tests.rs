//! Test LOGIC tính số lượng CHECKS-CC-DC (dữ liệu giả).

use super::*;

fn u(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

fn tb(n: u128, ten: &str, bp: &str, nguon: NguonSo, kho: i32, du_phong: bool) -> ThietBi {
    ThietBi { an_id: u(n), ten: ten.into(), bo_phan: bp.into(), nguon_so: nguon, co_trong_kho: kho, cong_du_phong: du_phong, hien: true }
}

fn dong(n: u128, bp: &str, loai: &str, line: i32, tu: i32, den: i32, dp: i32, sl: &[(u128, i32)]) -> TieuChuan {
    TieuChuan {
        an_id: u(1000 + n),
        bo_phan: bp.into(),
        loai_su_kien: loai.into(),
        so_line: line,
        khach_tu: tu,
        khach_den: den,
        du_phong: dp,
        so_luong: sl.iter().map(|(k, v)| (u(*k), *v)).collect(),
    }
}

fn tiec(id: i64, ngay: u32, slot: i32, loai: &str, vi_tri: &str, khach: Option<i32>) -> Tiec {
    Tiec {
        id,
        ngay: NaiveDate::from_ymd_opt(2026, 12, ngay).unwrap(),
        slot,
        ten: format!("Tiệc thử {id}"),
        loai: loai.into(),
        vi_tri: vi_tri.into(),
        khach,
        tam: Tam { san_khau_lon: 7, san_khau_nho: 1, catwalk_lon: 2, catwalk_nho: 0 },
    }
}

fn thiet_bi() -> Vec<ThietBi> {
    vec![
        tb(1, "Sân khấu · tấm 1,2×2,4", "KT", NguonSo::SanKhauLon, 20, false),
        tb(2, "Loa full", "KT", NguonSo::TieuChuan, 8, false),
        tb(3, "Micro cầm tay", "KT", NguonSo::TieuChuan, 16, true),
        tb(4, "Ghế tiệc", "FB", NguonSo::TieuChuan, 800, true),
    ]
}

fn tieu_chuan() -> Vec<TieuChuan> {
    vec![
        dong(1, "KT", "Tiệc cưới", 2, 200, 400, 10, &[(2, 4), (3, 4)]),
        dong(2, "KT", "Tiệc cưới", 3, 401, 800, 15, &[(2, 6), (3, 10)]),
        dong(3, "KT", "Hội nghị", 1, 1, 150, 0, &[(2, 1), (3, 2)]),
        dong(4, "FB", "Tiệc cưới", 2, 200, 400, 5, &[(4, 330)]),
    ]
}

#[test]
fn so_line_tu_vi_tri_hoac_bang_sanh() {
    assert_eq!(so_line_trong_vi_tri("NORA 3 - 4 LINES - TẦNG 2"), Some(4));
    assert_eq!(so_line_trong_vi_tri("FELIX 3 2 LINE"), Some(2));
    assert_eq!(so_line_trong_vi_tri("FELIX 1 - 4 lines"), Some(4));
    assert_eq!(so_line_trong_vi_tri("ONLINE 3"), None);
    assert_eq!(so_line_trong_vi_tri("FELIX 2 - LINES"), None);
    let sanh = vec![("FELIX 1".to_string(), 2), ("Nora 1".to_string(), 3)];
    assert_eq!(so_line("GRAND FELIX - TẦNG 1", &sanh), Some(9));
    assert_eq!(so_line("FELIX 1 - TẦNG 1", &sanh), Some(2));
    assert_eq!(so_line("NORA 1 - TẦNG 2", &sanh), Some(3));
    assert_eq!(so_line("NORA 1 - 6 LINES", &sanh), Some(6));
    assert_eq!(so_line("FELIX 12", &sanh), None);
}

#[test]
fn tim_dong_tieu_chuan() {
    let tc = tieu_chuan();
    // loại sự kiện khớp nguyên chữ, không phân biệt hoa thường (2a)
    assert_eq!(tim_dong(&tc, "KT", "TIỆC CƯỚI", Some(2), Some(320)).unwrap().an_id, u(1001));
    assert_eq!(tim_dong(&tc, "KT", " tiệc cưới ", Some(3), Some(401)).unwrap().an_id, u(1002));
    assert_eq!(tim_dong(&tc, "KT", "Tiệc cưới hỏi", Some(2), Some(320)).unwrap_err(), Thieu::LoaiSuKien);
    assert_eq!(tim_dong(&tc, "KT", "Tiệc cưới", Some(2), Some(500)).unwrap_err(), Thieu::Dong { so_line: 2, khach: 500 });
    assert_eq!(tim_dong(&tc, "KT", "Tiệc cưới", None, Some(300)).unwrap_err(), Thieu::SoLine);
    assert_eq!(tim_dong(&tc, "KT", "Tiệc cưới", Some(2), None).unwrap_err(), Thieu::SoKhach);
    // đúng bộ phận
    assert_eq!(tim_dong(&tc, "FB", "Hội nghị", Some(1), Some(100)).unwrap_err(), Thieu::LoaiSuKien);
    assert_eq!(so_khach(Some(300), Some(20)), Some(320));
    assert_eq!(so_khach(None, Some(20)), Some(20));
    assert_eq!(so_khach(None, None), None);
}

#[test]
fn du_phong_lam_tron_len() {
    assert_eq!(cong_du_phong(10, 15), 12); // 11,5 → 12
    assert_eq!(cong_du_phong(4, 10), 5); // 4,4 → 5
    assert_eq!(cong_du_phong(10, 10), 11);
    assert_eq!(cong_du_phong(10, 0), 10);
    assert_eq!(cong_du_phong(0, 50), 0);
}

#[test]
fn mot_tiec_va_thieu_tieu_chuan() {
    let (tb, tc) = (thiet_bi(), tieu_chuan());
    let t = tiec(1, 14, 18, "Tiệc cưới", "FELIX 1 - 2 LINES", Some(320));
    let c = can_cho_tiec(&t, &tb, &tc, &[]);
    assert!(c.thieu.is_empty());
    assert_eq!(c.so[&u(1)], Some(7)); // sân khấu: số tấm, không lấy từ tiêu chuẩn
    assert_eq!(c.so[&u(2)], Some(4)); // không tích dự phòng
    assert_eq!(c.so[&u(3)], Some(5)); // 4 + 10 % = 4,4 → 5
    assert_eq!(c.so[&u(4)], Some(347)); // 330 + 5 % = 346,5 → 347

    // loại sự kiện chưa có ở Kỹ thuật nhưng F&B cũng chưa có: không tính cho cả hai, cả hai vào thông báo
    let t2 = tiec(2, 14, 11, "Gala", "NORA 1 - 1 LINE", Some(100));
    let c2 = can_cho_tiec(&t2, &tb, &tc, &[]);
    assert_eq!(c2.so[&u(2)], None);
    assert_eq!(c2.so[&u(1)], None);
    assert_eq!(c2.thieu.iter().map(|(b, _)| b.as_str()).collect::<Vec<_>>(), ["FB", "KT"]);

    // Hội nghị có ở KT, không có ở FB: KT tính, FB không
    let t3 = tiec(3, 14, 8, "Hội nghị", "NORA 1 - 1 LINE", Some(100));
    let c3 = can_cho_tiec(&t3, &tb, &tc, &[]);
    assert_eq!(c3.so[&u(2)], Some(1));
    assert_eq!(c3.so[&u(4)], None);

    let can: HashMap<i64, CanTiec> = [(1, c), (2, c2), (3, c3)].into_iter().collect();
    let ds = vec![t, t2, t3];
    let ten: HashMap<String, String> = [("KT".to_string(), "Kỹ thuật".to_string()), ("FB".to_string(), "F&B".to_string())].into_iter().collect();
    // admin: mọi bộ phận
    let all = thong_bao(&ds, &can, &["KT".into(), "FB".into()], &ten);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].ten, "Tiệc thử 3");
    assert_eq!(all[0].bo_phan, ["F&B"]);
    assert_eq!(all[0].buoi, "8h · Sáng");
    assert_eq!(all[1].bo_phan, ["F&B", "Kỹ thuật"]);
    assert_eq!(all[1].loai, "Gala");
    assert_eq!(all[1].ngay, "14/12/2026");
    assert!(all[1].ly_do.contains("chưa có loại sự kiện"));
    // trưởng bộ phận Kỹ thuật: chỉ phần Kỹ thuật
    let kt = thong_bao(&ds, &can, &["KT".into()], &ten);
    assert_eq!(kt.len(), 1);
    assert_eq!(kt[0].ten, "Tiệc thử 2");
    assert_eq!(kt[0].bo_phan, ["Kỹ thuật"]);
}

fn ket_qua(ds: &[Tiec]) -> HashMap<i64, CanTiec> {
    let (tb, tc) = (thiet_bi(), tieu_chuan());
    ds.iter().map(|t| (t.id, can_cho_tiec(t, &tb, &tc, &[]))).collect()
}

#[test]
fn bang_tiec_sang_chieu() {
    let tb = thiet_bi();
    let ds = vec![
        tiec(1, 14, 11, "Tiệc cưới", "FELIX 3 - 2 LINES", Some(300)),
        tiec(2, 14, 8, "Hội nghị", "NORA 1,2 - 1 LINE", Some(100)),
        tiec(3, 14, 18, "Tiệc cưới", "FELIX 1,2 - 3 LINES", Some(500)),
    ];
    let can = ket_qua(&ds);
    let loa = &tb[1..2];

    // một tiệc (ô Sự kiện chọn một tiệc): một cột, Kết quả buổi của tiệc đó
    let b = dung_bang(&ds[..1], &can, loa);
    assert_eq!(b.cot.iter().map(|c| c.kieu.as_str()).collect::<Vec<_>>(), ["tiec"]);
    assert_eq!(b.ket_qua_cot, ["☀ Sáng"]);
    assert_eq!(b.hang[0].so, [Some(4)]);

    // chỉ tiệc sáng: không có Tổng sáng / Tổng chiều
    let b = dung_bang(&ds[..2], &can, loa);
    assert_eq!(b.cot[0].sanh, "NORA 1,2"); // 8h trước 11h
    assert_eq!(b.hang[0].so, [Some(1), Some(4)]);
    assert_eq!(b.hang[0].ket_qua, [0]); // 5 ≤ 8

    // cả sáng lẫn chiều: thêm Tổng sáng, Tổng chiều
    let b = dung_bang(&ds, &can, loa);
    assert_eq!(b.cot.iter().map(|c| c.ten.as_str()).collect::<Vec<_>>(), ["Tiệc thử 2", "Tiệc thử 1", "Tiệc thử 3", "Tổng sáng", "Tổng chiều"]);
    assert_eq!(b.hang[0].so, [Some(1), Some(4), Some(6), Some(5), Some(6)]);
    assert_eq!(b.ket_qua_cot, ["☀ Sáng", "☾ Chiều"]);
}

#[test]
fn bang_gon_mot_ngay() {
    let tb = thiet_bi();
    let ds = vec![
        tiec(1, 14, 11, "Tiệc cưới", "FELIX 3 - 2 LINES", Some(300)),
        tiec(2, 14, 8, "Hội nghị", "NORA 1,2 - 1 LINE", Some(100)),
        tiec(3, 14, 18, "Tiệc cưới", "FELIX 1,2 - 3 LINES", Some(500)),
    ];
    let can = ket_qua(&ds);
    // loa: sáng 1 + 4 = 5, chiều 6, ngày = 5 + 6 = 11 (5.2a); kho 8 → Đủ, Đủ, thiếu 3
    let b = dung_bang_gon(&ds, &can, &tb[1..2]);
    assert_eq!(b.cot.iter().map(|c| c.ten.as_str()).collect::<Vec<_>>(), COT_GON);
    assert_eq!(b.hang[0].so, [Some(5), Some(6), Some(11)]);
    assert_eq!(b.hang[0].kho, 8);
    assert_eq!(b.hang[0].ket_qua, [0, 0, 3]);
    // ngày không có tiệc: mọi cột 0, Đủ
    let b = dung_bang_gon(&[], &can, &tb[1..2]);
    assert_eq!(b.hang[0].so, [Some(0), Some(0), Some(0)]);
    assert_eq!(b.hang[0].ket_qua, [0, 0, 0]);
}

#[test]
fn bang_gon_tuan_thang_lay_ngay_lon_nhat() {
    let tb = thiet_bi();
    let ds = vec![
        tiec(1, 14, 11, "Tiệc cưới", "FELIX 3 - 2 LINES", Some(300)),
        tiec(2, 14, 8, "Tiệc cưới", "NORA 1 - 2 LINES", Some(300)),
        tiec(3, 15, 18, "Tiệc cưới", "FELIX 1,2 - 3 LINES", Some(500)),
        tiec(5, 15, 11, "Hội nghị", "NORA 1,2 - 1 LINE", Some(100)),
        tiec(4, 16, 18, "Gala", "FELIX 1,2 - 3 LINES", Some(500)),
    ];
    let can = ket_qua(&ds);
    // loa: 14/12 sáng 8, chiều 0, ngày 8; 15/12 sáng 1, chiều 6, ngày 7; 16/12 Gala thiếu tiêu chuẩn = 0
    // → Sáng = 8 (14/12), Chiều = 6 (15/12), Ngày = 8 (14/12) (5.3a)
    let b = dung_bang_gon(&ds, &can, &tb[1..2]);
    assert_eq!(b.hang[0].so, [Some(8), Some(6), Some(8)]);
    assert_eq!(b.hang[0].ket_qua, [0, 0, 0]);
    let mut loa6 = tb[1..2].to_vec();
    loa6[0].co_trong_kho = 6;
    let b = dung_bang_gon(&ds, &can, &loa6);
    assert_eq!(b.hang[0].ket_qua, [2, 0, 2]);
    // micro (có tích dự phòng): 14/12 sáng 5 + 5 = 10; 15/12 chiều 10 + 15 % = 11,5 → 12, sáng hội nghị
    let b = dung_bang_gon(&ds, &can, &tb[2..3]);
    assert_eq!(b.hang[0].so[0], Some(10));
    assert_eq!(b.hang[0].so[1], Some(12));
}

#[test]
fn chip_chon_tiec() {
    let ds = vec![tiec(1, 14, 18, "Tiệc cưới", "FELIX 3", Some(300)), tiec(2, 14, 8, "Hội nghị", "NORA 1,2", Some(100))];
    let all = chip_tiec(&ds, None);
    assert_eq!(all.iter().map(|c| (c.id, c.chon, c.sang)).collect::<Vec<_>>(), [(2, true, true), (1, true, false)]);
    let one = chip_tiec(&ds, Some(&[1]));
    assert_eq!(one.iter().map(|c| c.chon).collect::<Vec<_>>(), [false, true]);
}
