//! Cửa sổ Thêm mục / Sửa mục và Xóa mục của nguồn Hai chiều. Bản vẽ: NguonDuLieu_DLC_ThemMuc.
//! Dùng ở Xem mục (Cài đặt, Admin) và Mã trùng (Tool hỗ trợ, quyền `tool.dlc_sua`: `tool` = true).
//! Chỉ hiện các cột có ghép với Sheet: cột không ghép thì không có chỗ ghi.

use std::collections::BTreeMap;

use leptos::prelude::*;

use super::super::api::{tool_dlc_sua_muc, tool_dlc_xoa_muc};
use crate::api::du_lieu_chung::{dlc_luu_muc, dlc_xoa_muc, Cot, DanhSach, Kieu, Muc, MucInput};
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, DateInput};

const INPUT_CLASS: &str = "h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30 disabled:opacity-60";
const LABEL_CLASS: &str = "mb-1.5 block text-xs font-medium text-slate-300";
const ERROR_CLASS: &str = "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200";
const CANCEL_CLASS: &str = "h-10 rounded-xl border border-white/10 px-4 text-sm text-slate-300 transition hover:bg-white/5 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";
const SUBMIT_CLASS: &str = "h-10 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";
const DANGER_CLASS: &str = "h-10 rounded-xl bg-rose-300 px-5 text-sm font-semibold text-slate-950 transition hover:bg-rose-400 disabled:cursor-not-allowed disabled:opacity-60";

/// "05/01/2026" → "2026-01-05" (ô ngày dùng dạng này); chữ khác thì để trống.
fn ngay_iso(s: &str) -> String {
    match s.split('/').collect::<Vec<_>>()[..] {
        [d, m, y] => format!("{y}-{m}-{d}"),
        _ => String::new(),
    }
}

fn gia_tri_dau(cot: &[Cot], m: Option<&Muc>) -> Vec<(String, RwSignal<String>)> {
    cot.iter()
        .enumerate()
        .map(|(i, c)| {
            let v = m.and_then(|m| m.o.get(i)).cloned().unwrap_or_default();
            (c.key.clone(), RwSignal::new(if c.kieu == Kieu::Ngay { ngay_iso(&v) } else { v }))
        })
        .collect()
}

