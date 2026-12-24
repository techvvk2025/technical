//! Cửa sổ Thêm ngày / Sửa số liệu và dải "Chưa lên Google Sheet".

use std::collections::BTreeMap;
use std::time::Duration;

use leptos::prelude::*;

use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, DateInput};
use crate::nang_luong::api::{nangluong_bo, nangluong_luu, nangluong_truoc, DongCho, Ngay, NgayTruoc, NhapNgay};
use crate::nang_luong::cot::{FileNangLuong, So};
use crate::nang_luong::logic::viet_so;

const O: &str = "h-11 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink focus:outline-none focus:ring-2 focus:ring-ui-accent/30";
const NHAN: &str = "mb-1 block text-xs font-medium text-ui-ink-3";
const NUT_PHU: &str = "h-10 rounded-lg border border-ui-line-strong bg-ui-surface px-4 text-sm text-ui-ink hover:bg-ui-chip-soft";
const NUT_CHINH: &str = "h-10 rounded-lg bg-ui-accent-2 px-5 text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60";

/// Cửa sổ đang mở: `sua` = `None` là thêm ngày mới.
#[derive(Clone)]
pub struct Mo {
    pub sua: Option<Ngay>,
    /// yyyy-mm-dd, chỉ dùng khi thêm
    pub hom_nay: String,
}

/// "24/12/2026" → "2026-12-24"
fn iso(ngay: &str) -> String {
    ngay.split('/').rev().collect::<Vec<_>>().join("-")
}

/// Số gõ kiểu Việt Nam, chỉ để so với hôm trước; máy chủ mới là nơi đọc thật.
fn so_tam(v: &str) -> Option<f64> {
    v.trim().replace('.', "").replace(',', ".").parse().ok()
}

#[component]
pub fn FormNgay(f: &'static FileNangLuong, sua: Option<Ngay>, hom_nay: String, on_close: Callback<()>, on_saved: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let la_sua = sua.is_some();
    let ngay = RwSignal::new(sua.as_ref().map_or_else(|| hom_nay.clone(), |n| iso(&n.ngay)));
    let cac_o: Vec<_> = f
        .o_nhap()
        .into_iter()
        .map(|o| {
            let v = sua.as_ref().map_or(String::new(), |n| match o.so {
                Some(k) => n.so.get(k).copied().flatten().map(|x| viet_so(x, So::Luong)).unwrap_or_default(),
                None => n.su_kien.clone(),
            });
            (o, RwSignal::new(v))
        })
        .collect();
    let gia_tri = StoredValue::new(cac_o.iter().map(|(o, v)| (o.khoa.clone(), *v)).collect::<Vec<_>>());
    let truoc = LocalResource::new(move || {
        let n = ngay.get();
        async move { if n.is_empty() { None } else { nangluong_truoc(f.slug.into(), n).await.ok().flatten() } }
    });
    let truoc = move || truoc.get().flatten();
    let loi = RwSignal::new(None::<String>);
    let luu = Action::new(move |_: &()| {
        let o: BTreeMap<String, String> = gia_tri.with_value(|g| g.iter().map(|(k, v)| (k.clone(), v.get_untracked())).collect());
        nangluong_luu(NhapNgay { loai: f.slug.into(), ngay: ngay.get_untracked(), sua: la_sua, o })
    });
    let ban = luu.pending();
    Effect::new(move |_| match luu.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message);
            on_saved.run(());
        }
        Some(Ok(r)) => loi.set(Some(r.message)),
        Some(Err(e)) => loi.set(Some(err_text(&e))),
        None => {}
    });
    let o_nhap = cac_o
        .into_iter()
        .map(|(o, v)| {
            let id = format!("nl-{}", o.khoa);
            let (chi_so, k) = (o.bat_buoc, o.so);
            let nhac = move || {
                let NgayTruoc { ngay, so } = truoc()?;
                let cu = so.get(k?).copied().flatten()?;
                let nho = v.with(|v| so_tam(v)).is_some_and(|x| x < cu);
                let chu = format!("{}{ngay}: {}", if nho { "Nhỏ hơn ngày " } else { "Ngày " }, viet_so(cu, So::Luong));
                Some(view! { <p class=if nho { "m-0 mt-1 text-xs font-semibold text-ui-count-3-ink" } else { "m-0 mt-1 text-xs text-ui-muted" }>{chu}</p> })
            };
            view! {
                <div>
                    <label for=id.clone() class=NHAN>{o.ten}{chi_so.then_some(" *")}</label>
                    <input id=id type="text" class=O autocomplete="off" inputmode=if k.is_some() { "decimal" } else { "text" } prop:value=move || v.get() on:input=move |ev| v.set(event_target_value(&ev)) />
                    {chi_so.then_some(nhac)}
                </div>
            }
        })
        .collect_view();
    let ten = if la_sua { format!("Sửa {} · {}", f.ten, sua.as_ref().map(|n| n.ngay.clone()).unwrap_or_default()) } else { format!("Thêm ngày · {}", f.ten) };
    view! {
        <Modal title=ten on_close=on_close>
            <form class="flex flex-col gap-3" data-testid="form-ngay" on:submit=move |ev| { ev.prevent_default(); if !ban.get_untracked() { loi.set(None); luu.dispatch(()); } }>
                {(!la_sua).then(|| view! { <div><label for="nl-ngay" class=NHAN>"Ngày *"</label><DateInput value=ngay id="nl-ngay" max=hom_nay /></div> })}
                {o_nhap}
                {move || loi.get().map(|l| view! { <p role="alert" class="m-0 rounded-lg bg-ui-count-3-bg px-3 py-2 text-sm text-ui-count-3-ink">{l}</p> })}
                <div class="mt-1 flex justify-end gap-2">
                    <button type="button" class=NUT_PHU on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" class=NUT_CHINH disabled=move || ban.get() data-testid="luu-ngay">{move || if ban.get() { "Đang lưu…" } else { "Lưu" }}</button>
                </div>
            </form>
        </Modal>
    }
}

