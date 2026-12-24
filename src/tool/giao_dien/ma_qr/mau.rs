//! Danh sách mẫu QR.

use leptos::prelude::*;

use super::*;
use crate::components::format::fmt_int;
use crate::components::ui::{Dialog, DialogActions};

#[component]
pub(super) fn CacMau(ds: Vec<MauDong>, moi: RwSignal<u32>) -> impl IntoView {
    let xoa = RwSignal::new(None::<(String, String)>);
    let trong = ds.is_empty();
    view! {
        {trong.then(|| view! { <p class="m-0 rounded-xl border border-dashed border-ui-line-strong bg-ui-surface p-6 text-center text-sm text-ui-muted">"Chưa có mẫu nào."</p> })}
        <div class="grid grid-cols-1 gap-3 lg:grid-cols-2 2xl:grid-cols-3">
            {ds.into_iter().map(|m| {
                let (id, ten) = (m.id.clone(), m.ten.clone());
                view! {
                    <section class=format!("{KHUNG} the-noi justify-between") data-testid="the-mau">
                        <div class="flex flex-col gap-1.5">
                            <div class="flex items-start justify-between gap-2">
                                <h2 class=format!("{H2} min-w-0 break-words")>{m.ten.clone()}</h2>
                                <span class=format!("{NHAN} {XANH} shrink-0")>{format!("{} mã", fmt_int(m.so_ma))}</span>
                            </div>
                            <p class="m-0 break-words text-[0.8125rem] text-ui-ink-2">{format!("{} · {}", m.loai, m.nguon)}</p>
                            <div class="flex flex-wrap gap-1.5">{m.form.iter().map(|f| view! { <span class=format!("{NHAN} {XAM}")>{f.clone()}</span> }).collect_view()}</div>
                            <p class="m-0 text-xs text-ui-muted">{format!("Bản {} · {} · {}", m.ban, m.nguoi, m.luc)}</p>
                        </div>
                        <div class="flex flex-wrap items-center gap-1.5 pt-1">
                            <a class=format!("{NUT_CHINH} {NUT_LINK}") href=href(&[("mau", &m.id)])>"Danh sách mã"</a>
                            <TheoQuyen feature=SUA>
                                <a class=format!("{NUT_PHU} {NUT_LINK}") href=href(&[("sua", &id)])>"Sửa"</a>
                                <button type="button" class=NUT_PHU on:click={ let k = (id.clone(), ten.clone()); move |_| xoa.set(Some(k.clone())) }>"Xóa"</button>
                            </TheoQuyen>
                        </div>
                    </section>
                }
            }).collect_view()}
        </div>
        {move || xoa.get().map(|(id, ten)| view! { <HoiXoa id=id ten=ten dong=Callback::new(move |_| xoa.set(None)) moi=moi /> })}
    }
}

#[component]
fn HoiXoa(id: String, ten: String, dong: Callback<()>, moi: RwSignal<u32>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let xoa = Action::new(move |_: &()| {
        let id = id.clone();
        async move {
            match tool_qr_xoa(id).await {
                Ok(k) => toasts.push(k.ok, k.message),
                Err(e) => toasts.push(false, err_text(&e)),
            }
            dong.run(());
            moi.update(|m| *m += 1);
        }
    });
    view! {
        <Dialog title="Xóa mẫu QR?" narrow=true on_close=dong>
            <div class="flex flex-col gap-3 px-5 pb-5 pt-4">
                <p class="m-0 text-sm">{format!("Mã QR đã in từ mẫu “{ten}” sẽ không mở được form nữa, cho tới khi khôi phục mẫu trong Lịch sử mã đã tạo.")}</p>
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| dong.run(())>"Đóng"</button>
                    <button type="button" class=NUT_CHINH data-testid="dong-y-xoa" disabled=move || xoa.pending().get() on:click=move |_| { xoa.dispatch(()); }>"Xóa mẫu"</button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
