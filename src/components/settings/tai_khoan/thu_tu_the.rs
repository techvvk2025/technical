//! "Thứ tự thẻ" trong Tài khoản của tôi: mỗi người tự xếp thứ tự các thẻ ở Trang chủ và các mục trên menu.
//! Chỉ hiện ứng dụng người đó đang dùng được. Nút Lưu chỉ sáng khi có thay đổi.

use leptos::prelude::*;

use crate::api::auth::{save_card_order, CurrentUser};
use crate::components::nav::{card_order, CARD_KEYS};
use crate::components::toast::Toasts;
use crate::components::ui::err_text;
use crate::state::{app_has_feature, app_visible, AppsContext, FeaturesContext, UserContext};

const ARROW: &str = "size-11 shrink-0 cursor-pointer rounded-lg border border-ui-line-strong bg-ui-surface text-base text-ui-ink disabled:cursor-not-allowed disabled:text-ui-faint md:size-9";

/// Đổi chỗ `key` với thẻ đang hiện đứng ngay trước (`up`) hoặc ngay sau; thẻ ẩn giữ nguyên chỗ.
fn swap(order: &mut [&'static str], shown: &[&'static str], key: &str, up: bool) {
    let Some(at) = shown.iter().position(|k| *k == key) else { return };
    let Some(other) = (if up { at.checked_sub(1) } else { Some(at + 1) }).and_then(|i| shown.get(i)) else { return };
    let find = |k: &str| order.iter().position(|o| *o == k);
    if let (Some(a), Some(b)) = (find(key), find(other)) {
        order.swap(a, b);
    }
}

#[component]
pub fn ThuTuThe(user: CurrentUser) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let apps = expect_context::<AppsContext>();
    let features = expect_context::<FeaturesContext>();
    let ctx = expect_context::<UserContext>();
    let saved = RwSignal::new(card_order(&user.card_order));
    let order = RwSignal::new(saved.get_untracked());
    let busy = RwSignal::new(false);
    let shown = move || order.get().into_iter().filter(|k| app_visible(apps, Some(k)) && app_has_feature(features, k)).collect::<Vec<_>>();
    let changed = move || order.get() != saved.get();
    let save = move |_| {
        let next = order.get_untracked();
        // Đúng thứ tự mặc định thì không lưu gì: sau này app đổi mặc định thì người này đổi theo
        let text = if next == CARD_KEYS { String::new() } else { next.join(",") };
        busy.set(true);
        leptos::task::spawn_local(async move {
            match save_card_order(text).await {
                Ok(()) => {
                    toasts.push(true, "Đã lưu thứ tự thẻ.");
                    let _ = saved.try_set(next);
                    ctx.0.refetch();
                }
                Err(e) => toasts.push(false, err_text(&e)),
            }
            let _ = busy.try_set(false);
        });
    };
    view! {
        <section class="mt-4 flex max-w-[560px] flex-col gap-3 rounded-[14px] border border-ui-line bg-ui-surface px-4 py-4 md:px-[18px]">
            <div>
                <h2 class="m-0 text-[17px] font-bold">"Thứ tự thẻ"</h2>
                <p class="mb-0 mt-1 text-[13px] text-ui-muted">"Áp dụng cho các thẻ ở Trang chủ và các mục trên menu. Chỉ đổi cho tài khoản của bạn."</p>
            </div>
            <Suspense fallback=|| view! { <div class="min-h-[240px]"></div> }>
                <ol class="m-0 flex list-none flex-col gap-1.5 p-0">
                    {move || {
                        let list = shown();
                        let last = list.len().saturating_sub(1);
                        list.iter()
                            .copied()
                            .enumerate()
                            .map(|(i, key)| {
                                let name = crate::apps::find(key).map(|a| a.name).unwrap_or(key);
                                let go = move |up: bool| {
                                    let now = untrack(shown);
                                    order.update(|o| swap(o, &now, key, up));
                                };
                                view! {
                                    <li class="flex items-center gap-2 rounded-[10px] border border-ui-line px-3 py-1.5">
                                        <span class="w-5 shrink-0 text-sm text-ui-muted">{i + 1}</span>
                                        <b class="min-w-0 flex-1 text-sm">{name}</b>
                                        <button type="button" class=ARROW aria-label=format!("Đưa {name} lên") disabled={i == 0} on:click=move |_| go(true)>"▲"</button>
                                        <button type="button" class=ARROW aria-label=format!("Đưa {name} xuống") disabled={i == last} on:click=move |_| go(false)>"▼"</button>
                                    </li>
                                }
                            })
                            .collect_view()
                    }}
                </ol>
            </Suspense>
            <div class="flex flex-wrap gap-2">
                <button
                    type="button"
                    class="h-11 cursor-pointer whitespace-nowrap rounded-[10px] border-0 bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:bg-ui-chip disabled:text-ui-faint md:h-10"
                    disabled=move || busy.get() || !changed()
                    on:click=save
                >
                    "Lưu"
                </button>
                <button
                    type="button"
                    class="h-11 cursor-pointer whitespace-nowrap rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-sm font-semibold text-ui-ink disabled:cursor-not-allowed disabled:text-ui-faint md:h-10"
                    disabled=move || busy.get() || order.get() == CARD_KEYS
                    on:click=move |_| order.set(CARD_KEYS.to_vec())
                >
                    "Về mặc định"
                </button>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap_skips_hidden_cards() {
        let mut o = CARD_KEYS.to_vec();
        // suachua bị ẩn: đưa events lên thì đổi chỗ với maintenance
        let shown = ["maintenance", "events", "hoso"];
        swap(&mut o, &shown, "events", true);
        assert_eq!(o, ["events", "suachua", "maintenance", "hoso", "nangluong"]);
        swap(&mut o, &["events", "maintenance", "hoso"], "events", true);
        swap(&mut o, &["events", "maintenance", "hoso"], "hoso", false);
        assert_eq!(o, ["events", "suachua", "maintenance", "hoso", "nangluong"]);
    }
}
