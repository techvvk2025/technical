//! Điện thoại, trang Chi tiết hồ sơ: ô chọn "Thư mục hồ sơ" thay cho cây thư mục (nhóm theo Loại, không có chấm màu).
//! Chọn một hạng mục là chuyển sang trang của hạng mục đó. Máy tính vẫn dùng cây (ẩn/hiện bằng CSS `.hs-pick`).

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use crate::ho_so::api::TreeKind;

#[component]
pub(super) fn ThuMucChon(tree: Vec<TreeKind>, current: String) -> impl IntoView {
    let navigate = use_navigate();
    let groups = tree
        .into_iter()
        .map(|k| {
            let label = format!("{} ({})", k.kind, k.items.len());
            let opts = k
                .items
                .into_iter()
                .map(|i| {
                    let on = i.key == current;
                    view! { <option value=i.key selected=on>{i.name}</option> }
                })
                .collect_view();
            view! { <optgroup label=label>{opts}</optgroup> }
        })
        .collect_view();
    view! {
        <select
            class="hs-sel hs-pick"
            aria-label="Thư mục hồ sơ"
            on:change=move |ev| {
                let k = event_target_value(&ev);
                if !k.is_empty() {
                    navigate(&format!("/ho-so/{k}"), Default::default());
                }
            }
        >
            {groups}
        </select>
    }
}
