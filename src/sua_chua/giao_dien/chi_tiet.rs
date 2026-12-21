//! Cửa sổ "Chi tiết" phiếu sửa chữa.

use leptos::prelude::*;
use crate::sua_chua::api::*;
use crate::sua_chua::logic;
use crate::components::equipment_table::ErrorNotice;
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use super::chung::{DANGER_BTN, FIELD, FOOTER, GHOST_BTN, LABEL, PRIMARY_BTN, dash, priority_pill, run_action, status_pill};
use super::anh::{PhotoAdd, PhotoStrip};
use super::ket_qua::ResultModal;

#[component]
pub(super) fn DetailModal(id: String, on_close: Callback<()>, on_changed: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let refresh = RwSignal::new(0u32);
    let data = Resource::new({ let id = id.clone(); move || (id.clone(), refresh.get()) }, |(id, _)| suachua_detail(id));
    let busy = RwSignal::new(false);
    let note = RwSignal::new(String::new());
    let result_open = RwSignal::new(false);
    let after = Callback::new(move |_: ()| {
        note.set(String::new());
        refresh.update(|n| *n += 1);
        on_changed.run(());
    });

    view! {
        <Modal title="Chi tiết yêu cầu sửa chữa" on_close=on_close wide=true>
            <Suspense fallback=|| view! { <p class="text-sm text-slate-400">"Đang tải…"</p> }>
                {move || data.get().map(|r| match r {
                    Err(e) => view! { <ErrorNotice message=e.to_string() /> }.into_any(),
                    Ok(None) => view! { <p class="text-sm text-slate-300">"Không tìm thấy yêu cầu (có thể bạn không có quyền xem)."</p> }.into_any(),
                    Ok(Some(d)) => {
                        let rid = d.item.id.clone();
                        let a = d.allowed;
                        let any_note_action = a.confirm || a.release || a.note || a.scrap_decide;
                        let req_photos: Vec<PhotoItem> = d.photos.iter().filter(|p| p.stage == "REQUEST").cloned().collect();
                        let res_photos: Vec<PhotoItem> = d.photos.iter().filter(|p| p.stage == "RESULT").cloned().collect();
                        let n_req = req_photos.len();
                        let n_res = res_photos.len();
                        let it = d.item.clone();
                        let d_for_result = d.clone();
                        let act = Callback::new(move |kind: &'static str| {
                            let rid = rid.clone();
                            let text = note.get_untracked();
                            match kind {
                                "confirm" => run_action(toasts, busy, suachua_confirm(rid, "ACCEPTED".into(), text), after),
                                "need" => run_action(toasts, busy, suachua_confirm(rid, "NEED_INFO".into(), text), after),
                                "reject" => run_action(toasts, busy, suachua_confirm(rid, "REJECTED".into(), text), after),
                                "claim" => run_action(toasts, busy, suachua_claim(rid), after),
                                "release" => run_action(toasts, busy, suachua_release(rid, text), after),
                                "note" => run_action(toasts, busy, suachua_note(rid, text), after),
                                "scrap_ok" => run_action(toasts, busy, suachua_scrap_decide(rid, true, text), after),
                                _ => run_action(toasts, busy, suachua_scrap_decide(rid, false, text), after),
                            }
                        });
                        view! {
                            <div class="space-y-4">
                                <div class="flex flex-wrap items-center gap-2">
                                    <span class=priority_pill(&it.priority)>{logic::priority_label(&it.priority)}</span>
                                    <span class="font-mono text-sm text-slate-300">{it.code.clone()}</span>
                                    <span class=status_pill(&it.status, it.confirm_status.as_deref())>{logic::status_label(&it.status, it.confirm_status.as_deref())}</span>
                                </div>
                                <h3 class="text-lg font-semibold text-white">{it.target.clone()}</h3>
                                <dl class="grid gap-x-6 gap-y-2 text-sm sm:grid-cols-2">
                                    <div><dt class="text-xs text-slate-500">"Hạng mục"</dt><dd class="text-slate-200">{dash(&it.category)}</dd></div>
                                    <div><dt class="text-xs text-slate-500">"Vị trí"</dt><dd class="text-slate-200">{dash(&it.location)}</dd></div>
                                    <div><dt class="text-xs text-slate-500">"Số lượng"</dt><dd class="text-slate-200">{format!("{} {}", it.quantity, it.unit)}</dd></div>
                                    <div><dt class="text-xs text-slate-500">"Bộ phận · người yêu cầu"</dt><dd class="text-slate-200">{format!("{} · {}", dash(&it.department), dash(&it.requester))}</dd></div>
                                    <div><dt class="text-xs text-slate-500">"Báo lúc"</dt><dd class="text-slate-200">{it.reported_at.clone()}</dd></div>
                                    <div><dt class="text-xs text-slate-500">"Người nhận sửa"</dt><dd class="text-slate-200">{match (&it.claimer, &it.claimed_at) { (Some(c), Some(t)) => format!("{c} · {t}"), _ => "—".to_string() }}</dd></div>
                                    {it.closed_at.clone().map(|t| view! { <div><dt class="text-xs text-slate-500">"Kết thúc lúc"</dt><dd class="text-slate-200">{t}</dd></div> })}
                                </dl>
                                {d.device.clone().map(|dv| view! {
                                    <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3 text-sm">
                                        <p class="text-xs text-slate-500">"Thiết bị trong danh sách"</p>
                                        <p class="text-slate-200"><b>{dv.code.clone()}</b>" · "{dv.name.clone()}" · "{dv.group_name.clone()}{dv.out_of_service.then(|| " · NGƯNG SỬ DỤNG")}</p>
                                        <p class="text-xs text-slate-400">"Bảo trì gần nhất: "{dash(dv.last_maintenance.as_deref().unwrap_or(""))}" · Sửa chữa gần nhất: "{dash(dv.last_repair.as_deref().unwrap_or(""))}</p>
                                        <a class="mt-1 inline-block text-xs text-cyan-300 underline" href=format!("/sua-chua?thiet-bi={}", dv.id)>"Lịch sử sửa chữa của thiết bị này"</a>
                                    </div>
                                })}
                                <div>
                                    <p class="text-xs text-slate-500">"Mô tả tình trạng"</p>
                                    <p class="whitespace-pre-wrap text-sm text-slate-200">{it.description.clone()}</p>
                                </div>
                                {(!req_photos.is_empty()).then(|| view! { <div><p class="mb-1 text-xs text-slate-500">"Hình ảnh tình trạng"</p><PhotoStrip photos=req_photos /></div> })}
                                {d.legacy_links.clone().map(|l| view! { <div><p class="text-xs text-slate-500">"Liên kết ảnh trong Sheet cũ"</p><p class="break-all text-xs text-slate-300">{l}</p></div> })}
                                {d.confirm_note.clone().map(|n| view! { <div><p class="text-xs text-slate-500">"Ghi chú của kỹ thuật khi xác nhận"</p><p class="whitespace-pre-wrap text-sm text-amber-100">{n}</p></div> })}

                                {(d.reason.is_some() || !d.parts.is_empty() || !res_photos.is_empty()).then(|| view! {
                                    <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3 text-sm">
                                        <p class="text-xs text-slate-500">"Kết quả / phản hồi của kỹ thuật"</p>
                                        {d.reason.clone().map(|r| view! { <p class="whitespace-pre-wrap text-slate-200">{r}</p> })}
                                        {(!d.parts.is_empty()).then(|| view! {
                                            <ul class="mt-1 list-disc pl-5 text-slate-200">
                                                {d.parts.iter().map(|p| view! { <li>{format!("{} × {} ({})", p.name, p.quantity, if p.kind == "THIET_BI" { "thiết bị" } else { "vật tư" })}</li> }).collect_view()}
                                            </ul>
                                            <p class="text-xs text-slate-400">"Dự kiến có: "{dash(d.parts_eta.as_deref().unwrap_or(""))}</p>
                                        })}
                                        {(!res_photos.is_empty()).then(|| view! { <div class="mt-2"><PhotoStrip photos=res_photos /></div> })}
                                    </div>
                                })}

                                <div class="flex flex-wrap gap-2">
                                    {a.attach_request.then(|| view! { <PhotoAdd repair_id=it.id.clone() stage="REQUEST" label="+ Thêm ảnh tình trạng" room=logic::MAX_PHOTOS_PER_STAGE.saturating_sub(n_req) on_done=after /> })}
                                    {a.attach_result.then(|| view! { <PhotoAdd repair_id=it.id.clone() stage="RESULT" label="+ Thêm ảnh kết quả" room=logic::MAX_PHOTOS_PER_STAGE.saturating_sub(n_res) on_done=after /> })}
                                </div>

                                <div>
                                    <p class="mb-1 text-xs text-slate-500">"Dòng thời gian"</p>
                                    <ol class="space-y-1.5 border-l border-white/10 pl-3">
                                        {d.events.iter().map(|e| view! {
                                            <li class="text-sm">
                                                <span class="text-slate-500">{e.at.clone()}</span>" · "<b class="text-slate-200">{event_label(&e.kind)}</b>" · "<span class="text-slate-400">{e.user.clone()}</span>
                                                {e.note.clone().map(|n| view! { <p class="whitespace-pre-wrap text-slate-300">{n}</p> })}
                                            </li>
                                        }).collect_view()}
                                    </ol>
                                </div>

                                {any_note_action.then(|| view! {
                                    <div class="space-y-2 rounded-xl border border-white/10 bg-slate-950/40 p-3">
                                        <label class=LABEL>{"Ghi chú / lý do (bắt buộc khi “Cần bổ sung”, “Từ chối”, “Từ chối hủy” và “Lưu ghi chú”)"}</label>
                                        <textarea class=format!("{FIELD} min-h-20") maxlength="1000" prop:value=move || note.get() on:input=move |ev| note.set(event_target_value(&ev))></textarea>
                                        <div class="flex flex-wrap gap-2">
                                            {a.confirm.then(|| view! {
                                                <button type="button" class=PRIMARY_BTN disabled=move || busy.get() on:click=move |_| act.run("confirm")>"Xác nhận thông tin"</button>
                                                <button type="button" class=GHOST_BTN disabled=move || busy.get() on:click=move |_| act.run("need")>"Cần bổ sung"</button>
                                                <button type="button" class=DANGER_BTN disabled=move || busy.get() on:click=move |_| act.run("reject")>"Từ chối"</button>
                                            })}
                                            {a.scrap_decide.then(|| view! {
                                                <button type="button" class=PRIMARY_BTN disabled=move || busy.get() on:click=move |_| act.run("scrap_ok")>"Duyệt hủy thiết bị"</button>
                                                <button type="button" class=DANGER_BTN disabled=move || busy.get() on:click=move |_| act.run("scrap_no")>"Từ chối hủy"</button>
                                            })}
                                            {a.note.then(|| view! { <button type="button" class=GHOST_BTN disabled=move || busy.get() || note.with(|n| n.trim().is_empty()) on:click=move |_| act.run("note")>"Lưu ghi chú"</button> })}
                                            {a.release.then(|| view! { <button type="button" class=GHOST_BTN disabled=move || busy.get() on:click=move |_| act.run("release")>"Trả lại hàng đợi"</button> })}
                                        </div>
                                    </div>
                                })}
                                <div class=FOOTER>
                                    {a.claim.then(|| view! { <button type="button" class=PRIMARY_BTN disabled=move || busy.get() on:click=move |_| act.run("claim")>"Nhận sửa"</button> })}
                                    {a.result.then(|| view! { <button type="button" class=PRIMARY_BTN on:click=move |_| result_open.set(true)>"Ghi kết quả"</button> })}
                                    <button type="button" class=GHOST_BTN on:click=move |_| on_close.run(())>"Đóng"</button>
                                </div>
                            </div>
                            {move || result_open.get().then(|| view! {
                                <ResultModal detail=d_for_result.clone() on_close=Callback::new(move |_| result_open.set(false)) on_done=Callback::new(move |_| { result_open.set(false); after.run(()); }) />
                            })}
                        }.into_any()
                    }
                })}
            </Suspense>
        </Modal>
    }
}

// ================================================================ Ghi kết quả
