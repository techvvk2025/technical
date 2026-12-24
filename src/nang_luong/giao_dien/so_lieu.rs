//! Bốn trang số liệu (Điện, Nước thủy cục, Điện W Cafe, Nước thải): cùng một khung, khác cột (`cot.rs`).
//! Máy tính: bảng, mỗi ngày một dòng, mới nhất trên cùng. Điện thoại: mỗi ngày một thẻ (bản vẽ `NangLuong_*`, `MNangLuong_Dien`).

use leptos::prelude::*;

use super::nhap::{DangCho, FormNgay, Mo};
use crate::components::ui::{errors_visible, use_period_query, ExportButtons, LoadError, NutAnHien, PeriodSelect};
use crate::nang_luong::api::{nangluong_dien, nangluong_nuoc_cap, nangluong_nuoc_thai, nangluong_w_cafe, Ngay, SoLieu};
use crate::nang_luong::cot::{Cot, FileNangLuong, So, DIEN, FILES, NUOC_CAP, NUOC_THAI, W_CAFE};
use crate::nang_luong::logic::viet_so;
use crate::state::{FeaturesContext, UserContext};

type DuLieu = Resource<Result<Option<SoLieu>, ServerFnError>>;

#[component]
pub fn DienPage() -> impl IntoView {
    let q = use_period_query();
    khung(DIEN, Resource::new(move || q.get(), |q| nangluong_dien(q.ky.map(|k| k.param()), q.nam)))
}

#[component]
pub fn NuocThuyCucPage() -> impl IntoView {
    let q = use_period_query();
    khung(NUOC_CAP, Resource::new(move || q.get(), |q| nangluong_nuoc_cap(q.ky.map(|k| k.param()), q.nam)))
}

#[component]
pub fn DienWCafePage() -> impl IntoView {
    let q = use_period_query();
    khung(W_CAFE, Resource::new(move || q.get(), |q| nangluong_w_cafe(q.ky.map(|k| k.param()), q.nam)))
}

#[component]
pub fn NuocThaiPage() -> impl IntoView {
    let q = use_period_query();
    khung(NUOC_THAI, Resource::new(move || q.get(), |q| nangluong_nuoc_thai(q.ky.map(|k| k.param()), q.nam)))
}

/// `data` tạo ở thân trang (quy tắc hydrate, TASK-157).
fn khung(file: usize, data: DuLieu) -> impl IntoView {
    let f = &FILES[file];
    let user = expect_context::<UserContext>();
    let query = use_period_query();
    // Ở thân trang: đổi kỳ không làm bảng đang mở bị thu lại; mở trang thì thu gọn
    let mo = RwSignal::new(false);
    let features = expect_context::<FeaturesContext>();
    let cua_so = RwSignal::new(None::<Mo>);
    let tai_lai = Callback::new(move |_: ()| data.refetch());
    let on_sua = Callback::new(move |n: Ngay| cua_so.set(Some(Mo { sua: Some(n), hom_nay: String::new() })));
    let xuat = Signal::derive(move || {
        let q = query.get();
        let mut s = format!("loai={}", f.slug);
        if let Some(k) = q.ky {
            s.push_str(&format!("&ky={}", k.param()));
        }
        if let Some(n) = q.nam {
            s.push_str(&format!("&nam={n}"));
        }
        s
    });
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:gap-4 md:px-0 md:pt-3.5">
            <header class="flex flex-col gap-2.5 md:flex-row md:flex-wrap md:items-center md:gap-3">
                <h1 class="m-0 text-2xl font-bold md:mr-auto md:text-[1.75rem]">{f.ten}</h1>
                // Điện thoại: Xuất ở bên phải, trên hai ô chọn kỳ
                <div class="flex items-center justify-end gap-2 md:order-last">
                    <ExportButtons query=xuat feature="nangluong.export" path="/nang-luong/xuat" />
                    <Transition fallback=|| ()>
                        {move || Suspend::new(async move {
                            let hom_nay = data.await.ok().flatten().filter(|d| d.nhap).map(|d| d.hom_nay);
                            let duoc = matches!(features.0.await, Ok(k) if k.iter().any(|k| k == "nangluong.nhap"));
                            hom_nay.filter(|_| duoc).map(|hom_nay| view! {
                                <button type="button" data-testid="them-ngay" class="h-9 whitespace-nowrap rounded-lg bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface" on:click=move |_| cua_so.set(Some(Mo { sua: None, hom_nay: hom_nay.clone() }))>"+ Thêm ngày"</button>
                            })
                        })}
                    </Transition>
                </div>
                <PeriodSelect app="nangluong" />
            </header>
            <Transition fallback=|| view! { <div class="h-[20rem] rounded-xl border border-ui-line bg-ui-surface" aria-busy="true"></div> }>
                {move || Suspend::new(async move {
                    let d = data.await;
                    let nhap = matches!(&d, Ok(Some(d)) if d.nhap) && matches!(features.0.await, Ok(k) if k.iter().any(|k| k == "nangluong.nhap"));
                    let cho = d.as_ref().ok().and_then(|d| d.as_ref()).map(|d| d.cho.clone()).unwrap_or_default();
                    let dau_trang = view! {
                        {(!cho.is_empty()).then(|| view! { <DangCho cho nhap tai_lai /> })}
                    };
                    let than = match d {
                        Ok(Some(d)) if d.ngay.is_empty() => {
                            let chu = if d.co_nguon { format!("{} chưa có số liệu", d.ky) } else { "Chưa có số liệu".to_string() };
                            view! { <p class="m-0 rounded-xl border border-ui-line bg-ui-surface p-8 text-center text-sm text-ui-muted">{chu}</p> }.into_any()
                        }
                        Ok(Some(d)) => {
                            let dau = format!("{} · {} ngày có số liệu", d.ky, d.ngay.len());
                            view! {
                                <div class="flex items-center justify-between gap-2 rounded-xl border border-ui-line bg-ui-surface px-4 py-2 text-sm">
                                    <span class="font-semibold">{dau}</span>
                                    <NutAnHien mo/>
                                </div>
                                {move || mo.get().then(|| view! {
                                    {bang(f, &d.ngay, nhap.then_some(on_sua))}
                                    <div class="flex flex-col gap-2.5 md:hidden">{d.ngay.iter().map(|n| the_ngay(f, n, nhap.then_some(on_sua))).collect_view()}</div>
                                })}
                            }
                            .into_any()
                        }
                        Ok(None) => view! { <p class="text-sm text-ui-muted">"Bạn không có quyền xem trang này."</p> }.into_any(),
                        Err(e) => {
                            let show = errors_visible(user).await;
                            view! { <LoadError show=show title="Không tải được số liệu." message=crate::components::ui::err_text(&e) /> }.into_any()
                        }
                    };
                    view! { {dau_trang} <div class="flex flex-col gap-3">{than}</div> }
                })}
            </Transition>
            {move || cua_so.get().map(|m| view! { <FormNgay f sua=m.sua hom_nay=m.hom_nay on_close=Callback::new(move |_| cua_so.set(None)) on_saved=Callback::new(move |_| { cua_so.set(None); tai_lai.run(()); }) /> })}
        </div>
    }
}

