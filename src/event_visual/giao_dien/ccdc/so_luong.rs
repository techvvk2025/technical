//! GIAO DIỆN thẻ 1 "Số lượng thiết bị dùng cho tiệc" (bản vẽ `CheckThietBi`, sửa theo người dùng 20/12/2026):
//! khối trên cố định khi cuộn (tiêu đề trang + dòng lọc: Ngày · Tuần · Tháng, ‹ ngày ▾ ›, Hôm nay, ô Sự kiện (chỉ Ngày),
//! Bộ phận, Xuất Excel · PDF) → dòng thông báo tiệc chưa có trong tiêu chuẩn (chỉ hiện khi có) → bảng.
//! Bảng: chọn một tiệc thì bảng theo tiệc (như cũ); Ngày – Tất cả, Tuần, Tháng thì bảng thu gọn.

use super::chung::*;
use super::url_so_luong;
use crate::components::ui::TheoQuyen;
use crate::event_visual::api::ccdc::*;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

const NAV_BTN: &str = "flex size-10 items-center justify-center rounded-lg border border-ui-line-strong bg-ui-surface text-sm text-ui-ink! no-underline hover:bg-ui-chip-soft";
const SANG_BG: &str = "bg-[#fbf7e9]";
const CHIEU_BG: &str = "bg-[#f3f3f8]";

fn hall_class(label: &str) -> &'static str {
    if label.to_uppercase().contains("NORA") {
        "inline-flex h-[1.25rem] items-center rounded-md bg-ui-hall-nora-bg px-1.5 text-[0.6875rem] font-bold text-ui-hall-nora-ink"
    } else {
        "inline-flex h-[1.25rem] items-center rounded-md bg-ui-hall-felix-bg px-1.5 text-[0.6875rem] font-bold text-ui-hall-felix-ink"
    }
}

