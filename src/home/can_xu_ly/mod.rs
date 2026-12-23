//! Ô "Cần xử lý hôm nay" dưới các thẻ ở Trang chủ (bản vẽ `Main`, `Mobile`). Trang cài đặt: `cai_dat.rs`.

mod cai_dat;

pub use cai_dat::CanXuLyCaiDatPage;

use leptos::prelude::*;
use leptos_router::components::A;

use crate::api::can_xu_ly::{can_xu_ly, TodoBox};
use crate::components::ui::{errors_visible, LoadError, OverviewList};
use crate::state::UserContext;

const TITLE: &str = "Cần xử lý hôm nay";

pub type Data = Resource<Result<Option<TodoBox>, ServerFnError>>;

/// Tạo ở thân `HomePage` (quy tắc hydrate, TASK-157).
pub fn resource() -> Data {
    Resource::new(|| (), |_| can_xu_ly())
}

#[component]
pub fn CanXuLy(data: Data) -> impl IntoView {
    let user = expect_context::<UserContext>();
    view! {
        <Suspense fallback=|| view! { <div class="min-h-[11.25rem] rounded-xl border border-ui-line bg-ui-surface" aria-busy="true"></div> }>
            // `Suspend` trực tiếp (không `move || Suspend`): xem home/mod.rs
            {Suspend::new(async move {
                match data.await {
                    Ok(Some(d)) => {
                        let admin = matches!(user.0.await, Ok(Some(u)) if u.is_admin());
                        body(d, admin)
                    }
                    Ok(None) => ().into_any(),
                    Err(e) => {
                        let show = errors_visible(user).await;
                        view! { <LoadError show=show title="Không tải được ô Cần xử lý hôm nay." message=crate::components::ui::err_text(&e) /> }.into_any()
                    }
                }
            })}
        </Suspense>
    }
}

fn body(d: TodoBox, admin: bool) -> AnyView {
    let action = admin.then(|| {
        view! {
            <A
                href="/settings/can-xu-ly"
                attr:aria-label="Cài đặt ô Cần xử lý hôm nay"
                attr:class="inline-flex min-h-11 items-center gap-1.5 rounded-lg border border-ui-line-strong px-3 text-[0.8125rem] font-semibold text-ui-accent no-underline hover:bg-ui-chip-soft md:min-h-9"
            >
                <span aria-hidden="true">"⚙"</span>
                "Cài đặt"
            </A>
        }
        .into_any()
    });
    let failed = (!d.failed.is_empty()).then(|| view! { <p class="m-0 text-xs text-ui-danger">{format!("Chưa đọc được việc của: {}", d.failed.join(", "))}</p> });
    view! {
        <div class="flex flex-col gap-2 text-ui-ink">
            <OverviewList
                title=TITLE
                noun="việc"
                total=d.total
                heads=&[("Ứng dụng", "w-[18%]"), ("Việc", "w-[46%]"), ("Hạn", "w-[16%]"), ("Trạng thái", "w-[20%]")]
                main=1
                chip=3
                rows=d.rows
                shown=d.row_count
                action=action
            />
            {failed}
        </div>
    }
    .into_any()
}
