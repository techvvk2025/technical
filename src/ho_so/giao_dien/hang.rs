//! Một dòng hạng mục trong danh sách Hồ sơ.

use leptos::prelude::*;
use leptos_router::components::A;
use crate::ho_so::api::*;
use crate::ho_so::logic::kind_class;

pub(super) fn row_view(r: ItemRow, can_add: bool, add: RwSignal<Option<String>>) -> impl IntoView {
    let href = format!("/ho-so/{}", r.key);
    let key = r.key.clone();
    let note = r.note.clone();
    view! {
        <div class=format!("hs-row {}", r.status)>
            <div class="hs-stt">{r.stt.clone()}</div>
            <div class="hs-name">
                <b>{r.name.clone()}</b>
                {(!r.priority.is_empty()).then(|| view! { <span class=format!("hs-pr {}", r.priority_class)>{r.priority.clone()}</span> })}
                {(!note.is_empty()).then(|| view! { <small>{note}</small> })}
            </div>
            <div class="hs-kind"><span class=format!("hs-ty {}", kind_class(&r.kind))>{r.kind.clone()}</span></div>
            <div class="hs-freq">{r.freq.clone()}</div>
            <div class="hs-end">{if r.end.is_empty() { "—".to_string() } else { r.end.clone() }}</div>
            <div class="hs-st"><span class=format!("hs-pill {}", r.status)>{r.label.clone()}</span></div>
            <div class="hs-act">
                <A href=href attr:class="hs-btn fill">"XEM HỒ SƠ ▸"</A>
                {can_add.then(|| view! {
                    <button type="button" class="hs-btn" on:click=move |_| add.set(Some(key.clone()))>"＋ FILE"</button>
                })}
            </div>
        </div>
    }
}

// ================================================================ Cửa sổ thêm file / hồ sơ
