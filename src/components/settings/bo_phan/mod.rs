//! Cài đặt → Bộ phận (Admin): danh sách, thêm/sửa, ngừng/bật lại, xóa bộ phận rỗng. One file per block / dialog.
//! Both Resources live in the panel body; the filter row (which needs departments and accounts) is one `Transition`,
//! the table + phone cards another, each dialog sits in its own `Suspense`.

mod bang;
mod bo_loc;
mod chung;
mod dau_trang;
mod menu;
mod ngung;
mod nut_loc;
mod the_dien_thoai;
mod them_sua;
mod xoa;

use leptos::prelude::*;

use crate::api::departments::{list_departments, DepartmentItem};
use crate::api::settings::list_accounts;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::ui::text_fold::fold;
use bang::BangBoPhan;
use bo_loc::{counts, unassigned, visible, DeptFilter};
use chung::Confirm;
use dau_trang::DauTrangBoPhan;
use ngung::CuaSoNgungBoPhan;
use nut_loc::NutLocBoPhan;
use the_dien_thoai::TheBoPhanDienThoai;
use them_sua::CuaSoBoPhan;
use xoa::CuaSoXoaBoPhan;

#[component]
pub fn DepartmentsPanel() -> impl IntoView {
    let refresh = RwSignal::new(0u32);
    let departments = Resource::new(move || refresh.get(), |_| list_departments());
    // Only used to count the people without a department
    let accounts = Resource::new(move || refresh.get(), |_| list_accounts());
    let text = RwSignal::new(String::new());
    let filter = RwSignal::new(DeptFilter::All);
    let menu_open = RwSignal::new(None::<String>);
    let form = RwSignal::new(None::<Option<DepartmentItem>>); // Some(None) = add
    let confirm = RwSignal::new(None::<(DepartmentItem, Confirm)>);
    // Click outside any "⋯" menu (or scrolling the page) closes the open menu; a click on another "⋯" is inside
    // `[data-menu-root]`, so that button opens its own menu at once.
    Effect::new(move |_| {
        use leptos::wasm_bindgen::JsCast;
        let click = window_event_listener(leptos::ev::click, move |e| {
            if menu_open.get_untracked().is_none() {
                return;
            }
            let inside = e
                .target()
                .and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok())
                .map(|el| el.closest("[data-menu-root]").ok().flatten().is_some())
                .unwrap_or(false);
            if !inside {
                menu_open.set(None);
            }
        });
        let scroll = window_event_listener(leptos::ev::scroll, move |_| {
            if menu_open.get_untracked().is_some() {
                menu_open.set(None);
            }
        });
        // The menu is placed from the button when it opens; a resized window would leave it in the wrong place
        let resize = window_event_listener(leptos::ev::resize, move |_| {
            if menu_open.get_untracked().is_some() {
                menu_open.set(None);
            }
        });
        on_cleanup(move || {
            click.remove();
            scroll.remove();
            resize.remove();
        });
    });
    let bump = Callback::new(move |_: ()| refresh.update(|n| *n += 1));

    let on_create = Callback::new(move |_: ()| form.set(Some(None)));
    let on_edit = Callback::new(move |d: DepartmentItem| form.set(Some(Some(d))));
    let on_toggle = Callback::new(move |d: DepartmentItem| {
        let kind = if d.is_active { Confirm::Stop } else { Confirm::Start };
        confirm.set(Some((d, kind)));
    });
    let on_delete = Callback::new(move |d: DepartmentItem| confirm.set(Some((d, Confirm::Delete))));

    view! {
        // Khối trên cố định khi cuộn (máy tính): tiêu đề, ô tìm, nút lọc.
        <div class="dau-co-dinh">
        <DauTrangBoPhan text=text on_create=on_create />

        <Transition fallback=|| view! { <div class="h-10"></div> }>
            {move || {
                let list = departments.get().and_then(|r| r.ok());
                let people = accounts.get().and_then(|r| r.ok());
                list.map(|list| {
                    let folded = fold(&text.get());
                    let n = people.map(|a| unassigned(&a)).unwrap_or(0);
                    view! { <NutLocBoPhan counts=counts(&list, &folded) filter=filter unassigned=n /> }
                })
            }}
        </Transition>
        </div>

        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || departments.get().map(|r| match r {
                Ok(list) => {
                    let rows = visible(list, &fold(&text.get()), filter.get());
                    let cards = rows
                        .iter()
                        .cloned()
                        .map(|d| view! {
                            <TheBoPhanDienThoai item=d menu_open=menu_open on_edit=on_edit on_toggle=on_toggle on_delete=on_delete />
                        })
                        .collect_view();
                    view! {
                        <div class="hidden md:block">
                            <BangBoPhan list=rows on_edit=on_edit on_toggle=on_toggle on_delete=on_delete />
                        </div>
                        <div class="flex flex-col gap-2 md:hidden">{cards}</div>
                    }
                    .into_any()
                }
                Err(e) => view! { <ErrorNotice title="Không tải được danh sách bộ phận." message=crate::components::ui::err_text(&e) /> }.into_any(),
            })}
        </Transition>

        <Suspense fallback=|| ()>
            {move || form.get().map(|item| view! {
                <CuaSoBoPhan
                    item=item
                    on_close=Callback::new(move |_| form.set(None))
                    on_saved=Callback::new(move |_| { form.set(None); bump.run(()); })
                />
            })}
        </Suspense>
        <Suspense fallback=|| ()>
            {move || confirm.get().map(|(item, kind)| {
                let on_close = Callback::new(move |_| confirm.set(None));
                let on_done = Callback::new(move |_| { confirm.set(None); bump.run(()); });
                match kind {
                    Confirm::Stop => view! { <CuaSoNgungBoPhan item=item active=true on_close=on_close on_done=on_done /> }.into_any(),
                    Confirm::Start => view! { <CuaSoNgungBoPhan item=item active=false on_close=on_close on_done=on_done /> }.into_any(),
                    Confirm::Delete => view! { <CuaSoXoaBoPhan item=item on_close=on_close on_done=on_done /> }.into_any(),
                }
            })}
        </Suspense>
    }
}
