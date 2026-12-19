//! Admin gốc (tài khoản trùng `ADMIN_USERNAME` trong `.env`): chỉ người này thấy tab Cài đặt (A–E).
//! `RootAdmin` được tạo một lần trong `DataSourcesPanel`; các phần dưới đọc nó trong `<Suspense>` để máy chủ và trình
//! duyệt vẽ giống nhau khi hydrate. Ẩn ở đây chỉ là giao diện: máy chủ tự chặn bằng `require_root_admin`.

use leptos::prelude::*;
use leptos_router::components::A;

#[derive(Clone, Copy)]
pub(super) struct RootAdmin(pub Resource<Result<bool, ServerFnError>>);

/// Chữ thay link sang tab Cài đặt khi người xem không phải admin gốc.
pub(super) const ASK_ROOT_TEXT: &str = "báo admin gốc sửa ở tab Cài đặt";

/// Link sang tab Cài đặt cho admin gốc; người khác thấy `other` (chữ thường, không bấm được).
#[component]
pub(super) fn LinkCaiDat(
    href: &'static str,
    #[prop(into)] label: String,
    #[prop(into)] other: String,
    class: &'static str,
    testid: &'static str,
) -> impl IntoView {
    let root = expect_context::<RootAdmin>().0;
    let fallback = other.clone();
    view! {
        <Suspense fallback=move || view! { <span>{fallback.clone()}</span> }>
            {move || {
                let (label, other) = (label.clone(), other.clone());
                Suspend::new(async move {
                    if root.await.unwrap_or(false) {
                        view! { <A href=href attr:class=class attr:data-testid=testid>{label}</A> }.into_any()
                    } else {
                        view! { <span data-testid=testid>{other}</span> }.into_any()
                    }
                })
            }}
        </Suspense>
    }
}

/// Nội dung tab Cài đặt: admin gốc thấy `children`, người khác thấy một dòng báo.
#[component]
pub(super) fn ChanAdminGoc(children: ChildrenFn) -> impl IntoView {
    let root = expect_context::<RootAdmin>().0;
    view! {
        <Suspense fallback=|| ()>
            {move || {
                let children = children.clone();
                Suspend::new(async move {
                    if root.await.unwrap_or(false) {
                        children().into_any()
                    } else {
                        view! {
                            <p class="m-0 rounded-xl border border-ui-line bg-ui-surface px-4 py-3 text-sm text-ui-ink" data-testid="chi-admin-goc">
                                "Chỉ admin gốc xem được mục này."
                            </p>
                        }
                        .into_any()
                    }
                })
            }}
        </Suspense>
    }
}
