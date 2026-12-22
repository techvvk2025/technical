//! `/ho-so/huong-dan/xem/:id`: mở file hướng dẫn bằng trình xem file của app (toàn màn hình, "✕ Đóng" về danh sách).

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use crate::components::trinh_xem::TrinhXem;
use crate::ho_so::api::*;
use crate::ho_so::giao_dien::khung::{err_text, Protected};

#[component]
pub fn HuongDanXemPage() -> impl IntoView {
    view! { <Protected><Inner /></Protected> }
}

#[component]
fn Inner() -> impl IntoView {
    let params = use_params_map();
    let f = Resource::new(move || params.read().get("id").unwrap_or_default(), hoso_hd_file);
    view! {
        <Suspense fallback=|| view! { <p class="hs-loading">"Đang tải file…"</p> }>
            {move || f.get().map(|r| match r {
                Ok(f) if !f.xem.is_empty() => {
                    let url = if f.xem == "bang" { format!("/ho-so/tep/{}?bang=1", f.id) } else { format!("/ho-so/tep/{}", f.id) };
                    view! { <TrinhXem loai=f.xem.clone() url=url ten=f.name.clone() dong="/ho-so/huong-dan".to_string() tai=format!("/ho-so/tep/{}?dl=1", f.id)/> }.into_any()
                }
                Ok(f) => view! {
                    <div class="hd">
                        <p class="hs-note warn">{format!("File \"{}\" không xem trong app được.", f.name)}</p>
                        <div class="hd-act2" style="justify-content:flex-start">
                            <A href="/ho-so/huong-dan" attr:class="hd-btn">"‹ Hướng dẫn vận hành"</A>
                            <a class="hd-btn fill" rel="external" download="" href=format!("/ho-so/tep/{}?dl=1", f.id)>"Tải file ⬇"</a>
                        </div>
                    </div>
                }
                .into_any(),
                Err(e) => view! {
                    <div class="hd">
                        <p class="hs-note err" role="alert">{err_text(&e)}</p>
                        <A href="/ho-so/huong-dan" attr:class="hd-btn">"‹ Hướng dẫn vận hành"</A>
                    </div>
                }
                .into_any(),
            })}
        </Suspense>
    }
}
