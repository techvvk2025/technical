//! Test LOGIC tính số lượng CHECKS-CC-DC (dữ liệu giả).

use super::*;

fn u(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

fn tb(n: u128, ten: &str, bp: &str, nguon: NguonSo, kho: i32, du_phong: bool) -> ThietBi {
    ThietBi { an_id: u(n), ten: ten.into(), bo_phan: bp.into(), nguon_so: nguon, co_trong_kho: kho, cong_du_phong: du_phong, hien: true, cach_tinh: None, nhom_id: None, kieu_a: false, tu_khoa_nhom: vec![] }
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
        thuc_don: None,
        thuc_uong: None,
        sap_xep: None,
        hinh_thuc: None,
        cu_the: None,
        chu_beo: String::new(),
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
    assert_eq!(b.hang[0].chua_du, [false, false, false]);
}

/// Còn tiệc chưa tính được (thiếu số khách) thì không kết luận "Đủ"; đã thiếu thì vẫn báo thiếu.
#[test]
fn con_tiec_chua_tinh_thi_khong_bao_du() {
    use crate::event_visual::api::ccdc::KetQua;
    let tb = thiet_bi();
    let o = |b: &Bang| b.hang[0].o_ket_qua().collect::<Vec<_>>();
    let chieu_trong = vec![
        tiec(1, 14, 11, "Tiệc cưới", "FELIX 3 - 2 LINES", Some(300)),
        tiec(2, 14, 18, "Tiệc cưới", "FELIX 1,2 - 3 LINES", None),
    ];
    let can = ket_qua(&chieu_trong);
    assert_eq!(o(&dung_bang_gon(&chieu_trong, &can, &tb[1..2])), [KetQua::Du, KetQua::ChuaDuLieu, KetQua::ChuaDuLieu]);
    assert_eq!(o(&dung_bang(&chieu_trong, &can, &tb[1..2])), [KetQua::Du, KetQua::ChuaDuLieu]);
    let thieu = vec![
        tiec(1, 14, 18, "Tiệc cưới", "FELIX 1,2 - 3 LINES", Some(500)),
        tiec(2, 14, 11, "Tiệc cưới", "FELIX 3 - 2 LINES", Some(300)),
        tiec(3, 14, 8, "Hội nghị", "NORA 1,2 - 1 LINE", Some(100)),
        tiec(4, 14, 18, "Tiệc cưới", "FELIX 1,2 - 3 LINES", None),
    ];
    let can = ket_qua(&thieu);
    assert_eq!(o(&dung_bang_gon(&thieu, &can, &tb[1..2])), [KetQua::Du, KetQua::ChuaDuLieu, KetQua::Thieu(3)]);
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

fn tiec_beo(menu: &str, uong: &str, sap_xep: &str, hinh_thuc: &str) -> Tiec {
    Tiec {
        thuc_don: Some(menu.into()),
        thuc_uong: Some(uong.into()),
        sap_xep: Some(sap_xep.into()),
        hinh_thuc: Some(hinh_thuc.into()),
        ..tiec(9, 20, 18, "HAPPY WEDDING", "FELIX 1 - 2 LINES", Some(481))
    }
}

fn tk(bp: &str, uong: bool, chu: &str, dc: &[(u128, i32, bool)]) -> TuKhoa {
    TuKhoa { bo_phan: bp.into(), thuc_uong: uong, tu_khoa: chu.into(), dung_cu: dc.iter().map(|(a, n, b)| (u(*a), *n, *b)).collect() }
}

fn cau_hinh() -> (Vec<ThietBi>, CauHinh) {
    let mut ghe = tb(20, "Ghế", "FB", NguonSo::TieuChuan, 600, false);
    ghe.cach_tinh = Some(CachTinh::Khach);
    let tbs = vec![
        ghe,
        tb(21, "Khăn bàn", "FB", NguonSo::TieuChuan, 60, true),
        tb(22, "Ly bia", "FB", NguonSo::TieuChuan, 1000, false),
        tb(23, "Jug", "FB", NguonSo::TieuChuan, 40, false),
        tb(30, "Chén súp", "BEP", NguonSo::TieuChuan, 600, false),
        tb(31, "Dĩa bánh mì", "BEP", NguonSo::TieuChuan, 600, false),
        tb(32, "Dĩa lớn", "BEP", NguonSo::TieuChuan, 100, false),
    ];
    let mut cfg = CauHinh::default();
    cfg.mac_dinh.insert("FB".into(), CachTinh::Ban);
    cfg.mac_dinh.insert("BEP".into(), CachTinh::Mon);
    cfg.he_so = vec![
        HeSo { thiet_bi: u(20), loai: String::new(), he_so: 1.0 },
        HeSo { thiet_bi: u(21), loai: String::new(), he_so: 1.0 },
        HeSo { thiet_bi: u(21), loai: "happy wedding".into(), he_so: 2.0 },
    ];
    cfg.tu_khoa = vec![
        tk("BEP", false, "Súp", &[(30, 1, false)]),
        tk("BEP", false, "Bánh mì", &[(31, 1, false)]),
        tk("BEP", false, "Gà", &[(32, 1, true)]),
        tk("FB", true, "Bia", &[(22, 2, false), (23, 1, true)]),
    ];
    // dòng tiêu chuẩn FB có dự phòng 10 % (Khăn bàn có tích "Cộng dự phòng %")
    cfg.tc = vec![dong(9, "FB", "Happy Wedding", 2, 1, 1000, 10, &[])];
    (tbs, cfg)
}

#[test]
fn cach_tinh_theo_khach_ban_mon_thuc_uong() {
    let (mut tbs, cfg) = cau_hinh();
    tbs[2].cach_tinh = Some(CachTinh::ThucUong);
    tbs[3].cach_tinh = Some(CachTinh::ThucUong);
    let menu = "Set Menu Mặn - Portion (x473 KHÁCH)\nSúp Kem\n**\nBò Hầm - Bánh Mì\n**\nGà Quay\nSet Menu Chay - Portion (x08 khách)\nSúp Nấm";
    let t = tiec_beo(menu, "Nước ngọt, bia lon 330ml. Phục vụ bia bằng jug", "Set up 47 bàn tròn (44 bàn chính thức, 03 bàn dự phòng) - 11 khách/bàn", "Dinner - Portion");
    let c = can_theo_cau_hinh(&t, &tbs, &cfg);
    assert!(c.thieu.is_empty(), "{:?}", c.thieu);
    assert_eq!(c.so[&u(20)], Some(481)); // ghế theo khách × 1
    assert_eq!(c.so[&u(21)], Some(104)); // khăn bàn theo bàn × 2 (Happy Wedding) = 94, + 10 % → 104
    assert_eq!(c.so[&u(22)], Some(962)); // ly bia 2 / khách
    assert_eq!(c.so[&u(23)], Some(47)); // jug 1 / bàn
    assert_eq!(c.so[&u(30)], Some(481)); // súp ở cả set mặn và set chay
    assert_eq!(c.so[&u(31)], Some(473));
    assert_eq!(c.so[&u(32)], Some(473)); // Portion: món chia vẫn theo khách
    // chia món tại bàn: dĩa lớn (món chia) theo bàn của set mặn
    let t2 = Tiec { hinh_thuc: Some("Phục vụ chia món tại bàn".into()), ..t.clone() };
    let c2 = can_theo_cau_hinh(&t2, &tbs, &cfg);
    assert_eq!(c2.so[&u(32)], Some(47));
    assert_eq!(c2.so[&u(30)], Some(481)); // chén cá nhân vẫn theo khách

    // O13 Cụ thể có số khách set Mặn / Chay: dùng thay dòng đầu set của ô 14
    let t4 = Tiec { cu_the: Some("Set menu mặn - share (x400)\nSet menu chay - portion (x01)".into()), ..t.clone() };
    let c4 = can_theo_cau_hinh(&t4, &tbs, &cfg);
    assert_eq!(c4.so[&u(30)], Some(401)); // súp: 400 mặn + 1 chay
    assert_eq!(c4.so[&u(31)], Some(400)); // bánh mì chỉ ở set mặn
    // O13 không có số: giữ dòng đầu ô 14
    let t5 = Tiec { cu_the: Some("Set menu mặn - share".into()), ..t.clone() };
    assert_eq!(can_theo_cau_hinh(&t5, &tbs, &cfg).so[&u(30)], Some(481));

    // BEO quét trước bản này: thiếu thực đơn / thức uống, chỉ thiết bị đó không tính
    let t3 = Tiec { thuc_don: None, thuc_uong: None, sap_xep: None, ..t.clone() };
    let c3 = can_theo_cau_hinh(&t3, &tbs, &cfg);
    assert_eq!(c3.so[&u(30)], None);
    assert_eq!(c3.so[&u(20)], Some(481));
    assert_eq!(c3.so[&u(21)], None); // không có ô 18, không có số khách mỗi bàn
    let ly: Vec<String> = c3.thieu.iter().map(|(_, w)| w.cau()).collect();
    assert!(ly.iter().any(|l| l.contains("thực đơn")) && ly.iter().any(|l| l.contains("số bàn")) && ly.iter().any(|l| l.contains("thức uống")), "{ly:?}");
    // hệ số chưa nhập
    let mut cfg2 = cfg.clone();
    cfg2.he_so.retain(|h| h.thiet_bi != u(20));
    let c4 = can_theo_cau_hinh(&t, &tbs, &cfg2);
    assert_eq!(c4.so[&u(20)], None);
    assert!(c4.thieu.iter().any(|(bp, w)| bp == "FB" && *w == Thieu::HeSo("Ghế".into())));
    // FB không dùng bảng tiêu chuẩn: không báo thiếu loại sự kiện dù không có dòng khớp
    let t5 = Tiec { loai: "Gala".into(), ..t.clone() };
    let c5 = can_theo_cau_hinh(&t5, &tbs, &cfg);
    assert!(c5.thieu.is_empty(), "{:?}", c5.thieu);
    assert_eq!(c5.so[&u(21)], Some(47)); // hệ số mọi loại = 1, không có dự phòng
}

#[test]
fn so_ban_tu_khach_khi_o_18_khong_ghi_so_ban() {
    let t = Tiec { sap_xep: Some("Bàn tròn, 10 khách/bàn".into()), ..tiec(1, 1, 18, "X", "", Some(95)) };
    assert_eq!(so_ban_tiec(&t), Some(10));
}

#[test]
fn tu_khoa_beo_cua_nhom() {
    let nhom = |x: &mut ThietBi, k: &[&str]| x.tu_khoa_nhom = k.iter().map(|s| s.to_string()).collect();
    let mut ds = thiet_bi();
    nhom(&mut ds[1], &["âm thanh", "loa"]);
    let mut t = tiec(1, 1, 18, "Tiệc cưới", "NORA 1 - 2 LINES", Some(300));
    let so = |t: &Tiec, ds: &[ThietBi]| can_cho_tiec(t, ds, &tieu_chuan(), &[]);
    // Phiếu có từ khóa (bỏ dấu, không phân biệt hoa thường): tính như thường
    t.chu_beo = "- Hệ thống ÂM THANH\nPhông màn trắng".into();
    let co = so(&t, &ds);
    assert_eq!((co.so[&u(2)], co.so[&u(3)]), (Some(4), Some(5)));
    // Không có từ khóa nào: thiết bị của nhóm là 0, thiết bị khác giữ nguyên. "Hoa loan" không phải "loa"
    t.chu_beo = "Hoa loan, phông màn".into();
    let khong = so(&t, &ds);
    assert_eq!((khong.so[&u(2)], khong.so[&u(3)], khong.so[&u(4)]), (Some(0), co.so[&u(3)], co.so[&u(4)]));
    t.chu_beo.clear();
    assert_eq!(so(&t, &ds).so[&u(2)], Some(0));
    // Mọi thiết bị của bộ phận đều không dùng thì không báo thiếu tiêu chuẩn cho bộ phận đó
    t.loai = "Loại chưa khai".into();
    for x in &mut ds[..3] {
        nhom(x, &["loa"]);
    }
    assert_eq!(so(&t, &ds).thieu.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["FB"]);
}
