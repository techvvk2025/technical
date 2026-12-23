//! Shared page frame after login: left sidebar (desktop), top bar + bottom bar (phone).
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

use super::bong_bong::{BongBong, ChamDo};
use super::icons::{Icon, IconKind};
use super::nav::{active_section, CHI_MAY_TINH, order_sections, effective_tab, settings_href, sub_item_active, sub_item_exact, sub_items, sub_items_for, SECTIONS, SETTINGS_SECTION};
use crate::api::auth::logout;
use crate::browser::hard_navigate;
use crate::home::config::APP_NAME;
use crate::state::{app_disabled, app_has_feature, app_visible, nav_item_visible, AppsContext, FeaturesContext, UserContext};

/// Shared page frame after login: sidebar (desktop) or top bar + bottom bar (phone), then the page content.
#[component]
pub fn AppShell(children: Children) -> impl IntoView {
    view! {
        // NO overflow-hidden / transform / filter here: they break `position: sticky` of the sidebar
        // and `position: fixed` of dialogs.
        <div class="flex min-h-screen flex-col bg-ui-bg text-ui-ink lg:flex-row">
            <AppHeader />
            <div class="flex min-w-0 flex-1 flex-col">{children()}</div>
        </div>
    }
}

#[component]
pub fn AppHeader() -> impl IntoView {
    let logout_action = Action::new(|_: &()| async move { logout().await });
    Effect::new(move |_| {
        if logout_action.value().get().is_some() {
            hard_navigate("/login");
        }
    });
    view! {
        <MobileTopBar logout_action=logout_action />
        <SideNav logout_action=logout_action />
        <BottomNav />
    }
}

/// App logo (ring with a dot); `class` sets the size.
#[component]
fn Logo(class: &'static str) -> impl IntoView {
    view! {
        <svg viewBox="0 0 32 32" class=class aria-hidden="true">
            <circle cx="16" cy="16" r="13" fill="none" stroke-width="2" class="stroke-ui-accent-2" />
            <circle cx="16" cy="16" r="4" class="fill-ui-accent-2" />
        </svg>
    }
}

/// Phone top bar (phone and portrait tablet, below 1024px): logo on the left quarter, app name + user name + logout on the right three quarters.
#[component]
fn MobileTopBar(logout_action: Action<(), Result<(), ServerFnError>>) -> impl IntoView {
    let user = expect_context::<UserContext>();
    view! {
        <header class="mobile-top-bar grid grid-cols-[minmax(0,1fr)_minmax(0,3fr)] items-center gap-x-2 border-b border-ui-line bg-ui-surface px-3 py-2.5 lg:hidden">
            <div class="flex items-center justify-center">
                <svg viewBox="0 0 32 32" class="size-14" role="img" aria-label="Ảnh đại diện ứng dụng">
                    <circle cx="16" cy="16" r="13" fill="none" stroke-width="2" class="stroke-ui-accent-2" />
                    <circle cx="16" cy="16" r="4" class="fill-ui-accent-2" />
                </svg>
            </div>
            <div class="flex min-w-0 flex-col gap-1.5">
                <span class="text-xs font-bold tracking-[0.18em] text-ui-accent">{APP_NAME}</span>
                <div class="flex items-center justify-between gap-2 text-xs tracking-[0.04em]">
                    <span class="flex min-w-0 flex-1 items-center gap-1.5">
                        <span class="size-2 shrink-0 rounded-full bg-ui-ok"></span>
                        <Suspense fallback=|| ()>
                            {move || {
                                user.0.get().and_then(|r| r.ok()).flatten().map(|u| {
                                    view! {
                                        <A href="/settings?tab=account" attr:class="font-semibold uppercase leading-[1.3] text-ui-ink [overflow-wrap:anywhere]">
                                            {u.full_name}
                                        </A>
                                    }
                                })
                            }}
                        </Suspense>
                    </span>
                    <button
                        type="button"
                        class="min-h-8 shrink-0 whitespace-nowrap rounded-full bg-ui-chip px-2.5 text-xs text-ui-ink"
                        on:click=move |_| { logout_action.dispatch(()); }
                    >
                        "Đăng xuất"
                    </button>
                </div>
            </div>
        </header>
    }
}

/// Mục chính hiện khi app còn ít nhất một tính năng dùng được và ít nhất một mục con dùng được.
fn section_has_items(index: usize, apps: AppsContext, features: FeaturesContext) -> bool {
    match SECTIONS[index].app {
        // Mục chính của một app chỉ hiện khi người dùng còn dùng được ít nhất một tính năng của app đó
        Some(app) if !app_has_feature(features, app) => false,
        Some(_) => sub_items(Some(index)).iter().any(|it| nav_item_visible(apps, features, it.href)),
        None => true,
    }
}

