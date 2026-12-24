//! Ảnh của thiết bị ở đầu trang chi tiết: bấm để phóng to; người có quyền Sửa thiết bị thì thêm, đổi, bỏ ảnh.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::equipment::remove_equipment_photo;
use crate::components::anh::{nen, AnhMuc, DaiAnh};
use crate::components::toast::Toasts;

/// Cạnh dài của ảnh lưu (px): đủ nét khi phóng to, nhẹ khi rê chuột ở danh sách.
const CANH: f64 = 1024.0;
const NUT: &str = "cursor-pointer text-xs font-semibold text-ui-accent";

#[component]
pub fn AnhThietBi(code: String, name: String, anh: Option<String>, can_update: bool, on_change: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let dang = RwSignal::new(false);
    let ma = StoredValue::new(code);
    let co = anh.is_some();

    let chon = move |ev: leptos::ev::Event| {
        if dang.get_untracked() {
            return;
        }
        dang.set(true);
        spawn_local(async move {
            let kq = match nen::pick_co(ev, 1, CANH).await {
                Ok(p) if p.is_empty() => None,
                Ok(p) => Some(nen::gui(&format!("/equipment/anh?ma={}", nen::tham_so(&ma.get_value())), &p[0]).await),
                Err(m) => Some(Err(m)),
            };
            let _ = dang.try_set(false);
            match kq {
                Some(Ok(m)) => {
                    toasts.push(true, m);
                    on_change.try_run(());
                }
                Some(Err(m)) => toasts.push(false, m),
                None => {}
            }
        });
    };
    let bo = move |_| {
        if dang.get_untracked() {
            return;
        }
        dang.set(true);
        spawn_local(async move {
            let kq = remove_equipment_photo(ma.get_value()).await;
            let _ = dang.try_set(false);
            match kq {
                Ok(r) => {
                    toasts.push(r.ok, r.message);
                    if r.ok {
                        on_change.try_run(());
                    }
                }
                Err(_) => toasts.push(false, "Không kết nối được máy chủ. Vui lòng thử lại.".to_string()),
            }
        });
    };
    let o_chon = move || view! { <input type="file" accept="image/*" class="hidden" on:change=chon /> };

    (co || can_update).then(|| view! {
        <div class="flex shrink-0 flex-col items-center gap-1" aria-busy=move || dang.get().to_string()>
            {match anh {
                Some(id) => view! {
                    <DaiAnh anh=vec![AnhMuc { url: format!("/equipment/anh/{id}"), ten: name, nhan: None }] co="size-20 md:size-24" />
                    {can_update.then(|| view! {
                        <div class="flex gap-3">
                            <label class=NUT>{move || if dang.get() { "Đang lưu..." } else { "Đổi ảnh" }}{o_chon()}</label>
                            <button type="button" class="text-xs font-semibold text-ui-late-ink" disabled=move || dang.get() on:click=bo>"Bỏ ảnh"</button>
                        </div>
                    })}
                }.into_any(),
                None => view! {
                    <label class="flex size-20 cursor-pointer flex-col items-center justify-center rounded-lg border border-dashed border-ui-line-strong text-xs font-semibold text-ui-accent md:size-24">
                        <span class="text-lg" aria-hidden="true">"📷"</span>
                        {move || if dang.get() { "Đang lưu..." } else { "Thêm ảnh" }}
                        {o_chon()}
                    </label>
                }.into_any(),
            }}
        </div>
    })
}
