//! Ô chọn ảnh: xem trước, bỏ ảnh, giới hạn số ảnh. Ảnh được nén ngay khi chọn; thẻ tự gửi bằng `nen::gui_het`.

use leptos::prelude::*;
use leptos::task::spawn_local;
use super::{nen, AnhMuc, AnhNho, AnhPhongTo, Picked, PhongTo};

/// `lop_nhan`: lớp chữ của nhãn (để khớp form của thẻ).
#[component]
pub fn AnhChon(
    picks: RwSignal<Vec<Picked>, LocalStorage>,
    max: usize,
    #[prop(into)] label: String,
    #[prop(default = "mb-1 block text-xs font-medium text-slate-400")] lop_nhan: &'static str,
) -> impl IntoView {
    let note = RwSignal::new(String::new());
    let pt = PhongTo::new();
    let ds = Signal::derive(move || picks.with(|v| v.iter().map(|p| AnhMuc { url: p.preview.clone(), ten: p.name.clone(), nhan: None }).collect::<Vec<_>>()));
    view! {
        <div>
            <span class=lop_nhan>{label}</span>
            <div class="flex flex-wrap items-center gap-2">
                {move || picks.get().into_iter().enumerate().map(|(i, p)| view! {
                    <div class="relative">
                        <AnhNho pt i src=p.preview ten=p.name co="size-16" />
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
                                    match nen::pick_from_event(ev, room).await {
                                        Ok(list) => { let _ = picks.try_update(|v| v.extend(list)); }
                                        Err(m) => { let _ = note.try_set(m); }
                                    }
                                });
                            }
                        />
                    </label>
                })}
            </div>
            <AnhPhongTo pt anh=ds />
            {move || { let n = note.get(); (!n.is_empty()).then(|| view! { <p class="mt-1 text-xs text-rose-300">{n}</p> }) }}
            <p class="mt-1 text-xs text-slate-500">{format!("Tối đa {max} ảnh. Ảnh được thu nhỏ trước khi gửi.")}</p>
        </div>
    }
}
