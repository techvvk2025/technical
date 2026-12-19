//! GIAO DIỆN thẻ 1 "Số lượng thiết bị dùng cho tiệc" (bản vẽ `CheckThietBi`):
//! dòng lọc (Tiệc · Buổi · Ngày · Tháng, ‹ ngày ▾ ›, Hôm nay, Bộ phận, Xuất Excel · PDF) → dòng thông báo tiệc chưa có
//! trong tiêu chuẩn (chỉ hiện khi có) → chọn tiệc (phạm vi Tiệc) → bảng.

use super::chung::*;
use super::url_so_luong;
use crate::event_visual::api::ccdc::*;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

const NAV_BTN: &str = "flex size-10 items-center justify-center rounded-lg border border-ui-line-strong bg-ui-surface text-sm text-ui-ink! no-underline hover:bg-ui-chip-soft";
const SANG_BG: &str = "bg-[#fbf7e9]";
const CHIEU_BG: &str = "bg-[#f3f3f8]";

fn hall_class(label: &str) -> &'static str {
    if label.to_uppercase().contains("NORA") {
        "inline-flex h-[20px] items-center rounded-md bg-ui-hall-nora-bg px-1.5 text-[11px] font-bold text-ui-hall-nora-ink"
    } else {
        "inline-flex h-[20px] items-center rounded-md bg-ui-hall-felix-bg px-1.5 text-[11px] font-bold text-ui-hall-felix-ink"
    }
}

#[component]
pub fn TheSoLuong(v: CcdcView) -> impl IntoView {
    let navigate = use_navigate();
    let base = CcdcQuery { pham_vi: v.pham_vi.clone(), ngay: v.ngay.clone(), bo_phan: v.bo_phan.clone(), tiec: None };
    let go = {
        let navigate = navigate.clone();
        move |q: CcdcQuery| navigate(&url_so_luong(&q), Default::default())
    };

    // Phạm vi
    let pham_vi = [("tiec", "Tiệc"), ("buoi", "Buổi"), ("ngay", "Ngày"), ("thang", "Tháng")]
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

    // Xuất
    let dang_xuat = RwSignal::new(false);
    let loi_xuat = RwSignal::new(None::<String>);
    let q_xuat = CcdcQuery { tiec: (v.pham_vi == "tiec").then(|| v.tiec.iter().filter(|t| t.chon).map(|t| t.id).collect()), ..base.clone() };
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

    // Chọn tiệc
    let chips = (v.pham_vi == "tiec" && !v.tiec.is_empty()).then(|| {
        let all = v.tiec.clone();
        all.iter()
            .map(|t| {
                let id = t.id;
                let chon_moi: Vec<i64> = all.iter().filter(|x| if x.id == id { !x.chon } else { x.chon }).map(|x| x.id).collect();
                let q = CcdcQuery { tiec: Some(chon_moi), ..base.clone() };
                let go = go.clone();
                let lop = if t.chon {
                    "flex min-h-10 cursor-pointer items-center gap-2 rounded-lg border border-ui-accent bg-ui-surface px-3 text-sm"
                } else {
                    "flex min-h-10 cursor-pointer items-center gap-2 rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm"
                };
                view! {
                    <label class=lop>
                        <input type="checkbox" class="size-4 accent-ui-accent" prop:checked=t.chon on:change=move |_| go(q.clone())/>
                        <span class=if t.sang { "text-ui-am" } else { "text-ui-pm" }>{if t.sang { "☀" } else { "☾" }}</span>
                        <span class=hall_class(&t.sanh)>{t.sanh.clone()}</span>
                        <span>{t.ten.clone()}</span>
                    </label>
                }
            })
            .collect_view()
    });

    let thong_bao = (!v.thieu.is_empty()).then(|| {
        let ds = v.thieu.clone();
        view! {
            <div role="status" class="rounded-xl border border-[#f2d3a6] bg-ui-warn-bg px-4 py-3 text-sm text-ui-warn-ink">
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
        <div class="flex flex-wrap items-center gap-2">
            <div class="flex rounded-[10px] border border-ui-line-strong bg-ui-surface p-1" role="group" aria-label="Phạm vi">{pham_vi}</div>
            <a href=link(&v.truoc) class=NAV_BTN aria-label="Trước">"‹"</a>
            <span class="relative flex min-h-10 items-center rounded-lg border border-ui-line-strong bg-ui-surface px-3.5 text-sm font-semibold">
                {format!("{} ▾", v.nhan_ngay)}
                <input
                    type=if la_thang { "month" } else { "date" }
                    aria-label="Chọn ngày"
                    class="absolute inset-0 size-full min-w-0! cursor-pointer border-0! p-0! opacity-0"
                    prop:value=if la_thang { v.ngay.chars().take(7).collect::<String>() } else { v.ngay.clone() }
                    on:change=on_pick
                />
            </span>
            <a href=link(&v.sau) class=NAV_BTN aria-label="Sau">"›"</a>
            <a href=link(&v.hom_nay) class="flex min-h-10 items-center rounded-[10px] border border-ui-line-strong bg-ui-surface px-3.5 text-sm text-ui-ink! no-underline hover:bg-ui-chip-soft">
                "Hôm nay"
            </a>
            <label class="flex min-h-10 items-center gap-2 rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm">
                <span class="text-ui-muted">"Bộ phận"</span>
                <select class="cursor-pointer border-0 bg-transparent font-semibold" on:change=on_bo_phan disabled=!v.tat_ca && v.bo_phan_chon.len() < 2>
                    {bo_phan_opts}
                </select>
            </label>
            <div class="ml-auto flex items-center gap-1 rounded-[10px] border border-ui-line-strong bg-ui-surface p-1 text-sm">
                <span class="px-2 text-ui-muted">"Xuất"</span>
                <button type="button" class="min-h-8 cursor-pointer rounded-md bg-ui-chip px-3 font-semibold text-ui-accent disabled:opacity-50" on:click=xuat_excel disabled=move || dang_xuat.get()>
                    "Excel"
                </button>
                <button type="button" class="min-h-8 cursor-pointer rounded-md bg-ui-chip px-3 font-semibold text-ui-accent" on:click=xuat_pdf>
                    "PDF"
                </button>
            </div>
        </div>
        {move || loi_xuat.get().map(|e| view! { <p class="m-0 text-sm text-ui-danger">{e}</p> })}
        {thong_bao}
        {chips.map(|c| view! { <div class="flex flex-wrap gap-2">{c}</div> })}
        <Bang v/>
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
                        <span class="text-[11px] text-ui-muted">{c.phu.clone()}</span>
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
                .ket_qua
                .iter()
                .map(|k| {
                    let (lop, chu) = if *k > 0 {
                        ("whitespace-nowrap rounded-md bg-ui-late-bg px-2 py-0.5 text-xs font-semibold text-ui-late-ink", format!("Thiếu {k}"))
                    } else {
                        ("rounded-md bg-ui-beo-bg px-2 py-0.5 text-xs font-semibold text-ui-beo-ink", "Đủ".to_string())
                    };
                    view! { <td class="px-3 py-2 text-center"><span class=lop>{chu}</span></td> }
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
        <div class=format!("{KHUNG} overflow-x-auto")>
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