#[component]
pub fn TheSoLuong(v: CcdcView, children: Children) -> impl IntoView {
    let navigate = use_navigate();
    let base = CcdcQuery { pham_vi: v.pham_vi.clone(), ngay: v.ngay.clone(), bo_phan: v.bo_phan.clone(), tiec: None };
    let go = {
        let navigate = navigate.clone();
        move |q: CcdcQuery| navigate(&url_so_luong(&q), Default::default())
    };

    // Phạm vi
    let pham_vi = [("ngay", "Ngày"), ("tuan", "Tuần"), ("thang", "Tháng")]
        .into_iter()
        .map(|(k, chu)| {
            let on = v.pham_vi == k;
            let q = CcdcQuery { pham_vi: k.to_string(), ..base.clone() };
            let go = go.clone();
            view! {
                <button
                    type="button"
                    class=if on { "min-h-9 cursor-pointer rounded-lg bg-ui-accent px-4 text-sm font-semibold text-white" } else { "min-h-9 cursor-pointer rounded-lg px-4 text-sm text-ui-ink hover:bg-ui-chip-soft" }
                    aria-pressed=on.to_string()
                    on:click=move |_| go(q.clone())
                >
                    {chu}
                </button>
            }
        })
        .collect_view();

    let la_thang = v.pham_vi == "thang";
    // Ô ngày: input trong suốt phủ lên nhãn; bấm thì mở lịch bằng showPicker() (bấm vào phần chữ của ô date trong
    // suốt không tự mở lịch trên Chrome máy tính — lỗi "ô ngày chưa chọn được", 20/12/2026).
    let o_ngay = NodeRef::<leptos::html::Input>::new();
    let mo_lich = move |_| {
        #[cfg(feature = "hydrate")]
        if let Some(el) = o_ngay.get() {
            let _ = el.show_picker();
        }
    };
    let link = |d: &str| url_so_luong(&CcdcQuery { ngay: d.to_string(), ..base.clone() });
    let on_pick = {
        let go = go.clone();
        let base = base.clone();
        move |ev: leptos::ev::Event| {
            let val = event_target_value(&ev);
            let ngay = if val.len() == 7 { format!("{val}-01") } else { val };
            if !ngay.is_empty() {
                go(CcdcQuery { ngay, ..base.clone() });
            }
        }
    };
    let on_bo_phan = {
        let go = go.clone();
        let base = base.clone();
        move |ev: leptos::ev::Event| go(CcdcQuery { bo_phan: event_target_value(&ev), tiec: None, ..base.clone() })
    };
    let bo_phan_opts = {
        let mut o: Vec<(String, String)> = v.bo_phan_chon.iter().map(|b| (b.ma.clone(), b.ten.clone())).collect();
        if v.tat_ca {
            o.push((String::new(), "Tất cả bộ phận".to_string()));
        }
        let chon = v.bo_phan.clone();
        o.into_iter().map(|(ma, ten)| view! { <option value=ma.clone() selected=ma == chon>{ten}</option> }).collect_view()
    };
    let ten_bo_phan = if v.bo_phan.is_empty() {
        "Tất cả bộ phận".to_string()
    } else {
        v.bo_phan_chon.iter().find(|b| b.ma == v.bo_phan).map(|b| b.ten.clone()).unwrap_or_default()
    };

    // Xuất (quyền "Xuất file" của Lịch tiệc)
    let dang_xuat = RwSignal::new(false);
    let loi_xuat = RwSignal::new(None::<String>);
    let q_xuat = CcdcQuery { tiec: v.tiec_chon.map(|id| vec![id]), ..base.clone() };
    let xuat_excel = move |_| {
        let q = q_xuat.clone();
        dang_xuat.set(true);
        loi_xuat.set(None);
        leptos::task::spawn_local(async move {
            match ccdc_xuat_excel(q).await {
                Ok(f) => tai_file(&f.ten, &f.base64),
                Err(e) => loi_xuat.set(Some(super::super::khung::err_text(&e))),
            }
            dang_xuat.set(false);
        });
    };
    let html = html_in(&v, &ten_bo_phan);
    let xuat_pdf = move |_| in_pdf(&html);

    // Ô "Sự kiện" (chỉ phạm vi Ngày): Tất cả hoặc một tiệc.
    let o_su_kien = (v.pham_vi == "ngay").then(|| {
        let go = go.clone();
        let base = base.clone();
        let on_su_kien = move |ev: leptos::ev::Event| {
            let id = event_target_value(&ev).parse::<i64>().ok();
            go(CcdcQuery { tiec: id.map(|i| vec![i]), ..base.clone() })
        };
        let chon = v.tiec_chon;
        let opts = v
            .tiec
            .iter()
            .map(|t| {
                let nhan = format!("{} {} · {}", if t.sang { "☀" } else { "☾" }, t.sanh, t.ten);
                view! { <option value=t.id.to_string() selected=chon == Some(t.id)>{nhan}</option> }
            })
            .collect_view();
        view! {
            <label class="flex min-h-10 max-w-[22.5rem] items-center gap-2 max-md:w-full max-md:max-w-none rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm">
                <span class="whitespace-nowrap text-ui-muted">"Sự kiện"</span>
                <select class="min-w-0 cursor-pointer truncate max-md:flex-1 border-0 bg-transparent font-semibold" on:change=on_su_kien aria-label="Sự kiện">
                    <option value="" selected=chon.is_none()>"Tất cả"</option>
                    {opts}
                </select>
            </label>
        }
    });

    let thong_bao = (!v.thieu.is_empty()).then(|| {
        let ds = v.thieu.clone();
        view! {
            <div role="status" class="rounded-xl border border-[#f2d3a6] bg-ui-warn-bg px-4 py-3 text-sm text-ui-warn-ink max-md:max-h-[32dvh] max-md:overflow-y-auto">
                <b>"Tiệc chưa có trong tiêu chuẩn, cần bổ sung:"</b>
                <ul class="m-0 mt-1 list-disc pl-5">
                    {ds
                        .into_iter()
                        .map(|t| {
                            view! {
                                <li>
                                    {format!("{} · {} · ", t.ngay, t.buoi)}
                                    <b>{t.ten}</b>
                                    {format!(" · Loại sự kiện: {} · Bộ phận còn thiếu: {} ({})", if t.loai.is_empty() { "(trống)".to_string() } else { t.loai }, t.bo_phan.join(", "), t.ly_do)}
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </div>
        }
    });

    view! {
        <div class="dau-co-dinh flex flex-col gap-3">
        {children()}
        <div class="flex flex-wrap items-center gap-2">
            <div class="flex rounded-[10px] border border-ui-line-strong bg-ui-surface p-1 max-md:order-first max-md:flex-1 max-md:*:flex-1" role="group" aria-label="Phạm vi">{pham_vi}</div>
            <div class="flex items-center gap-2 max-md:w-full">
            <a href=link(&v.truoc) class=NAV_BTN aria-label="Trước">"‹"</a>
            <span class="relative flex min-h-10 items-center whitespace-nowrap rounded-lg max-md:flex-1 max-md:justify-center border border-ui-line-strong bg-ui-surface px-3.5 text-sm font-semibold">
                {format!("{} ▾", v.nhan_ngay)}
                <input
                    node_ref=o_ngay
                    type=if la_thang { "month" } else { "date" }
                    aria-label="Chọn ngày"
                    on:click=mo_lich
                    class="absolute inset-0 size-full min-w-0! cursor-pointer border-0! p-0! opacity-0"
                    prop:value=if la_thang { v.ngay.chars().take(7).collect::<String>() } else { v.ngay.clone() }
                    on:change=on_pick
                />
            </span>
            <a href=link(&v.sau) class=NAV_BTN aria-label="Sau">"›"</a>
            </div>
            <a href=link(&v.hom_nay) class="max-md:order-first flex min-h-10 items-center rounded-[10px] border border-ui-line-strong bg-ui-surface px-3.5 text-sm text-ui-ink! no-underline hover:bg-ui-chip-soft">
                "Hôm nay"
            </a>
            {o_su_kien}
            <label class="flex min-h-10 min-w-0 items-center gap-2 rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm max-md:flex-1">
                <span class="whitespace-nowrap text-ui-muted">"Bộ phận"</span>
                <select class="min-w-0 cursor-pointer truncate max-md:flex-1 border-0 bg-transparent font-semibold" on:change=on_bo_phan disabled=!v.tat_ca && v.bo_phan_chon.len() < 2>
                    {bo_phan_opts}
                </select>
            </label>
            <TheoQuyen feature="events.export">
            <div class="ml-auto flex items-center gap-1 rounded-[10px] border border-ui-line-strong bg-ui-surface p-1 text-sm">
                <span class="px-2 text-ui-muted max-md:hidden">"Xuất"</span>
                <button type="button" class="min-h-8 cursor-pointer rounded-md bg-ui-chip px-3 font-semibold text-ui-accent disabled:opacity-50" on:click=xuat_excel.clone() disabled=move || dang_xuat.get()>
                    "Excel"
                </button>
                <button type="button" class="min-h-8 cursor-pointer rounded-md bg-ui-chip px-3 font-semibold text-ui-accent" on:click=xuat_pdf.clone()>
                    "PDF"
                </button>
            </div>
            </TheoQuyen>
        </div>
        {move || loi_xuat.get().map(|e| view! { <p class="m-0 text-sm text-ui-danger">{e}</p> })}
        </div>
        {thong_bao}
        <TheDienThoai v=v.clone()/>
        {if v.gon { view! { <BangGon v/> }.into_any() } else { view! { <Bang v/> }.into_any() }}
    }
}

/// Điện thoại: mỗi thiết bị một thẻ thay cho bảng (chuẩn điện thoại chung). Bảng thu gọn: 3 ô Sáng · Chiều · Ngày kèm
/// kết quả; một tiệc: số cần dùng và kết quả. Cùng dữ liệu, cùng cách ghi với bảng trên máy tính.
#[component]
fn TheDienThoai(v: CcdcView) -> impl IntoView {
    let gon = v.gon;
    let tiec = v
        .cot
        .iter()
        .filter(|c| c.kieu == "tiec")
        .map(|c| {
            view! {
                <div class=format!("flex flex-wrap items-center gap-2 rounded-xl border border-ui-line px-3 py-2 text-sm {}", if c.sang == Some(false) { CHIEU_BG } else { SANG_BG })>
                    <span class=hall_class(&c.sanh)>{c.sanh.clone()}</span>
                    <b>{c.ten.clone()}</b>
                    <span class="text-xs text-ui-muted">{c.phu.clone()}</span>
                </div>
            }
        })
        .collect_view();
    let the = v
        .hang
        .iter()
        .map(|h| {
            let o = if gon {
                h.so.iter()
                    .zip(h.o_ket_qua())
                    .zip(v.cot.iter())
                    .enumerate()
                    .map(|(i, ((s, k), c))| {
                        let (nen, icon) = match i {
                            0 => (SANG_BG, "☀ "),
                            1 => (CHIEU_BG, "☾ "),
                            _ => ("bg-ui-chip-soft", ""),
                        };
                        view! {
                            <div class=format!("{nen} flex min-w-0 flex-1 basis-0 flex-col items-center gap-0.5 rounded-lg px-1 py-1.5 text-center")>
                                <span class="text-[0.6875rem] text-ui-muted">{format!("{icon}{}", c.ten)}</span>
                                <span class="font-semibold">{so_hien(*s)}</span>
                                <span class="*:whitespace-normal!">{o_ket_qua_gon(k)}</span>
                            </div>
                        }
                    })
                    .collect_view()
                    .into_any()
            } else {
                let so = h
                    .so
                    .iter()
                    .zip(v.cot.iter())
                    .map(|(s, c)| {
                        let nhan = if c.kieu == "tiec" { "Cần dùng".to_string() } else { c.ten.clone() };
                        view! { <span class="text-ui-muted">{nhan}" "<b class="text-ui-ink">{so_hien(*s)}</b></span> }
                    })
                    .collect_view();
                let kq = h.o_ket_qua().map(o_ket_qua_gon).collect_view();
                view! { <div class="flex w-full flex-wrap items-center justify-between gap-x-4 gap-y-1">{so}{kq}</div> }.into_any()
            };
            view! {
                <li class="the-noi rounded-xl border border-ui-line bg-ui-surface p-3 text-sm">
                    <div class="flex items-baseline justify-between gap-3">
                        <b class="min-w-0 [overflow-wrap:anywhere]">{h.ten.clone()}</b>
                        <span class="whitespace-nowrap text-xs text-ui-muted">"Trong kho "<b class="text-sm text-ui-ink">{h.kho}</b></span>
                    </div>
                    <div class="mt-2 flex gap-1.5">{o}</div>
                </li>
            }
        })
        .collect_view();
    view! {
        <div class="flex flex-col gap-2 md:hidden">
            {(!gon).then_some(tiec)}
            <ul class="m-0 flex list-none flex-col gap-2 p-0">{the}</ul>
        </div>
    }
}

#[component]
fn Bang(v: CcdcView) -> impl IntoView {
    let so_sang = v.cot.iter().filter(|c| c.kieu == "tiec" && c.sang == Some(true)).count();
    let so_chieu = v.cot.iter().filter(|c| c.kieu == "tiec" && c.sang == Some(false)).count();
    let co_tiec = so_sang + so_chieu > 0;
    let nhom = co_tiec.then(|| {
        view! {
            {(so_sang > 0).then(|| view! { <th colspan=so_sang class=format!("{SANG_BG} px-2 py-1.5 text-center text-xs font-semibold text-ui-am-ink")>"☀ Sáng"</th> })}
            {(so_chieu > 0).then(|| view! { <th colspan=so_chieu class=format!("{CHIEU_BG} px-2 py-1.5 text-center text-xs font-semibold text-ui-pm")>"☾ Chiều"</th> })}
        }
    });
    let tong_tren = v
        .cot
        .iter()
        .filter(|c| c.kieu != "tiec")
        .map(|c| view! { <th rowspan=2 class="px-3 py-2 text-center align-bottom text-xs font-semibold text-ui-muted">{c.ten.clone()}</th> })
        .collect_view();
    let tiec_duoi = v
        .cot
        .iter()
        .filter(|c| c.kieu == "tiec")
        .map(|c| {
            let bg = if c.sang == Some(false) { CHIEU_BG } else { SANG_BG };
            view! {
                <th class=format!("{bg} px-3 py-1.5 text-center align-top text-xs font-normal")>
                    <div class="flex flex-col items-center gap-0.5">
                        <span class=hall_class(&c.sanh)>{c.sanh.clone()}</span>
                        <span class="text-ui-ink">{c.ten.clone()}</span>
                        <span class="text-[0.6875rem] text-ui-muted">{c.phu.clone()}</span>
                    </div>
                </th>
            }
        })
        .collect_view();
    let kq_duoi = v
        .ket_qua_cot
        .iter()
        .map(|k| view! { <th class="px-3 py-1.5 text-center text-xs font-normal text-ui-muted">{k.clone()}</th> })
        .collect_view();
    let so_kq = v.ket_qua_cot.len();
    let cot = v.cot.clone();
    let hang = v
        .hang
        .iter()
        .map(|h| {
            let o = h
                .so
                .iter()
                .zip(cot.iter())
                .map(|(s, c)| {
                    let (bg, dam) = match (c.kieu.as_str(), c.sang) {
                        ("tiec", Some(false)) => (CHIEU_BG, ""),
                        ("tiec", _) => (SANG_BG, ""),
                        _ => ("", "font-semibold"),
                    };
                    view! { <td class=format!("{bg} {dam} px-3 py-2 text-center")>{so_hien(*s)}</td> }
                })
                .collect_view();
            let kq = h
                .o_ket_qua()
                .map(|k| {
                    let o = match k {
                        KetQua::Thieu(n) => {
                            let lop = "whitespace-nowrap rounded-md bg-ui-late-bg px-2 py-0.5 text-xs font-semibold text-ui-late-ink";
                            view! { <span class=lop>{format!("Thiếu {n}")}</span> }.into_any()
                        }
                        k => o_du_hoac_chua(k),
                    };
                    view! { <td class="px-3 py-2 text-center">{o}</td> }
                })
                .collect_view();
            view! {
                <tr class="border-t border-ui-line-soft">
                    <td class="whitespace-nowrap px-3 py-2 text-sm font-semibold">{h.ten.clone()}</td>
                    {o}
                    <td class="px-3 py-2 text-center">{h.kho}</td>
                    {kq}
                </tr>
            }
        })
        .collect_view();
    view! {
        <div class=format!("{KHUNG} bang-cuon max-md:hidden")>
            <table class="w-full border-collapse text-sm">
                <thead>
                    <tr>
                        <th rowspan=2 class="px-3 py-2 text-left align-bottom text-xs font-semibold text-ui-muted">"Thiết bị"</th>
                        {nhom}
                        {tong_tren}
                        <th rowspan=2 class="px-3 py-2 text-center align-bottom text-xs font-semibold text-ui-muted">"Có trong kho"</th>
                        {(so_kq > 0).then(|| view! { <th colspan=so_kq class="px-3 py-1.5 text-center text-xs font-semibold text-ui-muted">"Kết quả"</th> })}
                    </tr>
                    <tr>{tiec_duoi}{kq_duoi}</tr>
                </thead>
                <tbody>{hang}</tbody>
            </table>
        </div>
    }
}

/// Ô "Đủ" hoặc "Chưa đủ dữ liệu" (còn tiệc chưa tính được, xem khung thông báo trên bảng).
fn o_du_hoac_chua(k: KetQua) -> AnyView {
    if k == KetQua::ChuaDuLieu {
        view! { <span class="whitespace-nowrap text-xs font-semibold text-ui-muted">{CHUA_DU_LIEU}</span> }.into_any()
    } else {
        view! { <span class="rounded-md bg-ui-beo-bg px-2 py-0.5 text-xs font-semibold text-ui-beo-ink">"Đủ"</span> }.into_any()
    }
}

/// Ô kết quả của bảng thu gọn: "Đủ", "-N" chữ đỏ in đậm (người dùng chọn 20/12/2026) hoặc "Chưa đủ dữ liệu".
fn o_ket_qua_gon(k: KetQua) -> AnyView {
    match k {
        KetQua::Thieu(n) => view! { <span class="whitespace-nowrap font-bold text-ui-danger">{format!("-{n}")}</span> }.into_any(),
        k => o_du_hoac_chua(k),
    }
}

/// Bảng thu gọn (Ngày – Tất cả sự kiện, Tuần, Tháng): Thiết bị · Số lượng trong kho · Tổng SL Sáng · Tổng SL Chiều ·
/// Tổng SL Ngày, mỗi cột tổng có ô kết quả kế bên.
#[component]
fn BangGon(v: CcdcView) -> impl IntoView {
    let nen = |i: usize| match i {
        0 => SANG_BG,
        1 => CHIEU_BG,
        _ => "",
    };
    let dau = v
        .cot
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let icon = match i {
                0 => "☀ ",
                1 => "☾ ",
                _ => "",
            };
            view! { <th colspan=2 class=format!("{} px-3 py-2 text-center text-xs font-semibold text-ui-muted", nen(i))>{format!("{icon}{}", c.ten)}</th> }
        })
        .collect_view();
    let hang = v
        .hang
        .iter()
        .map(|h| {
            let o = h
                .so
                .iter()
                .zip(h.o_ket_qua())
                .enumerate()
                .map(|(i, (s, k))| {
                    view! {
                        <td class=format!("{} px-3 py-2 text-right font-semibold", nen(i))>{so_hien(*s)}</td>
                        <td class=format!("{} px-3 py-2 text-left", nen(i))>{o_ket_qua_gon(k)}</td>
                    }
                })
                .collect_view();
            view! {
                <tr class="border-t border-ui-line-soft">
                    <td class="whitespace-nowrap px-3 py-2 text-sm font-semibold">{h.ten.clone()}</td>
                    <td class="px-3 py-2 text-center">{h.kho}</td>
                    {o}
                </tr>
            }
        })
        .collect_view();
    view! {
        <div class=format!("{KHUNG} bang-cuon max-md:hidden")>
            <table class="w-full border-collapse text-sm">
                <thead>
                    <tr>
                        <th class="px-3 py-2 text-left text-xs font-semibold text-ui-muted">"Thiết bị"</th>
                        <th class="px-3 py-2 text-center text-xs font-semibold text-ui-muted">"Số lượng trong kho"</th>
                        {dau}
                    </tr>
                </thead>
                <tbody>{hang}</tbody>
            </table>
        </div>
    }
}