/// Đường dẫn của mục chính: trang mặc định, không dùng được thì mở mục con đầu tiên còn dùng được.
fn section_href(index: usize, default: &'static str, apps: AppsContext, features: FeaturesContext, admin: bool) -> &'static str {
    if index == SETTINGS_SECTION {
        return settings_href(admin);
    }
    if nav_item_visible(apps, features, default) {
        return default;
    }
    sub_items(Some(index)).iter().find(|it| nav_item_visible(apps, features, it.href)).map(|it| it.href).unwrap_or(default)
}

fn is_admin_user(user: UserContext) -> bool {
    user.0.get().and_then(|r| r.ok()).flatten().map(|u| u.is_admin()).unwrap_or(false)
}

/// Indexes into `SECTIONS` of the main items the user may see (same rules as the old top menu).
fn visible_sections(user: UserContext, apps: AppsContext, features: FeaturesContext) -> Vec<usize> {
    let me = user.0.get().and_then(|r| r.ok()).flatten();
    let admin = me.as_ref().is_some_and(|u| u.is_admin());
    let list = SECTIONS
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.admin_only || admin)
        .filter(|(_, s)| app_visible(apps, s.app))
        .filter(|(i, _)| section_has_items(*i, apps, features))
        .map(|(i, _)| i)
        .collect();
    order_sections(list, me.map(|u| u.card_order).unwrap_or_default().as_slice())
}

/// Value of the `tab` query parameter from a raw search string such as `?tab=users&x=1`.
fn tab_from_search(search: &str) -> Option<String> {
    search
        .trim_start_matches('?')
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .find(|(k, _)| *k == "tab")
        .map(|(_, v)| v.to_string())
}

#[cfg(test)]
mod tab_tests {
    use super::tab_from_search;

    #[test]
    fn reads_tab_param() {
        assert_eq!(tab_from_search("?tab=users"), Some("users".into()));
        assert_eq!(tab_from_search("?x=1&tab=apps"), Some("apps".into()));
        assert_eq!(tab_from_search(""), None);
        assert_eq!(tab_from_search("?tabs=1"), None);
    }
}

