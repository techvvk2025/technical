//! Ô 12: "Nguồn dữ liệu  Kho CC-DC cho sự kiện  Database riêng" · "Người được sửa" (nhãn) · "+ Chọn người".

use super::super::chung::*;
use super::loi;
use crate::event_visual::api::ccdc::*;
use leptos::prelude::*;

#[component]
pub fn Nguon(s: CcdcSettings, tai_lai: Callback<()>) -> impl IntoView {
    let msg = RwSignal::new(None::<Result<String, String>>);
    let doi = move |bo_phan_id: String, user_id: String, them: bool| {
        leptos::task::spawn_local(async move {
            match ccdc_nguoi_sua(bo_phan_id, user_id, them).await {
                Ok(_) => tai_lai.run(()),
                Err(e) => msg.set(Some(Err(loi(&e)))),
            }
        });
    };
    let chip = s
        .nguoi_sua
        .iter()
        .map(|n| {
            let (b, u) = (n.bo_phan_id.clone(), n.user_id.clone());
            view! {
                <span class="inline-flex h-7 items-center gap-1 rounded-md bg-ui-chip px-2 text-xs font-semibold text-ui-ink-2">
                    {n.nhan.clone()}
                    {n.bo_duoc.then(|| {
                        let (b, u) = (b.clone(), u.clone());
                        view! {
                            <button type="button" class="cursor-pointer text-ui-muted hover:text-ui-danger" aria-label="Bỏ" on:click=move |_| doi(b.clone(), u.clone(), false)>
                                "×"
                            </button>
                        }
                    })}
                </span>
            }
        })
        .collect_view();
    let mo = RwSignal::new(false);
    let ung_vien = s.ung_vien.clone();
    let co_ung_vien = !ung_vien.is_empty();
    let on_chon = move |ev: leptos::ev::Event| {
        let v = event_target_value(&ev);
        if let Some((b, u)) = v.split_once('|') {
            mo.set(false);
            doi(b.to_string(), u.to_string(), true);
        }
    };
    view! {
        <section class=format!("{KHUNG} flex flex-wrap items-center gap-x-6 gap-y-2 px-4 py-3 text-sm")>
            <span class="flex items-center gap-2">
                <span class="text-ui-muted">"Nguồn dữ liệu"</span>
                <b>{s.nguon.clone()}</b>
                <span class="rounded-md bg-ui-beo-bg px-2 py-0.5 text-xs font-semibold text-ui-beo-ink">{s.nguon_noi.clone()}</span>
            </span>
            <span class="flex flex-wrap items-center gap-2">
                <span class="text-ui-muted">"Người được sửa"</span>
                {chip}
                {co_ung_vien.then(|| {
                    view! {
                        <Show
                            when=move || mo.get()
                            fallback=move || view! { <button type="button" class=NUT on:click=move |_| mo.set(true)>"+ Chọn người"</button> }
                        >
                            <select class="h-9 rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-sm" on:change=on_chon>
                                <option value="">"Chọn người…"</option>
                                {ung_vien.iter().map(|u| view! { <option value=format!("{}|{}", u.bo_phan_id, u.user_id)>{u.nhan.clone()}</option> }).collect_view()}
                            </select>
                        </Show>
                    }
                })}
                <LoiNhan msg/>
            </span>
        </section>
    }
}
