//! Khung chung sau đăng nhập: menu dọc (máy tính), thanh trên và thanh chọn ứng dụng ở đáy (điện thoại).
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_location, use_query_map};

use super::icons::{Icon, IconKind};
use super::nav::{active_section, sub_item_active, sub_items, MAINTENANCE_SUB, SECTIONS, SETTINGS_SECTION};
use crate::api::auth::logout;
use crate::browser::hard_navigate;
use crate::home::config::APP_NAME;
use crate::state::{app_has_feature, app_visible, nav_item_visible, AppsContext, FeaturesContext, UserContext};

/// Current local time as "hh:mm" (browser only; "--:--" during SSR).
pub(crate) fn now_hhmm() -> String {
    #[cfg(feature = "hydrate")]
    {
        let d = web_sys::js_sys::Date::new_0();
        format!("{:02}:{:02}", d.get_hours(), d.get_minutes())
    }
    #[cfg(not(feature = "hydrate"))]
    {
        "--:--".to_string()
    }
}

/// Màu và font chung của khung (theo bản vẽ `Nav`, `Main`, `Mobile` trong docs/giao-dien/ban-mau).
const NAV_ACTIVE: &str = "bg-[#e3efee] text-[#0b4f52] font-bold";
const NAV_IDLE: &str = "text-[#3b4550] font-semibold hover:bg-[#f1f6f5]";
const SUB_ACTIVE: &str = "bg-[#f1f6f5] text-[#0b4f52] font-semibold";
const SUB_IDLE: &str = "text-[#4a535d] hover:bg-[#f6f5f1]";

/// Khung chung của mọi trang sau đăng nhập.
/// - Máy tính (từ 768px): menu dọc bên trái, cao bằng màn hình, đứng yên khi cuộn; tên người dùng và Đăng xuất ở đáy cột.
/// - Điện thoại: thanh trên 2 dòng (tên app; tên người dùng + Đăng xuất) và thanh chọn ứng dụng ở đáy màn hình.
#[component]
pub fn AppShell(children: Children) -> impl IntoView {
    view! {
        <div class="app-shell min-h-screen bg-[#f4f3ef] text-[#16202a] md:flex">
            <SideNav />
            <div class="flex min-h-screen min-w-0 flex-1 flex-col">
                <MobileTopBar />
                {children()}
            </div>
            <BottomNav />
        </div>
    }
}

/// Hành động Đăng xuất dùng chung cho menu máy tính và thanh trên điện thoại.
fn logout_action() -> Action<(), Result<(), ServerFnError>> {
    let action = Action::new(|_: &()| async move { logout().await });
    Effect::new(move |_| {
        if action.value().get().is_some() {
            hard_navigate("/login");
        }
    });
    action
}

/// Logo tròn chấm giữa (sau này là ảnh đại diện của ứng dụng).
#[component]
fn Logo(size: u32) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 32 32" class="shrink-0" role="img" aria-label="Ảnh đại diện ứng dụng">
            <circle cx="16" cy="16" r="13" fill="none" stroke="#0f5f63" stroke-width="2" />
            <circle cx="16" cy="16" r="4" fill="#0f5f63" />
        </svg>
    }
}

/// Tên người đăng nhập: luôn hiện đủ (tên dài thì xuống dòng), bấm vào mở "Tài khoản của tôi".
#[component]
fn UserName() -> impl IntoView {
    let user = expect_context::<UserContext>();
    view! {
        <Suspense fallback=|| ()>
            {move || {
                user.0.get().and_then(|r| r.ok()).flatten().map(|u| {
                    view! {
                        <A
                            href="/settings?tab=account"
                            attr:class="flex min-w-0 items-start gap-1.5 text-xs font-semibold uppercase leading-[1.35] tracking-[0.04em] text-[#16202a] [overflow-wrap:anywhere] hover:underline"
                        >
                            <span class="mt-1 size-2 shrink-0 rounded-full bg-[#1d7a46]"></span>
                            <span>{u.full_name}</span>
                        </A>
                    }
                })
            }}
        </Suspense>
    }
}