/// `muc` = `None`: thêm mục mới. `goi_y` = (khóa cột, các giá trị đang có) cho ô Loại, Dự án.
#[component]
pub fn FormMuc(ds: DanhSach, muc: Option<Muc>, #[prop(optional)] goi_y: Vec<(String, Vec<String>)>, #[prop(optional)] tool: bool, on_close: Callback<()>, on_saved: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let sua = muc.is_some();
    let nguon: Vec<_> = ds.nguon.iter().filter(|n| n.hai_chieu).cloned().collect();
    let chon = RwSignal::new(muc.as_ref().map(|m| m.nguon_id.clone()).or_else(|| nguon.first().map(|n| n.id.clone())).unwrap_or_default());
    let (nguon, cot) = (StoredValue::new(nguon), StoredValue::new(ds.cot.clone()));
    let o = StoredValue::new(gia_tri_dau(&ds.cot, muc.as_ref()));
    let goi_y = StoredValue::new(goi_y);
    let error = RwSignal::new(None::<String>);
    let co_ghep = move |k: &str| nguon.with_value(|n| chon.with(|c| n.iter().find(|n| n.id == *c).is_some_and(|n| n.cot.iter().any(|x| x == k))));
    let id = muc.as_ref().map(|m| m.id.clone()).unwrap_or_default();
    let luu = Action::new(move |_: &()| {
        let gui: BTreeMap<String, String> = o.with_value(|o| o.iter().filter(|(k, _)| untrack(|| co_ghep(k))).map(|(k, v)| (k.clone(), v.get_untracked())).collect());
        let muc = MucInput { id: id.clone(), nguon: chon.get_untracked(), o: gui };
        async move { if tool { tool_dlc_sua_muc(muc).await } else { dlc_luu_muc(muc).await } }
    });
    let ban = luu.pending();
    Effect::new(move |_| match luu.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message);
            on_saved.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(e)) => error.set(Some(err_text(&e))),
        None => {}
    });
    let o_nhap = move || {
        cot.get_value()
            .into_iter()
            .filter(|c| co_ghep(&c.key))
            .map(|c| {
                let v = o.with_value(|o| o.iter().find(|x| x.0 == c.key).expect("đủ mọi cột").1);
                let id = format!("muc-{}", c.key);
                let nhan = if c.bat_buoc { format!("{} *", c.ten) } else { c.ten.clone() };
                let lua = goi_y.with_value(|g| g.iter().find(|g| g.0 == c.key).map(|g| g.1.clone())).unwrap_or_default();
                let rong = if c.key == "ten" { "sm:col-span-2" } else { "" };
                let nhap = if c.kieu == Kieu::Ngay {
                    view! { <DateInput value=v id=id.clone() /> }.into_any()
                } else {
                    let ds_id = format!("{id}-goi-y");
                    view! {
                        <input
                            id=id.clone() type="text" class=INPUT_CLASS list=(!lua.is_empty()).then(|| ds_id.clone()) autocomplete="off"
                            inputmode=if c.kieu == Kieu::So { "decimal" } else { "text" }
                            prop:value=move || v.get() on:input=move |ev| v.set(event_target_value(&ev))
                        />
                        {(!lua.is_empty()).then(|| view! { <datalist id=ds_id>{lua.into_iter().map(|x| view! { <option value=x></option> }).collect_view()}</datalist> })}
                    }
                    .into_any()
                };
                view! { <div class=rong><label for=id class=LABEL_CLASS>{nhan}</label>{nhap}</div> }
            })
            .collect_view()
    };
    let ten_nguon = muc.as_ref().map(|m| m.nguon.clone());
    view! {
        <Modal title=if sua { "Sửa mục" } else { "Thêm mục" } on_close=on_close wide=true>
            <form on:submit=move |ev| { ev.prevent_default(); if !ban.get_untracked() { error.set(None); luu.dispatch(()); } } data-testid="form-muc">
                <div class="mb-3">
                    {match ten_nguon {
                        Some(t) => view! { <p class="m-0 text-[0.8125rem] text-ui-muted">{format!("{} · {t}", ds.ten)}</p> }.into_any(),
                        None => view! {
                            <label class="block">
                                <span class=LABEL_CLASS>"Ghi vào nguồn *"</span>
                                <select class=INPUT_CLASS on:change=move |ev| chon.set(event_target_value(&ev))>
                                    {nguon.get_value().into_iter().map(|n| view! { <option value=n.id.clone() selected=chon.with_untracked(|c| *c == n.id)>{n.ten}</option> }).collect_view()}
                                </select>
                            </label>
                        }.into_any(),
                    }}
                </div>
                <div class="grid gap-3 sm:grid-cols-2">{o_nhap}</div>
                <p class=format!("mt-4 {ERROR_CLASS}") class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <div class="mt-5 flex justify-end gap-2">
                    <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" class=SUBMIT_CLASS disabled=move || ban.get() data-testid="nut-luu-muc">
                        {move || if ban.get() { "Đang lưu…" } else if sua { "Lưu" } else { "Thêm mục" }}
                    </button>
                </div>
            </form>
        </Modal>
    }
}

#[component]
pub fn XoaMuc(ten: String, muc: Muc, #[prop(optional)] tool: bool, on_close: Callback<()>, on_saved: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let id = muc.id.clone();
    let xoa = Action::new(move |_: &()| {
        let id = id.clone();
        async move { if tool { tool_dlc_xoa_muc(id).await } else { dlc_xoa_muc(id).await } }
    });
    let ban = xoa.pending();
    Effect::new(move |_| match xoa.value().get() {
        Some(Ok(r)) => {
            toasts.push(r.ok, r.message);
            on_saved.run(());
        }
        Some(Err(e)) => toasts.push(false, err_text(&e)),
        None => {}
    });
    view! {
        <Modal title="Xóa mục?" on_close=on_close>
            <p class="m-0 text-sm text-ui-ink">{format!("{ten} · {}", muc.nguon)}</p>
            <p class="mb-0 mt-2 text-sm text-ui-muted">"Xóa cả dòng trên Google Sheet sau khi duyệt ở Chờ duyệt ghi Sheet."</p>
            <div class="mt-5 flex justify-end gap-2">
                <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                <button type="button" class=DANGER_CLASS disabled=move || ban.get() on:click=move |_| { xoa.dispatch(()); } data-testid="nut-xoa-muc">"Xóa mục"</button>
            </div>
        </Modal>
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn doi_ngay_cho_o_nhap() {
        assert_eq!((super::ngay_iso("05/01/2026"), super::ngay_iso("")), ("2026-01-05".into(), String::new()));
    }
}
