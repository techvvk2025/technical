//! Chọn ảnh, dải ảnh và nút thêm ảnh của phiếu sửa chữa.

use leptos::prelude::*;
use leptos::task::spawn_local;
use crate::sua_chua::api::*;
use crate::sua_chua::photo::{self, Picked};
use crate::components::toast::Toasts;
use super::chung::{GHOST_BTN, LABEL};

#[component]
pub(super) fn PhotoPicker(picks: RwSignal<Vec<Picked>, LocalStorage>, max: usize, #[prop(into)] label: String) -> impl IntoView {
    let note = RwSignal::new(String::new());
    view! {
        <div>
            <span class=LABEL>{label}</span>
            <div class="flex flex-wrap items-center gap-2">
                {move || picks.get().into_iter().enumerate().map(|(i, p)| view! {
                    <div class="relative">
                        <img src=p.preview.clone() alt=p.name.clone() class="size-16 rounded-lg border border-white/10 object-cover" />
                        <button type="button" aria-label="Bỏ ảnh" class="absolute -right-1.5 -top-1.5 size-5 rounded-full bg-slate-700 text-xs text-white hover:bg-rose-500" on:click=move |_| picks.update(|v| { if i < v.len() { v.remove(i); } })>"×"</button>
                    </div>
                }).collect_view()}
                {move || (picks.get().len() < max).then(|| view! {
                    <label class="flex size-16 cursor-pointer flex-col items-center justify-center rounded-lg border border-dashed border-white/20 text-xs text-slate-400 transition hover:border-cyan-400 hover:text-cyan-300">
                        <span class="text-lg">"📷"</span>
                        <span>"Thêm"</span>
                        <input
                            type="file"
                            accept="image/*"
                            multiple
                            class="hidden"
                            on:change=move |ev| {
                                let room = max.saturating_sub(picks.get_untracked().len());
                                note.set(String::new());
                                spawn_local(async move {
                                    match photo::pick_from_event(ev, room).await {
                                        Ok(list) => { let _ = picks.try_update(|v| v.extend(list)); }
                                        Err(m) => { let _ = note.try_set(m); }
                                    }
                                });
                            }
                        />
                    </label>
                })}
            </div>
            {move || { let n = note.get(); (!n.is_empty()).then(|| view! { <p class="mt-1 text-xs text-rose-300">{n}</p> }) }}
            <p class="mt-1 text-xs text-slate-500">{format!("Tối đa {max} ảnh. Ảnh được thu nhỏ trước khi gửi.")}</p>
        </div>
    }
}

// ================================================================ Báo sửa

#[component]
pub(super) fn PhotoStrip(photos: Vec<PhotoItem>) -> impl IntoView {
    view! {
        <div class="flex flex-wrap gap-2">
            {photos.into_iter().map(|p| view! {
                <a href=format!("/sua-chua/anh/{}", p.id) target="_blank" rel="noopener" class="relative block" title=p.name.clone()>
                    <img src=format!("/sua-chua/anh/{}", p.id) alt=p.name.clone() loading="lazy" class="size-24 rounded-lg border border-white/10 object-cover" />
                    {p.pending.then(|| view! { <span class="absolute bottom-0 left-0 right-0 rounded-b-lg bg-slate-950/80 px-1 text-center text-[10px] text-amber-300">"chờ tải lên Drive"</span> })}
                </a>
            }).collect_view()}
        </div>
    }
}

/// Thêm ảnh vào yêu cầu có sẵn: chọn là gửi luôn.
#[component]
pub(super) fn PhotoAdd(repair_id: String, stage: &'static str, label: &'static str, room: usize, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let busy = RwSignal::new(false);
    view! {
        <label class=format!("{GHOST_BTN} inline-flex cursor-pointer items-center")>
            {move || if busy.get() { "Đang gửi ảnh…" } else { label }}
            <input
                type="file"
                accept="image/*"
                multiple
                class="hidden"
                disabled=move || busy.get()
                on:change={
                    let repair_id = repair_id.clone();
                    move |ev| {
                        let repair_id = repair_id.clone();
                        busy.set(true);
                        spawn_local(async move {
                            match photo::pick_from_event(ev, room).await {
                                Ok(list) if !list.is_empty() => {
                                    let (failed, first) = photo::upload_all(&repair_id, stage, &list).await;
                                    if failed == 0 {
                                        toasts.push(true, "Đã thêm ảnh");
                                    } else {
                                        toasts.push(false, first.unwrap_or_else(|| "Không gửi được ảnh.".to_string()));
                                    }
                                    on_done.run(());
                                }
                                Ok(_) => {}
                                Err(m) => toasts.push(false, m),
                            }
                            let _ = busy.try_set(false);
                        });
                    }
                }
            />
        </label>
    }
}
