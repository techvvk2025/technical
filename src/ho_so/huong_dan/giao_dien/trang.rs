//! Trang `/ho-so/huong-dan`: hàng tiêu đề (tìm, Thiết bị, + Thêm hướng dẫn), nút lọc theo Nhóm thiết bị, bảng / thẻ.

use leptos::prelude::*;
use leptos_router::components::A;
use crate::ho_so::api::*;
use crate::ho_so::giao_dien::cho_ghi::DaiChoGhi;
use crate::ho_so::giao_dien::khung::{err_text, Protected};
use crate::ho_so::huong_dan::logic::{filter, OTHER};
use crate::state::{feature_visible, FeaturesContext};
use super::hang::row_view;
use super::them::{Mo, ThemHuongDan};

/// Bảng màu của nút nhóm (nhóm lấy từ Danh sách thiết bị nên tô xoay vòng theo thứ tự).
const TONES: usize = 6;

#[component]
pub fn HuongDanPage() -> impl IntoView {
    view! { <Protected><Inner /></Protected> }
}

#[component]
fn Inner() -> impl IntoView {
    let version = RwSignal::new(0u32);
    let list = Resource::new(move || version.get(), |_| hoso_hd_list());
    let open = RwSignal::new(None::<Mo>);
    let da_luu = RwSignal::new(0u32);
    view! {
        <div class="hd">
            <DaiChoGhi huong_dan=true moi=da_luu on_xong=Callback::new(move |_| version.update(|n| *n += 1)) />
            <Suspense fallback=|| view! { <h1 class="hd-h1">"Hướng dẫn vận hành"</h1><p class="hs-loading">"Đang tải…"</p> }>
                {move || list.get().map(|r| match r {
                    Ok(v) => view! { <Body v=v open=open /> }.into_any(),
                    Err(e) => view! { <h1 class="hd-h1">"Hướng dẫn vận hành"</h1><p class="hs-note err" role="alert">{err_text(&e)}</p> }.into_any(),
                })}
            </Suspense>
            {move || open.get().map(|m| view! {
                <ThemHuongDan
                    mo=m
                    on_close=Callback::new(move |_| open.set(None))
                    on_saved=Callback::new(move |_| da_luu.update(|n| *n += 1))
                />
            })}
        </div>
    }
}

#[component]
fn Body(v: HdView, open: RwSignal<Option<Mo>>) -> impl IntoView {
    let features = expect_context::<FeaturesContext>();
    let can_add = v.can_add;
    let show_add = move || can_add && feature_visible(features, Some("hoso.guide_add"));
    let group = RwSignal::new(String::new());
    let device = RwSignal::new(String::new());
    let q = RwSignal::new(String::new());
    let rows = StoredValue::new(v.rows.clone());
    let total = v.rows.len();

    let head = view! {
        <div class="hd-head">
            <h1 class="hd-h1">"Hướng dẫn vận hành"</h1>
            <input
                class="hd-in hd-q"
                type="search"
                placeholder="Tìm theo tên hướng dẫn…"
                prop:value=move || q.get()
                on:input=move |ev| q.set(event_target_value(&ev))
            />
            <select class="hd-in hd-dev" aria-label="Thiết bị" on:change=move |ev| device.set(event_target_value(&ev))>
                <option value="">"Tất cả thiết bị"</option>
                {v.devices.iter().map(|(c, l)| view! { <option value=c.clone()>{l.clone()}</option> }).collect_view()}
            </select>
            {move || show_add().then(|| view! {
                <button type="button" class="hd-add" on:click=move |_| open.set(Some(Mo::Moi))>
                    <span class="hd-wide">"+ Thêm hướng dẫn"</span>
                    <span class="hd-narrow">"+ Thêm"</span>
                </button>
            })}
        </div>
    };

    if !v.configured {
        return view! {
            {head}
            <div class="hs-note info">
                "Chưa khai báo nguồn dữ liệu cho Hồ sơ. Admin vào "
                <A href="/settings?tab=sources">"Cài đặt → Nguồn dữ liệu → Hồ sơ kỹ thuật"</A>
                "."
            </div>
        }
        .into_any();
    }
    if let Some(p) = v.problem.clone() {
        return view! { {head}<p class="hs-note err" role="alert">{p}</p> }.into_any();
    }

    let chip = move |label: String, key: String, n: usize, tone: String| {
        let k2 = key.clone();
        let k3 = key.clone();
        view! {
            <button
                type="button"
                class=move || format!("hd-g {tone}{}", if group.get() == k2 { " on" } else { "" })
                aria-pressed=move || if group.get() == k3 { "true" } else { "false" }
                on:click=move |_| group.set(key.clone())
            >
                <span>{label}</span>
                <b>{n}</b>
            </button>
        }
    };
    let mut chips: Vec<AnyView> =
        v.groups.iter().enumerate().map(|(i, (g, n))| chip(g.clone(), g.clone(), *n, format!("t{}", i % TONES)).into_any()).collect();
    if v.other > 0 {
        chips.push(chip("Khác".into(), OTHER.into(), v.other, "tx".into()).into_any());
    }
    chips.push(chip("Tất cả".into(), String::new(), total, "all".into()).into_any());

    view! {
        {head}
        <div class="hd-groups" role="group" aria-label="Lọc theo nhóm">{chips}</div>
        <div class="hd-list">
            <div class="hd-cols">
                <span>"STT"</span><span>"Tên hướng dẫn"</span><span>"Nhóm"</span><span>"Thiết bị"</span><span>"Phiên bản"</span><span>"Cập nhật"</span><span></span>
            </div>
            {move || {
                let (g, d, s) = (group.get(), device.get(), q.get());
                let add = show_add();
                rows.with_value(|rs| {
                    let shown = filter(rs, &g, &d, &s);
                    if shown.is_empty() {
                        view! { <p class="hs-empty">"Không có hướng dẫn nào khớp bộ lọc."</p> }.into_any()
                    } else {
                        // STT 1, 2, 3… theo danh sách đang hiển thị
                        shown.into_iter().enumerate().map(|(i, r)| row_view(i + 1, r.clone(), add, open)).collect_view().into_any()
                    }
                })
            }}
        </div>
    }
    .into_any()
}
