//! Một hướng dẫn: dòng bảng trên máy tính, thẻ trên điện thoại (cùng khối, CSS đổi bố cục).

use leptos::prelude::*;
use leptos_router::components::A;
use crate::ho_so::api::HdRow;
use crate::ho_so::huong_dan::logic::device_label;
use super::them::Mo;

/// `stt`: số thứ tự trong danh sách đang hiển thị.
pub(super) fn row_view(stt: usize, r: HdRow, can_add: bool, open: RwSignal<Option<Mo>>) -> impl IntoView {
    let dev = device_label(&r);
    let meta = [dev.as_str(), r.version.as_str(), r.updated.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · ");
    let dash = |s: &str| if s.is_empty() { "—".to_string() } else { s.to_string() };
    let file_btn = r.clone();
    view! {
        <div class="hd-row">
            <div class="hd-stt">{stt}</div>
            <div class="hd-nm">
                <b>{r.name.clone()}</b>
                {(!r.note.is_empty()).then(|| view! { <small>{r.note.clone()}</small> })}
            </div>
            <div class="hd-gr">{(!r.group.is_empty()).then(|| view! { <span class="hd-pill">{r.group.clone()}</span> })}</div>
            <div class="hd-dv" title=r.device.clone()>{dash(&dev)}</div>
            <div class="hd-vr">{dash(&r.version)}</div>
            <div class="hd-up">{dash(&r.updated)}</div>
            <div class="hd-meta">{meta}</div>
            <div class="hd-act">
                {match r.file_id.clone() {
                    Some(id) => view! { <A href=format!("/ho-so/huong-dan/xem/{id}") attr:class="hd-btn fill">"Xem hướng dẫn ▸"</A> }.into_any(),
                    None => view! { <button type="button" class="hd-btn fill" disabled=true title="Chưa có file">"Xem hướng dẫn ▸"</button> }.into_any(),
                }}
                {can_add.then(|| view! {
                    <button type="button" class="hd-btn" on:click=move |_| open.set(Some(Mo::File(file_btn.clone())))>"+ File"</button>
                })}
            </div>
        </div>
    }
}