/// Số đã nhập, sửa mà chưa lên Sheet. Còn dòng đang ghi thì tự tải lại vài giây một lần.
#[component]
pub fn DangCho(cho: Vec<DongCho>, nhap: bool, tai_lai: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let dang_ghi = cho.iter().any(|c| c.moi && !c.xung_dot && c.loi.is_empty());
    Effect::new(move |_| {
        if dang_ghi {
            if let Ok(h) = set_timeout_with_handle(move || tai_lai.run(()), Duration::from_secs(4)) {
                on_cleanup(move || h.clear());
            }
        }
    });
    let bo = Action::new(move |id: &String| {
        let id = id.clone();
        async move {
            match nangluong_bo(id).await {
                Ok(r) => toasts.push(r.ok, r.message),
                Err(e) => toasts.push(false, err_text(&e)),
            }
            tai_lai.run(());
        }
    });
    let dong = cho
        .into_iter()
        .map(|c| {
            let (chu, mau) = match (c.xung_dot, c.moi, c.loi.is_empty()) {
                (true, _, _) => ("Xung đột", "bg-ui-count-3-bg text-ui-count-3-ink"),
                (_, _, false) => ("Chưa ghi được", "bg-ui-count-3-bg text-ui-count-3-ink"),
                (_, true, _) => ("Đang ghi", "bg-ui-count-1-bg text-ui-count-1-ink"),
                _ => ("Chờ duyệt", "bg-ui-count-2-bg text-ui-count-2-ink"),
            };
            let id = c.id.clone();
            view! {
                <li class="flex flex-wrap items-center gap-x-3 gap-y-1 border-t border-ui-line-soft py-2 text-sm first:border-t-0">
                    <span class=format!("rounded-md px-2 py-0.5 text-xs font-semibold {mau}")>{chu}</span>
                    <b>{c.ngay}</b>
                    <span class="min-w-0 [overflow-wrap:anywhere]">{c.noi_dung}</span>
                    {(nhap && c.moi && !c.xung_dot && !c.loi.is_empty()).then(|| view! { <button type="button" class="ml-auto h-7 rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink hover:bg-ui-chip-soft" on:click=move |_| { bo.dispatch(id.clone()); }>"Bỏ"</button> })}
                    {(!c.loi.is_empty()).then(|| view! { <span class="basis-full text-xs text-ui-count-3-ink">{c.loi}</span> })}
                </li>
            }
        })
        .collect_view();
    view! {
        <section class="mb-3 rounded-xl border border-ui-line bg-ui-surface px-4 py-2" data-testid="dang-cho">
            <h2 class="m-0 py-1 text-sm font-semibold">"Chưa lên Google Sheet"</h2>
            <ul class="m-0 list-none p-0">{dong}</ul>
        </section>
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn doi_ngay_va_so() {
        assert_eq!(super::iso("24/12/2026"), "2026-12-24");
        assert_eq!((super::so_tam("3.379,5"), super::so_tam("")), (Some(3379.5), None));
    }
}