/// Menu dọc bên trái (máy tính).
#[component]
fn SideNav() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let apps = expect_context::<AppsContext>();
    let features = expect_context::<FeaturesContext>();
    let path = use_location().pathname;
    let query = use_query_map();
    let logout = logout_action();
    view! {
        <aside class="sticky top-0 hidden h-screen w-[220px] shrink-0 flex-col border-r border-[#e4e2dc] bg-white px-3.5 py-4 md:flex">
            <div class="mb-2 flex items-center gap-2.5 border-b border-[#ecebe6] px-1.5 pb-3.5 pt-1">
                <Logo size=32 />
                <span class="whitespace-nowrap text-[13px] font-bold tracking-[0.1em] text-[#0b4f52]">{APP_NAME}</span>
            </div>
            // Menu dài hơn màn hình thì phần này cuộn riêng, không che phần tên ở đáy
            <nav class="flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto" aria-label="Điều hướng chính">
                <Suspense fallback=|| ()>
                    {move || {
                        let p = path.get();
                        let tab = query.get().get("tab");
                        let current = active_section(&p);
                        let admin = is_admin_user(user);
                        SECTIONS
                            .iter()
                            .enumerate()
                            .filter(|(_, s)| !s.admin_only || admin)
                            .filter(|(_, s)| app_visible(apps, s.app))
                            .filter(|(i, _)| section_has_items(*i, apps, features))
                            .map(|(i, s)| {
                                let on = Some(i) == current;
                                let subs = if on { sub_items(current) } else { &[][..] };
                                let links = subs
                                    .iter()
                                    .filter(|it| nav_item_visible(apps, features, it.href))
                                    .map(|it| {
                                        let cls = if sub_item_active(&p, tab.as_deref(), it) { SUB_ACTIVE } else { SUB_IDLE };
                                        view! {
                                            <A href=it.href attr:class=format!("flex min-h-9 items-center rounded-md px-2.5 text-sm {cls}")>
                                                {it.label}
                                            </A>
                                        }
                                    })
                                    .collect_view();
                                let cls = if on { NAV_ACTIVE } else { NAV_IDLE };
                                view! {
                                    <div class="flex flex-col">
                                        <A
                                            href=section_href(i, s.href, apps, features)
                                            attr:class=format!("flex min-h-10 items-center rounded-lg px-3 text-[13px] tracking-[0.04em] {cls}")
                                        >
                                            {s.label}
                                        </A>
                                        {(!subs.is_empty()).then(|| view! {
                                            <div class="mb-2 ml-[18px] mt-1 flex flex-col gap-px border-l-2 border-[#e4e2dc] pl-2.5">{links}</div>
                                        })}
                                    </div>
                                }
                            })
                            .collect_view()
                    }}
                </Suspense>
            </nav>
            <div class="mt-3 flex flex-col items-start gap-2 border-t border-[#ecebe6] px-1.5 pb-1 pt-3">
                <UserName />
                <button
                    type="button"
                    class="min-h-8 whitespace-nowrap rounded-full bg-[#ecebe6] px-3 text-xs text-[#16202a] hover:bg-[#e4e2dc]"
                    on:click=move |_| { logout.dispatch(()); }
                >
                    "Đăng xuất"
                </button>
            </div>
        </aside>
    }
}

/// Thanh trên cùng (điện thoại): 1/4 trái là logo; 3/4 phải 2 dòng: tên app; tên người dùng + Đăng xuất.
#[component]
fn MobileTopBar() -> impl IntoView {
    let logout = logout_action();
    view! {
        <header class="grid grid-cols-[minmax(0,1fr)_minmax(0,3fr)] items-center gap-x-2 border-b border-[#e4e2dc] bg-white px-3 py-2.5 md:hidden">
            <div class="flex items-center justify-center"><Logo size=56 /></div>
            <div class="flex min-w-0 flex-col gap-1.5">
                <span class="text-xs font-bold tracking-[0.18em] text-[#0b4f52]">{APP_NAME}</span>
                <div class="flex items-center justify-between gap-2">
                    <div class="min-w-0 flex-1"><UserName /></div>
                    <button
                        type="button"
                        class="min-h-8 shrink-0 whitespace-nowrap rounded-full bg-[#ecebe6] px-2.5 text-xs text-[#16202a]"
                        on:click=move |_| { logout.dispatch(()); }
                    >
                        "Đăng xuất"
                    </button>
                </div>
            </div>
        </header>
    }
}

/// Mục chính hiện khi app còn ít nhất một tính năng dùng được; riêng BẢO TRÌ còn cần ít nhất một mục con dùng được.
fn section_has_items(index: usize, apps: AppsContext, features: FeaturesContext) -> bool {
    match SECTIONS[index].app {
        // Mục chính của một app chỉ hiện khi người dùng còn dùng được ít nhất một tính năng của app đó
        Some(app) if !app_has_feature(features, app) => false,
        _ => index != 1 || MAINTENANCE_SUB.iter().any(|it| nav_item_visible(apps, features, it.href)),
    }
}

