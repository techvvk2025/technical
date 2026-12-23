//! Hàng nút ứng dụng ở đầu tab Nguồn dữ liệu: mỗi nút có chấm màu (đỏ lỗi · vàng chú ý · xanh ổn · xám đang tải/không đọc được).

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use crate::api::google_keys::GoogleKeyItem;
use crate::api::sheet_sources::SheetSourceItem;
use crate::ho_so::api::SettingsView as HoSoSettings;
use crate::sua_chua::api::SettingsView as SuaChuaSettings;
use super::chung::{AppTab, Dot, dot_for_hoso, dot_for_keys, dot_for_mr, dot_for_sheets, keys_dot_title};

type Loaded<T> = Resource<Result<T, ServerFnError>>;

const BT_KINDS: [&str; 3] = ["equipment", "maintenance_log", "repair_log"];

fn dot_view(dot: Option<Dot>, title: Option<&'static str>) -> impl IntoView {
    let (class, label) = match dot {
        Some(d) => (d.class(), title.unwrap_or(d.word())),
        None => ("bg-slate-400", "chưa rõ"),
    };
    view! { <span class=format!("size-2 shrink-0 rounded-full {class}") title=label aria-label=label data-dot=label></span> }
}

#[component]
pub(super) fn HangNutApp(
    current: Signal<AppTab>,
    list: Loaded<Vec<SheetSourceItem>>,
    mr: Loaded<SuaChuaSettings>,
    hoso: Loaded<HoSoSettings>,
    keys: Loaded<Vec<GoogleKeyItem>>,
    /// Admin gốc? Nút Cài đặt chỉ hiện cho admin gốc.
    root: Loaded<bool>,
) -> impl IntoView {
    let navigate = use_navigate();
    let buttons = AppTab::ALL
        .into_iter()
        .map(|tab| {
            // Chấm nằm trong Suspense riêng: máy chủ đợi dữ liệu rồi mới vẽ, trình duyệt hydrate khớp
            let dot = move || {
                view! {
                    <Suspense fallback=|| dot_view(None, None)>
                        {move || Suspend::new(async move {
                            let mut title = None;
                            let d = match tab {
                                AppTab::BaoTri => list.await.ok().map(|i| dot_for_sheets(&i, &BT_KINDS, Some("equipment"))),
                                AppTab::LichTiec => list.await.ok().map(|i| dot_for_sheets(&i, &["banquet"], Some("banquet"))),
                                // Chưa khai nguồn nào thì vàng (thiếu nguồn Điện)
                                AppTab::NangLuong => list.await.ok().map(|i| dot_for_sheets(&i, &crate::nang_luong::cot::KINDS, Some("energy_dien"))),
                                AppTab::DuLieuChung => list.await.ok().map(|i| dot_for_sheets(&i, &[crate::api::du_lieu_chung::KIND], None)),
                                AppTab::Mr => mr.await.ok().map(|s| dot_for_mr(&s)),
                                AppTab::HoSo => hoso.await.ok().map(|s| dot_for_hoso(&s)),
                                AppTab::CaiDat => {
                                    let r = keys.await;
                                    title = keys_dot_title(&r);
                                    dot_for_keys(&r)
                                }
                            };
                            dot_view(d, title)
                        })}
                    </Suspense>
                }
            };
            let class = move || {
                let base = "inline-flex h-10 items-center gap-2 rounded-xl border px-4 text-sm font-medium transition";
                if current.get() == tab {
                    format!("{base} border-cyan-400 bg-cyan-400 text-slate-950")
                } else {
                    format!("{base} border-white/10 text-slate-200 hover:bg-white/5 hover:text-white")
                }
            };
            let href = format!("/settings?tab=sources&o={}", tab.key());
            let navigate = navigate.clone();
            let link = move || {
                let target = href.clone();
                let navigate = navigate.clone();
                view! {
                    <a
                        href=href.clone()
                        class=class
                        data-app=tab.key()
                        aria-current=move || (current.get() == tab).then_some("page")
                        on:click=move |ev| {
                            // Bấm thường: chuyển trang trong ứng dụng (giữ Back/F5); Ctrl/Cmd/chuột giữa vẫn mở tab mới như link
                            if ev.button() == 0 && !(ev.ctrl_key() || ev.meta_key() || ev.shift_key() || ev.alt_key()) {
                                ev.prevent_default();
                                navigate(&target, Default::default());
                            }
                        }
                    >
                        {dot}
                        {tab.label()}
                    </a>
                }
            };
            if tab == AppTab::CaiDat {
                // Chỉ admin gốc thấy nút Cài đặt
                view! {
                    <Suspense fallback=|| ()>
                        {move || {
                            let link = link.clone();
                            Suspend::new(async move { root.await.unwrap_or(false).then(link) })
                        }}
                    </Suspense>
                }
                .into_any()
            } else {
                link().into_any()
            }
        })
        .collect_view();
    view! {
        <nav class="mb-5 flex flex-wrap gap-2" aria-label="Ứng dụng" data-testid="hang-nut-app">{buttons}</nav>
    }
}
