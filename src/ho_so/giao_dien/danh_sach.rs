//! Trang `/ho-so`: danh sách hạng mục theo hạn.

use leptos::prelude::*;
use leptos_router::components::A;
use crate::ho_so::api::*;
use crate::components::ui::ExportButtons;
use crate::state::{feature_visible, FeaturesContext};
use super::khung::{Protected, err_text};
use super::hang::row_view;
use super::cho_ghi::DaiChoGhi;
use super::them_file::AddDialog;

#[component]
pub fn HoSoListPage() -> impl IntoView {
    view! { <Protected><ListInner /></Protected> }
}

#[component]
fn ListInner() -> impl IntoView {
    let version = RwSignal::new(0u32);
    let list = Resource::new(move || version.get(), |_| hoso_list());
    // Some(khóa) = đang mở cửa sổ thêm file (khóa rỗng = chưa chọn hạng mục)
    let add = RwSignal::new(None::<String>);
    let da_luu = RwSignal::new(0u32);
    view! {
        <DaiChoGhi huong_dan=false moi=da_luu on_xong=Callback::new(move |_| version.update(|n| *n += 1)) />
        <Suspense fallback=|| view! { {plain_head()} <p class="hs-loading">"Đang tải danh sách…"</p> }>
            {move || list.get().map(|r| match r {
                Ok(v) => view! { <ListBody v=v add=add /> }.into_any(),
                Err(e) => view! { {plain_head()} <p class="hs-note err" role="alert">{err_text(&e)}</p> }.into_any(),
            })}
        </Suspense>
        {move || add.get().map(|k| view! {
            <AddDialog
                init=k
                on_close=Callback::new(move |_| add.set(None))
                on_saved=Callback::new(move |_| da_luu.update(|n| *n += 1))
            />
        })}
    }
}

/// Hàng tiêu đề khi chưa có danh sách (đang tải, lỗi, chưa khai báo nguồn).
fn plain_head() -> impl IntoView {
    view! { <div class="hs-head"><h1>"Danh sách hồ sơ"</h1></div> }
}

#[component]
fn ListBody(v: ListView, add: RwSignal<Option<String>>) -> impl IntoView {
    let features = expect_context::<FeaturesContext>();
    if !v.configured {
        return view! {
            {plain_head()}
            <div class="hs-note info">
                "Chưa khai báo nguồn dữ liệu cho Hồ sơ kỹ thuật. Admin vào "
                <A href="/settings?tab=sources">"Cài đặt → Nguồn dữ liệu → Hồ sơ kỹ thuật"</A>
                " để nhập link Google Sheet và thư mục Drive."
            </div>
        }
        .into_any();
    }
    if let Some(p) = v.problem.clone() {
        return view! { {plain_head()} <p class="hs-note err" role="alert">{p}</p> }.into_any();
    }
    let filter = RwSignal::new("all".to_string());
    let kind = RwSignal::new(String::new());
    let q = RwSignal::new(String::new());
    let rows = StoredValue::new(v.rows.clone());
    let can_add = v.can_add;
    let c = v.counts.clone();
    let soon_days = v.soon_days;
    let kinds = v.kinds.clone();

    let shown = move || {
        let f = filter.get();
        let k = kind.get();
        let needle = q.get();
        rows.with_value(|rs| {
            rs.iter()
                .filter(|r| r.matches(&f, &k, &needle))
                .cloned()
                .collect::<Vec<_>>()
        })
    };

    let sum = move |label: String, n: usize, key: &'static str, cls: &'static str| {
        view! {
            <button
                type="button"
                class=move || format!("hs-sumbtn {cls}{}", if filter.get() == key { " on" } else { "" })
                on:click=move |_| filter.set(key.to_string())
            >
                <small>{label}</small>
                {n}
            </button>
        }
    };
    // "+ File" ở từng dòng là gia hạn; nút trên đầu trang mở cửa sổ có tab của quyền nào thì hiện tab đó
    let renew = move || can_add && feature_visible(features, Some("hoso.add"));
    let show_add = move || renew() || (can_add && feature_visible(features, Some("hoso.add_new")));
    let can_view = move || feature_visible(features, Some("hoso.detail"));
    let export = Signal::derive(move || export_query(&filter.get(), &kind.get(), &q.get()));

    view! {
        <div class="hs-head">
            <h1>"Danh sách hồ sơ"</h1>
            <input
                class="hs-in"
                type="search"
                aria-label="Tìm hồ sơ"
                placeholder="Tìm theo tên hồ sơ…"
                prop:value=move || q.get()
                on:input=move |ev| q.set(event_target_value(&ev))
            />
            <select class="hs-sel" aria-label="Loại hồ sơ" on:change=move |ev| kind.set(event_target_value(&ev))>
                <option value="">"Loại hồ sơ: Tất cả"</option>
                {kinds.into_iter().map(|k| view! { <option value=k.clone()>{k.clone()}</option> }).collect_view()}
            </select>
            <div class="hs-xuat"><ExportButtons query=export feature="hoso.export" path="/ho-so/xuat" /></div>
            {move || show_add().then(|| view! {
                <button type="button" class="hs-btn fill" on:click=move |_| add.set(Some(String::new()))>
                    "+ Thêm file / hồ sơ"
                </button>
            })}
        </div>
        <div class="hs-sum">
            {sum("Đã hết hạn".to_string(), c.expired, "r", "r")}
            {sum(format!("Sắp hết hạn (≤ {soon_days} ngày)"), c.soon, "a", "a")}
            {sum("Còn hiệu lực".to_string(), c.valid, "g", "g")}
            {sum("Chưa có hạn".to_string(), c.no_date, "n", "t")}
            {sum("Tổng hồ sơ".to_string(), c.total, "all", "t")}
        </div>
        <div class="hs-list">
            <div class="hs-cols">
                <span>"STT"</span><span>"Danh mục"</span><span>"Loại"</span><span>"Tần suất"</span><span>"Hiệu lực đến"</span><span>"Tình trạng"</span><span></span>
            </div>
            {move || {
                let items = shown();
                if items.is_empty() {
                    view! { <p class="hs-empty">"Không có hồ sơ nào khớp bộ lọc."</p> }.into_any()
                } else {
                    // STT đánh 1, 2, 3… theo danh sách đang hiển thị (đổi bộ lọc thì đánh lại), không lấy STT của Sheet
                    items.into_iter().enumerate().map(|(i, r)| row_view(i + 1, r, can_view(), renew(), add)).collect_view().into_any()
                }
            }}
        </div>
    }
    .into_any()
}