/// Đường dẫn của mục chính. BẢO TRÌ mở mục con đầu tiên còn dùng được (không phải lúc nào cũng là Tổng quan).
fn section_href(index: usize, default: &'static str, apps: AppsContext, features: FeaturesContext) -> &'static str {
    if index == 1 {
        return MAINTENANCE_SUB.iter().find(|it| nav_item_visible(apps, features, it.href)).map(|it| it.href).unwrap_or(default);
    }
    default
}

fn is_admin_user(user: UserContext) -> bool {
    user.0.get().and_then(|r| r.ok()).flatten().map(|u| u.is_admin()).unwrap_or(false)
}

/// Thanh chọn ứng dụng ở dòng cuối màn hình, chỉ hiện trên điện thoại (dưới 768px).
/// Một hàng ngang: nút dropdown (bấm để mở danh sách ứng dụng) + các tab của ứng dụng đang mở, kéo ngang được.
/// Nội dung trang cuộn bình thường phía trên (CSS `body:has(.bottom-nav)` chừa chỗ ở cuối trang).
#[component]
fn BottomNav() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let apps = expect_context::<AppsContext>();
    let features = expect_context::<FeaturesContext>();
    let path = use_location().pathname;
    let query = use_query_map();
    let open = RwSignal::new(false);
    // Chuyển trang xong thì đóng danh sách
    Effect::new(move |_| {
        path.track();
        open.set(false);
    });

    view! {
        <nav
            class="bottom-nav fixed inset-x-0 bottom-0 z-40 border-t border-[#e4e2dc] bg-white pb-[env(safe-area-inset-bottom)] md:hidden"
            aria-label="Chọn ứng dụng"
        >
            // Lớp trong suốt phủ màn hình: bấm ra ngoài danh sách thì đóng
            {move || open.get().then(|| view! { <div class="fixed inset-0" on:click=move |_| open.set(false)></div> })}
            <div class="relative">
                <Suspense fallback=|| ()>
                    {move || {
                        let p = path.get();
                        let tab = query.get().get("tab");
                        let current = active_section(&p);
                        let admin = is_admin_user(user);
                        let sections = SECTIONS
                            .iter()
                            .enumerate()
                            .filter(|(_, s)| !s.admin_only || admin)
                            .filter(|(_, s)| app_visible(apps, s.app))
                            .filter(|(i, _)| section_has_items(*i, apps, features))
                            .collect::<Vec<_>>();
                        let (label, icon) = match current {
                            Some(i) => (SECTIONS[i].label, SECTIONS[i].icon),
                            None => ("ỨNG DỤNG", IconKind::Apps),
                        };
                        // Mục con của ứng dụng đang mở (QUẢN TRỊ chỉ dành cho quản trị viên)
                        let subs = if current == Some(SETTINGS_SECTION) && !admin { &[][..] } else { sub_items(current) };
                        let tabs = subs
                            .iter()
                            .filter(|it| nav_item_visible(apps, features, it.href))
                            .map(|it| {
                                let cls = if sub_item_active(&p, tab.as_deref(), it) {
                                    "bg-[#e3efee] font-semibold text-[#0b4f52]"
                                } else {
                                    "text-[#4a535d] active:bg-[#f1f6f5]"
                                };
                                view! {
                                    <A
                                        href=it.href
                                        attr:class=format!("flex min-h-10 shrink-0 items-center whitespace-nowrap rounded-full px-3 text-[13px] transition {cls}")
                                    >
                                        {it.label}
                                    </A>
                                }
                            })
                            .collect_view();
                        let has_tabs = !subs.is_empty();
                        view! {
                            {move || open.get().then(|| view! {
                                <div
                                    class="absolute bottom-full left-2 right-2 mb-2 max-h-[70vh] overflow-y-auto rounded-2xl border border-[#e4e2dc] bg-white p-1.5 shadow-[0_10px_40px_rgba(22,32,42,0.15)]"
                                    role="menu"
                                >
                                    {sections
                                        .iter()
                                        .map(|(i, s)| {
                                            // Sao chép sang biến cục bộ: view không được giữ tham chiếu tới `sections`
                                            let (href, label, icon) = (section_href(*i, s.href, apps, features), s.label, s.icon);
                                            let cls = if Some(*i) == current {
                                                "bg-[#e3efee] text-[#0b4f52]"
                                            } else {
                                                "text-[#3b4550] active:bg-[#f1f6f5]"
                                            };
                                            view! {
                                                <A
                                                    href=href
                                                    attr:class=format!("flex items-center gap-3 rounded-xl px-3 py-3 text-sm font-semibold tracking-wide {cls}")
                                                >
                                                    <Icon kind=icon class="size-5" />
                                                    {label}
                                                </A>
                                            }
                                        })
                                        .collect_view()}
                                    <A
                                        href="/apps"
                                        attr:class="mt-1 block rounded-xl border-t border-[#ecebe6] px-3 py-2.5 text-center text-xs text-[#5d6670] active:bg-[#f1f6f5]"
                                    >
                                        "Tất cả ứng dụng"
                                    </A>
                                </div>
                            })}
                            <div class="flex h-14 items-center gap-1 px-2">
                                <button
                                    type="button"
                                    class=if has_tabs {
                                        "flex h-11 shrink-0 items-center gap-1.5 rounded-[10px] border border-[#d5d3cc] bg-[#f6f5f1] px-2.5 text-xs font-bold uppercase tracking-[0.04em] text-[#0b4f52]"
                                    } else {
                                        "flex h-11 flex-1 items-center justify-center gap-2 rounded-[10px] border border-[#d5d3cc] bg-[#f6f5f1] px-3 text-[13px] font-bold uppercase tracking-[0.04em] text-[#0b4f52]"
                                    }
                                    aria-haspopup="menu"
                                    aria-expanded=move || open.get().to_string()
                                    on:click=move |_| open.update(|o| *o = !*o)
                                >
                                    <Icon kind=icon class="size-5" />
                                    <span>{label}</span>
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
