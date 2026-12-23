//! Trang `/ho-so/:key`: xem file của một hạng mục (khung xem nhúng trong trang),
//! và `/ho-so/:key/xem/:id`: xem một file TOÀN MÀN HÌNH ("✕ Đóng" về lại `/ho-so/:key`).

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use crate::ho_so::api::*;
use crate::ho_so::logic::kind_class;
use crate::state::{feature_visible, FeaturesContext};
use super::khung::{Protected, err_text};
use super::cho_ghi::DaiChoGhi;
use super::them_file::AddDialog;
use super::chon_thu_muc::ThuMucChon;
use crate::components::trinh_xem::TrinhXem;

/// Đường dẫn trình xem lấy nội dung file: bảng tính lấy JSON (`?bang=1`), loại khác lấy file gốc.
fn view_url(f: &FileEntry) -> String {
    if f.xem == "bang" { format!("/ho-so/tep/{}?bang=1", f.id) } else { format!("/ho-so/tep/{}", f.id) }
}

#[component]
pub fn HoSoViewerPage() -> impl IntoView {
    view! { <Protected><ViewerInner /></Protected> }
}

#[component]
fn ViewerInner() -> impl IntoView {
    let params = use_params_map();
    let detail = Resource::new(
        move || (params.read().get("key").unwrap_or_default(), params.read().get("id").unwrap_or_default()),
        |(k, id)| async move { hoso_item(k).await.map(|d| (d.row.key.clone(), d.files.into_iter().find(|f| f.id == id))) },
    );
    view! {
        <Suspense fallback=|| view! { <p class="hs-loading">"Đang tải file…"</p> }>
            {move || detail.get().map(|r| match r {
                Ok((key, Some(f))) if f.viewable => {
                    view! { <TrinhXem loai=f.xem.clone() url=view_url(&f) ten=f.name.clone() dong=format!("/ho-so/{key}") tai=format!("/ho-so/tep/{}?dl=1", f.id)/> }.into_any()
                }
                Ok((key, _)) => view! {
                    <p class="hs-note err" role="alert">"Không tìm thấy file này trong hạng mục, hoặc định dạng này không xem trong app được."</p>
                    <A href=format!("/ho-so/{key}") attr:class="hs-btn fill">"‹ Quay lại hồ sơ"</A>
                }
                .into_any(),
                Err(e) => view! {
                    <p class="hs-note err" role="alert">{err_text(&e)}</p>
                    <A href="/ho-so" attr:class="hs-btn fill">"‹ Danh sách hồ sơ"</A>
                }
                .into_any(),
            })}
        </Suspense>
    }
}

#[component]
pub fn HoSoItemPage() -> impl IntoView {
    view! { <Protected><ItemInner /></Protected> }
}