fn gia_tri(n: &Ngay, k: usize, c: &Cot) -> String {
    n.so.get(k).copied().flatten().map(|v| viet_so(v, c.so)).unwrap_or_default()
}

fn nut_sua(n: &Ngay, on_sua: Callback<Ngay>) -> impl IntoView {
    let n = StoredValue::new(n.clone());
    view! {
        <button type="button" class="h-7 rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink hover:bg-ui-chip-soft" aria-label=n.with_value(|n| format!("Sửa ngày {}", n.ngay)) on:click=move |_| on_sua.run(n.get_value())>"Sửa"</button>
    }
}

fn bang(f: &'static FileNangLuong, ngay: &[Ngay], on_sua: Option<Callback<Ngay>>) -> impl IntoView {
    // Điện 15 cột: rộng 1640px, cuộn ngang trong khung
    let rong = if f.co_su_kien { "min-w-[102.5rem]" } else { "min-w-[40rem]" };
    const DAU: &str = "border-b border-ui-line px-2.5 py-2.5 align-bottom font-semibold";
    let dau = |ten: &'static str, phai: bool| view! { <th scope="col" class=format!("{DAU} {}", if phai { "text-right" } else { "text-left" })>{ten}</th> };
    let hang = ngay
        .iter()
        .map(|n| {
            let so = f
                .so
                .iter()
                .enumerate()
                .map(|(k, c)| {
                    let dam = if k == f.tong || Some(k) == f.tien { "font-semibold" } else { "" };
                    view! { <td class=format!("whitespace-nowrap px-2.5 py-2.5 text-right tabular-nums {dam}")>{gia_tri(n, k, c)}</td> }
                })
                .collect_view();
            view! {
                <tr class="border-t border-ui-line-soft">
                    <td class="whitespace-nowrap px-2.5 py-2.5">{n.ngay.clone()}</td>
                    {f.co_su_kien.then(|| view! { <td class="px-2.5 py-2.5 [overflow-wrap:anywhere]">{n.su_kien.clone()}</td> })}
                    {so}
                    <td class="px-2.5 py-2.5 [overflow-wrap:anywhere]">{n.nguoi_nhap.clone()}</td>
                    {on_sua.map(|s| view! { <td class="sticky right-0 bg-ui-surface px-2 py-1.5 text-right">{nut_sua(n, s)}</td> })}
                </tr>
            }
        })
        .collect_view();
    view! {
        <div class="hidden overflow-x-auto rounded-xl border border-ui-line bg-ui-surface px-1.5 pb-1.5 md:block" tabindex="0" role="region" aria-label=format!("Bảng {}", f.ten)>
            <table class=format!("w-full {rong} border-collapse text-[0.8125rem]")>
                <thead class="text-xs text-ui-muted">
                    <tr>
                        {dau("Ngày", false)}
                        {f.co_su_kien.then(|| dau("Sự kiện", false))}
                        {f.so.iter().map(|c| dau(c.ten, true)).collect_view()}
                        {dau("User nhập", false)}
                        {on_sua.map(|_| view! { <th class="sticky right-0 border-b border-ui-line bg-ui-surface"></th> })}
                    </tr>
                </thead>
                <tbody>{hang}</tbody>
            </table>
        </div>
    }
}