/// Left sidebar (desktop, 1024px and up): logo, menu (scrolls on its own), then user name + logout (always visible).
#[component]
fn SideNav(logout_action: Action<(), Result<(), ServerFnError>>) -> impl IntoView {
    let user = expect_context::<UserContext>();
    let apps = expect_context::<AppsContext>();
    let features = expect_context::<FeaturesContext>();
    let path = use_location().pathname;
    // Read the query string from the router's own location signal: `use_query_map()` creates a memo owned by this
    // component, which is disposed when the 404 fallback frame is replaced and then panics inside the Suspense closure.
    let search = use_location().search;
    view! {
        <aside
            class="hidden lg:sticky lg:top-0 lg:z-30 lg:flex lg:h-screen lg:w-[13.75rem] lg:shrink-0 lg:self-start lg:flex-col lg:gap-1 lg:border-r lg:border-ui-line lg:bg-ui-surface lg:px-3.5 lg:py-4"
            aria-label="Menu"
        >
            <div class="mb-2 flex items-center gap-2.5 border-b border-ui-line-soft px-1.5 pb-3.5 pt-1">
                <Logo class="size-8 shrink-0" />
                <span class="whitespace-nowrap text-[0.8125rem] font-bold tracking-[0.1em] text-ui-accent">{APP_NAME}</span>
            </div>
            <nav aria-label="Menu chính" class="flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto">
                <Suspense fallback=|| ()>
                    {move || {
                        let p = path.get();
                        let admin = is_admin_user(user);
                        let tab = effective_tab(tab_from_search(&search.get()), admin);
                        let current = active_section(&p);
                        visible_sections(user, apps, features)
                            .into_iter()
                            .map(|i| {
                                let s = &SECTIONS[i];
                                let open = Some(i) == current;
                                let cls = if open {
                                    "bg-ui-accent-bg font-bold text-ui-accent"
                                } else {
                                    "font-semibold text-ui-ink-2 hover:bg-ui-chip-soft hover:text-ui-ink"
                                };
                                // Sub items of the open section (QUẢN TRỊ sub items depend on role)
                                let subs = if open {
                                    let items = sub_items_for(current, admin);
                                    let links = items
                                        .iter()
                                        .filter(|it| nav_item_visible(apps, features, it.href))
                                        .map(|it| {
                                            let scls = if sub_item_active(&p, tab.as_deref(), it) {
                                                "bg-ui-accent-bg-soft font-semibold text-ui-accent"
                                            } else {
                                                "text-ui-ink-3 hover:bg-ui-chip-soft hover:text-ui-ink"
                                            };
                                            view! {
                                                <A
                                                    href=it.href
                                                    exact=sub_item_exact(it)
                                                    attr:class=format!("flex min-h-9 items-center rounded-md px-2.5 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-accent-2 {scls}")
                                                >
                                                    {it.label}
                                                </A>
                                            }
                                        })
                                        .collect::<Vec<_>>();
                                    (!links.is_empty()).then(|| view! {
                                        <div class="mb-2 ml-[1.125rem] mt-1 flex flex-col gap-px border-l-2 border-ui-line pl-2.5">{links}</div>
                                    })
                                } else {
                                    None
                                };
                                let off = app_disabled(apps, s.app);
                                view! {
                                    <A
                                        href=section_href(i, s.href, apps, features, admin)
                                        attr:class=format!("flex min-h-10 items-center gap-2 rounded-lg px-3 text-[0.8125rem] tracking-[0.04em] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-accent-2 {cls}")
                                    >
                                        {s.label}
                                        {s.app.map(|a| view! { <BongBong app=a class="ml-auto" /> })}
                                        {off.then(|| view! { <span class="ml-auto shrink-0 whitespace-nowrap rounded-full bg-ui-warn-bg px-1.5 py-px text-[0.625rem] font-semibold normal-case tracking-normal text-ui-warn-ink">"Đang tắt"</span> })}
                                    </A>
                                    {subs}
                                }
                            })
                            .collect_view()
                    }}
                </Suspense>
            </nav>
            <div class="mt-3 shrink-0 border-t border-ui-line-soft px-1.5 pb-1 pt-3">
                <div class="flex min-w-0 flex-col items-start gap-2">
                    <Suspense fallback=|| view! { <span class="block h-4 w-28 rounded bg-ui-chip"></span> }>
                        {move || {
                            user.0.get().and_then(|r| r.ok()).flatten().map(|u| {
                                view! {
                                    <A
                                        href="/settings?tab=account"
                                        attr:class="flex min-w-0 items-start gap-1.5 text-xs font-semibold uppercase leading-[1.35] tracking-[0.04em] text-ui-ink [overflow-wrap:anywhere] hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-accent-2"
                                    >
                                        <span class="mt-1 size-2 shrink-0 rounded-full bg-ui-ok"></span>
                                        <span>{u.full_name}</span>
                                    </A>
                                }
                            })
                        }}
                    </Suspense>
                    <button
                        type="button"
                        class="min-h-8 whitespace-nowrap rounded-full bg-ui-chip px-3 text-xs text-ui-ink hover:bg-ui-line focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-accent-2"
                        on:click=move |_| { logout_action.dispatch(()); }
                    >
                        "Đăng xuất"
                    </button>
                </div>
            </div>
        </aside>
    }
}

