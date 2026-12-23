//! Chỉ hiện nội dung khi người đang đăng nhập được dùng tính năng `feature` (khóa trong `apps::FEATURES`).
//! Quyền thật vẫn do máy chủ chặn; ở đây chỉ để không hiện nút bấm vào sẽ bị từ chối.

use leptos::prelude::*;

use crate::state::{feature_visible, FeaturesContext};

/// Danh sách quyền là một Resource nên nằm trong Suspense riêng (luật hydrate).
#[component]
pub fn TheoQuyen(feature: &'static str, children: ChildrenFn) -> impl IntoView {
    let features = expect_context::<FeaturesContext>();
    let children = StoredValue::new(children);
    view! {
        <Suspense fallback=|| ()>
            {move || feature_visible(features, Some(feature)).then(|| children.with_value(|c| c()))}
        </Suspense>
    }
}
