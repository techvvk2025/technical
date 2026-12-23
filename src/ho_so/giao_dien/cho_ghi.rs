//! Dải "Đang đưa lên Google": các file đã bấm Lưu nhưng bộ lập lịch chưa ghi xong lên Drive / Sheet. Tự hỏi lại mỗi 4 giây
//! khi còn file đang chờ; xong thì danh sách bên dưới tự đọc lại.

use leptos::prelude::*;
use leptos::task::spawn_local;
use crate::ho_so::api::*;

const HOI_LAI: std::time::Duration = std::time::Duration::from_secs(4);

/// `moi`: số tăng mỗi khi vừa lưu một form. `on_xong`: có file vừa lên Google xong.
#[component]
pub fn DaiChoGhi(huong_dan: bool, #[prop(into)] moi: Signal<u32>, on_xong: Callback<()>) -> impl IntoView {
    let hoi = RwSignal::new(0u32);
    let data = Resource::new(move || (moi.get(), hoi.get()), move |_| hoso_cho_ghi(huong_dan));
    let dang_co = StoredValue::new(Vec::<String>::new());
    let busy = RwSignal::new(false);
    Effect::new(move |_| {
        let Some(Ok(ds)) = data.get() else { return };
        let co: Vec<String> = ds.iter().map(|d| d.id.clone()).collect();
        let xong = dang_co.with_value(|cu| cu.iter().any(|id| !co.contains(id)));
        dang_co.set_value(co);
        if xong {
            on_xong.run(());
        }
        if ds.iter().any(|d| !d.dung) {
            set_timeout(move || { let _ = hoi.try_update(|n| *n += 1); }, HOI_LAI);
        }
    });
    let lam = move |id: String, bo: bool| {
        busy.set(true);
        spawn_local(async move {
            let _ = hoso_cho_ghi_xu_ly(id, bo).await;
            let _ = busy.try_set(false);
            let _ = hoi.try_update(|n| *n += 1);
        });
    };
    view! {
        <Transition fallback=|| ()>
            {move || data.get().and_then(|r| r.ok()).filter(|d| !d.is_empty()).map(|ds| view! {
                <div class="hs-cho" role="status">
                    {ds.into_iter().map(|d| {
                        let hong = !d.loi.is_empty();
                        let (id1, id2) = (d.id.clone(), d.id.clone());
                        view! {
                            <div class=if hong { "hs-note err" } else { "hs-note info" }>
                                <b>{d.ten.clone()}</b>" · "{d.ten_file.clone()}
                                {if hong {
                                    format!(": chưa đưa lên Google được. {} {}", d.loi, if d.dung { "Bấm Thử lại sau khi sửa." } else { "App tự thử lại." })
                                } else {
                                    ": đã lưu, đang đưa lên Google Drive và Sheet…".to_string()
                                }}
                                {(hong && d.xu_ly_duoc).then(|| view! {
                                    <span class="hs-cho-nut">
                                        <button type="button" class="hs-btn" disabled=move || busy.get() on:click=move |_| lam(id1.clone(), false)>"Thử lại"</button>
                                        <button type="button" class="hs-btn" disabled=move || busy.get() on:click=move |_| lam(id2.clone(), true)>"Bỏ"</button>
                                    </span>
                                })}
                            </div>
                        }
                    }).collect_view()}
                </div>
            })}
        </Transition>
    }
}