/// Thanh chọn ứng dụng ở dòng cuối màn hình, hiện trên điện thoại và máy tính bảng dọc (dưới 1024px).
/// Một hàng ngang: nút dropdown (bấm để mở danh sách ứng dụng) + các tab của ứng dụng đang mở, kéo ngang được.
/// Nội dung trang cuộn bình thường phía trên (CSS `body:has(.bottom-nav)` chừa chỗ ở cuối trang).
#[component]
fn BottomNav() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let apps = expect_context::<AppsContext>();
    let features = expect_context::<FeaturesContext>();
    let path = use_location().pathname;
    // Read the query string from the router's own location signal: `use_query_map()` creates a memo owned by this
    // component, which is disposed when the 404 fallback frame is replaced and then panics inside the Suspense closure.
    let search = use_location().search;
    let open = RwSignal::new(false);
    // Chuyển trang xong thì đóng danh sách
    Effect::new(move |_| {
        path.track();
        search.track();
        open.set(false);
        // Tab đang mở không bị cắt ở mép phải thanh dưới (chờ thanh vẽ xong)
        set_timeout(|| crate::browser::cuon_ngang_toi(".bottom-nav .tab-dang-mo"), std::time::Duration::from_millis(150));
    });

    view! {
        <nav
            class="bottom-nav fixed inset-x-0 bottom-0 z-40 border-t border-ui-line bg-ui-surface pb-[env(safe-area-inset-bottom)] lg:hidden"
            aria-label="Chọn ứng dụng"
        >
            // Lớp trong suốt phủ màn hình: bấm ra ngoài danh sách thì đóng
            {move || open.get().then(|| view! { <div class="fixed inset-0" on:click=move |_| open.set(false)></div> })}
            <div class="relative">
                <Suspense fallback=|| ()>
                    {move || {
                        let p = path.get();
                        let admin = is_admin_user(user);
                        let tab = effective_tab(tab_from_search(&search.get()), admin);
                        let current = active_section(&p);
                        let sections = visible_sections(user, apps, features);
                        let (label, icon) = match current {
                            Some(i) => (SECTIONS[i].label, SECTIONS[i].icon),
                            None => ("ỨNG DỤNG", IconKind::Apps),
                        };
                        // Mục con của ứng dụng đang mở (QUẢN TRỊ: theo vai trò)
                        let subs = sub_items_for(current, admin);
                        let tabs = subs
                            .iter()
                            .filter(|it| nav_item_visible(apps, features, it.href))
                            .map(|it| {
                                let cls = if sub_item_active(&p, tab.as_deref(), it) {
                                    "tab-dang-mo bg-ui-accent-bg font-semibold text-ui-accent"
                                } else {
                                    "text-ui-ink-3"
                                };
                                view! {
                                    <A
                                        href=it.href
                                        exact=sub_item_exact(it)
                                        attr:class=format!("min-h-10 shrink-0 items-center whitespace-nowrap rounded-full px-3 text-[0.8125rem] flex {cls}")
                                    >
                                        {it.label}
                                    </A>
                                }
                            })
                            .collect_view();
                        let has_tabs = !subs.is_empty();
                        let current_off = current.is_some_and(|i| app_disabled(apps, SECTIONS[i].app));
                        view! {
                            {move || open.get().then(|| view! {
                                <div
                                    class="absolute bottom-full left-2 right-2 mb-2 max-h-[70vh] overflow-y-auto rounded-2xl border border-ui-line bg-ui-surface p-1.5 shadow-[0_10px_30px_rgba(22,32,42,0.15)]"
                                    role="menu"
                                >
                                    {sections
                                        .iter()
                                        .map(|i| {
                                            // Sao chép sang biến cục bộ: view không được giữ tham chiếu tới `sections`
                                            let s = &SECTIONS[*i];
                                            let (href, label, icon) = (section_href(*i, s.href, apps, features, admin), s.label, s.icon);
                                            let off = app_disabled(apps, s.app);
                                            let cls = if Some(*i) == current {
                                                "bg-ui-accent-bg text-ui-accent"
                                            } else {
                                                "text-ui-ink active:bg-ui-chip-soft"
                                            };
                                            let an = if s.app == Some(CHI_MAY_TINH) { "max-md:hidden" } else { "" };
                                            view! {
                                                <A
                                                    href=href
                                                    attr:class=format!("flex items-center gap-3 rounded-xl px-3 py-3 text-sm font-semibold tracking-wide {cls} {an}")
                                                >
                                                    <Icon kind=icon class="size-5" />
                                                    {label}
                                                    {s.app.map(|a| view! { <BongBong app=a class="ml-auto" /> })}
                                                    {off.then(|| view! { <span class="ml-auto rounded-full bg-ui-warn-bg px-1.5 py-px text-[0.625rem] font-semibold normal-case tracking-normal text-ui-warn-ink">"Đang tắt"</span> })}
                                                </A>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            })}
                            <div class="flex h-14 items-center gap-1 px-2">
                                <button
                                    type="button"
                                    class=if has_tabs {
                                        "flex h-11 shrink-0 items-center gap-2 rounded-[10px] border border-ui-line-strong bg-ui-chip-soft px-2.5 text-xs font-bold uppercase tracking-[0.04em] text-ui-accent"
                                    } else {
                                        "flex h-11 flex-1 items-center justify-center gap-2 rounded-[10px] border border-ui-line-strong bg-ui-chip-soft px-2.5 text-[0.8125rem] font-bold uppercase tracking-[0.04em] text-ui-accent"
                                    }
                                    aria-haspopup="menu"
                                    aria-expanded=move || open.get().to_string()
                                    on:click=move |_| open.update(|o| *o = !*o)
                                >
                                    <Icon kind=icon class="size-5" />
                                    <span>{label}</span>
                                    <ChamDo />
                                    {current_off.then(|| view! {
                                        <span class="size-1.5 shrink-0 rounded-full bg-ui-warn-ink" title="Đang tắt" aria-label="Đang tắt"></span>
                                    })}
                                    <Icon kind=IconKind::ChevronUp class="size-4" />
                                </button>
                                {has_tabs.then(|| view! {
                                    <div class="flex min-w-0 flex-1 touch-pan-x items-center gap-1 overflow-x-auto overscroll-x-contain [scrollbar-width:none] [&::-webkit-scrollbar]:hidden">
                                        {tabs}
                                    </div>
                                })}
                            </div>
                        }
                    }}
                </Suspense>
            </div>
        </nav>
    }
}