/// Bảng nhỏ trong thẻ Điện: 3 khung giờ, vị trí cột trong `FILES[DIEN].so`.
const KHUNG_GIO: [(&str, [usize; 3]); 3] = [("Chỉ số", [0, 1, 2]), ("Tiêu thụ (Kw)", [3, 4, 5]), ("Tiền (đ)", [7, 8, 9])];
const SO_LINE: usize = 11;

fn the_ngay(f: &'static FileNangLuong, n: &Ngay, on_sua: Option<Callback<Ngay>>) -> impl IntoView {
    let la_dien = f.co_su_kien;
    let to = |k: usize| {
        let c = &f.so[k];
        let v = gia_tri(n, k, c);
        let don_vi = if c.so == So::Tien { "đ" } else { f.don_vi };
        let so = if v.is_empty() {
            view! { <div class="text-sm text-ui-muted">"Chưa có số liệu"</div> }.into_any()
        } else {
            view! { <div class="text-xl font-bold">{v}" "<span class="text-xs font-medium text-ui-ink-3">{don_vi}</span></div> }.into_any()
        };
        view! { <div class="min-w-0"><div class="text-xs text-ui-muted">{c.ten}</div>{so}</div> }
    };
    let phan_con_lai = if la_dien {
        let hang = KHUNG_GIO
            .iter()
            .map(|(ten, cot)| {
                view! {
                    <tr class="border-t border-ui-line-soft">
                        <td class="py-1 pr-1.5 text-ui-muted">{*ten}</td>
                        {cot.iter().map(|k| view! { <td class="px-1.5 py-1 text-right tabular-nums">{gia_tri(n, *k, &f.so[*k])}</td> }).collect_view()}
                    </tr>
                }
            })
            .collect_view();
        view! {
            <table class="w-full border-collapse text-xs text-ui-ink-2">
                <thead class="text-ui-muted">
                    <tr><th></th>{["Thấp điểm", "Bình thường", "Cao điểm"].map(|t| view! { <th scope="col" class="px-1.5 py-1 text-right font-semibold">{t}</th> }).collect_view()}</tr>
                </thead>
                <tbody>{hang}</tbody>
            </table>
        }
        .into_any()
    } else {
        let dong = f
            .so
            .iter()
            .enumerate()
            .filter(|(k, _)| *k != f.tong && Some(*k) != f.tien)
            .map(|(k, c)| {
                view! { <div class="flex justify-between gap-3 border-t border-ui-line-soft py-1"><dt class="text-ui-muted">{c.ten}</dt><dd class="m-0 tabular-nums">{gia_tri(n, k, c)}</dd></div> }
            })
            .collect_view();
        view! { <dl class="m-0 text-xs text-ui-ink-2">{dong}</dl> }.into_any()
    };
    let so_line = la_dien.then(|| gia_tri(n, SO_LINE, &f.so[SO_LINE])).filter(|v| !v.is_empty());
    view! {
        <article class="the-noi flex flex-col gap-2 rounded-xl border border-ui-line bg-ui-surface px-3.5 py-3">
            <div class="flex flex-wrap items-center gap-2">
                <b class="text-[0.9375rem]">{n.ngay.clone()}</b>
                {(!n.su_kien.is_empty()).then(|| view! { <span class="rounded-md bg-ui-accent-bg px-2 py-0.5 text-xs font-bold text-ui-accent">{n.su_kien.clone()}</span> })}
                {so_line.map(|v| view! { <span class="ml-auto text-xs text-ui-ink-3">{format!("{v} line sảnh")}</span> })}
            </div>
            <div class="grid grid-cols-2 gap-2">{to(f.tong)}{f.tien.map(to)}</div>
            {phan_con_lai}
            <div class="flex items-center justify-between gap-2 empty:hidden">
                {(!n.nguoi_nhap.is_empty()).then(|| view! { <span class="text-xs text-ui-muted">{format!("User nhập: {}", n.nguoi_nhap)}</span> })}
                {on_sua.map(|s| view! { <span class="ml-auto">{nut_sua(n, s)}</span> })}
            </div>
        </article>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khung_gio_dung_cot() {
        let ten = |k: usize| FILES[DIEN].so[k].ten;
        assert_eq!(KHUNG_GIO[0].1.map(ten), ["Chỉ số thấp điểm", "Chỉ số bình thường", "Chỉ số cao điểm"]);
        assert_eq!(KHUNG_GIO[1].1.map(ten), ["Chỉ số tiêu thụ thấp điểm", "Chỉ số tiêu thụ bình thường", "Chỉ số tiêu thụ cao điểm"]);
        assert_eq!(KHUNG_GIO[2].1.map(ten), ["Tổng tiền thấp điểm", "Tổng tiền bình thường", "Tổng tiền cao điểm"]);
        assert_eq!(ten(SO_LINE), "Số line sảnh");
    }
}