#[component]
fn ItemInner() -> impl IntoView {
    let params = use_params_map();
    let version = RwSignal::new(0u32);
    let detail = Resource::new(
        move || (params.read().get("key").unwrap_or_default(), version.get()),
        |(k, _)| async move { hoso_item(k).await },
    );
    let add = RwSignal::new(None::<String>);
    let da_luu = RwSignal::new(0u32);
    view! {
        <DaiChoGhi huong_dan=false moi=da_luu on_xong=Callback::new(move |_| version.update(|n| *n += 1)) />
        <Suspense fallback=|| view! { <p class="hs-loading">"Đang tải hồ sơ…"</p> }>
            {move || detail.get().map(|r| match r {
                Ok(d) => view! { <ItemBody d=d add=add /> }.into_any(),
                Err(e) => view! {
                    <p class="hs-note err" role="alert">{err_text(&e)}</p>
                    <A href="/ho-so" attr:class="hs-btn fill">"‹ Danh sách hồ sơ"</A>
                }
                .into_any(),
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

#[component]
fn ItemBody(d: ItemDetail, add: RwSignal<Option<String>>) -> impl IntoView {
    let features = expect_context::<FeaturesContext>();
    let files = StoredValue::new(d.files.clone());
    let sel = RwSignal::new(d.files.first().map(|f| f.id.clone()));
    let key = d.row.key.clone();
    let can_add = d.can_add;
    let show_add = move || can_add && (feature_visible(features, Some("hoso.add")) || feature_visible(features, Some("hoso.add_new")));
    let r = d.row.clone();
    let current = StoredValue::new(
        move || sel.get().and_then(|id| files.with_value(|fs| fs.iter().find(|f| f.id == id).cloned())),
    );

    let tree = d
        .tree
        .clone()
        .into_iter()
        .map(|k| {
            let count = format!("{} hạng mục", k.items.len());
            let items = k
                .items
                .into_iter()
                .map(|i| {
                    let cls = if i.key == key { "lv2 on" } else { "lv2" };
                    let href = format!("/ho-so/{}", i.key);
                    let dot = format!("hs-dot {}", i.status);
                    let name = i.name;
                    view! {
                        <A href=href attr:class=cls>
                            <i class=dot></i>
                            {name}
                        </A>
                    }
                })
                .collect_view();
            view! {
                <div class="lv1"><span>{k.kind}</span><span class="hs-cnt">{count}</span></div>
                {items}
            }
        })
        .collect_view();

    let file_rows = d
        .files
        .iter()
        .map(|f| {
            let id = f.id.clone();
            let id2 = f.id.clone();
            view! {
                <button type="button" class=move || format!("hs-fr{}", if sel.get().as_deref() == Some(id.as_str()) { " on" } else { "" }) on:click=move |_| sel.set(Some(id2.clone()))>
                    <span>"📄"</span>
                    <span class="nm">{f.name.clone()}</span>
                    {if f.current { view! { <span class="hs-bd">"Hiện hành"</span> }.into_any() } else { view! { <span class="hs-bd o">"Bản cũ"</span> }.into_any() }}
                    <span class="mt">{format!("{} · {}", f.modified, f.size)}</span>
                </button>
            }
        })
        .collect_view();

    let money = if r.price.is_empty() { "—".to_string() } else { format!("{} đ", r.price) };
    let validity = match (r.start.is_empty(), r.end.is_empty()) {
        (_, true) => "chưa có hạn".to_string(),
        (true, false) => format!("đến {}", r.end),
        (false, false) => format!("{} → {}", r.start, r.end),
    };
    let key_for_add = d.row.key.clone();
    let key_for_view = StoredValue::new(d.row.key.clone());

    view! {
        // Hàng tiêu đề: tên hạng mục + tình trạng · ‹ Danh sách hồ sơ · Tải file · Thêm. Điện thoại đổi chỗ bằng CSS (`order`).
        <div class="hs-ihead">
            <div class="hs-ititle">
                <h1>{r.name.clone()}</h1>
                <span class=format!("hs-pill {}", r.status)>{r.label.clone()}</span>
            </div>
            <A href="/ho-so" attr:class="hs-btn hs-iback">"‹ Danh sách hồ sơ"</A>
            <ThuMucChon tree=d.tree.clone() current=d.row.key.clone() />
            <div class="hs-iact">
                {move || current.with_value(|c| c()).map(|f| view! {
                    <a class="hs-btn" rel="external" download="" href=format!("/ho-so/tep/{}?dl=1", f.id)>"Tải file ⬇"</a>
                })}
                {move || show_add().then(|| {
                    let k = key_for_add.clone();
                    view! { <button type="button" class="hs-btn fill" on:click=move |_| add.set(Some(k.clone()))>"+ Thêm file / hồ sơ"</button> }
                })}
            </div>
        </div>
        <div class="hs-two">
            <div class="hs-tree">
                <div class="hs-tt">"Thư mục hồ sơ"</div>
                {tree}
            </div>
            <div>
                <div class="hs-kv">
                    <b>"Loại · mức độ"</b>
                    <span>
                        <span class=format!("hs-ty {}", kind_class(&r.kind))>{r.kind.clone()}</span>
                        " "
                        {(!r.priority.is_empty()).then(|| view! { <span class=format!("hs-pr {}", r.priority_class)>{r.priority.clone()}</span> })}
                    </span>
                    <b>"Hiệu lực"</b><span>{format!("{validity}{}", if r.freq.is_empty() { String::new() } else { format!(" · tần suất {}", r.freq) })}</span>
                    <b>"Đơn giá"</b><span>{money}</span>
                    {(!r.note.is_empty()).then(|| view! { <b>"Ghi chú"</b><span>{r.note.clone()}</span> })}
                    <b>"Thư mục Drive"</b><span>{d.folder_path.clone()}</span>
                </div>
                {d.notice.clone().map(|n| view! { <div class="hs-note warn">{n}</div> })}
                {(!d.files.is_empty()).then(|| view! { <div class="hs-flist">{file_rows}</div> })}
                {move || current.with_value(|c| c()).map(|f| if f.viewable {
                    let href = format!("/ho-so/{}/xem/{}", key_for_view.get_value(), f.id);
                    view! {
                        <div class="hs-vhead">
                            <b>{f.name.clone()}</b>
                            <A href=href attr:class="hs-btn">"Toàn màn hình ⤢"</A>
                        </div>
                        <TrinhXem loai=f.xem.clone() url=view_url(&f) ten=f.name.clone() tai=format!("/ho-so/tep/{}?dl=1", f.id)/>
                    }
                    .into_any()
                } else {
                    view! { <div class="hs-noview">"Định dạng này không xem trực tiếp trong app được (xem được: PDF, ảnh, Word .docx, Excel). Bấm Tải file để mở bằng ứng dụng trên máy."</div> }.into_any()
                })}
            </div>
        </div>
    }
}
