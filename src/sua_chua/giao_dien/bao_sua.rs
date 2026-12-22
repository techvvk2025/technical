//! Cửa sổ "Báo sửa chữa"; cũng dùng cho "Bổ sung thông tin" (điền sẵn nội dung cũ, khung `BaoSua_BoSung`).

use leptos::prelude::*;
use leptos::task::spawn_local;
use crate::sua_chua::api::*;
use crate::sua_chua::logic;
use crate::components::anh::{AnhChon, Picked};
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use super::chung::{ERROR_CLASS, FIELD, FOOTER, GHOST_BTN, LABEL, PRIMARY_BTN, READONLY, fail_text};
use super::anh::gui_anh;

/// `supplement` = phiếu đang "Cần bổ sung thông tin": form điền sẵn nội dung cũ, gửi bằng `suachua_supplement`.
#[component]
pub(super) fn ReportModal(
    options: Options,
    prefill: Option<String>,
    #[prop(optional)] supplement: Option<RepairDetail>,
    on_close: Callback<()>,
    on_done: Callback<()>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let old = supplement.clone();
    let category = RwSignal::new(old.as_ref().map(|d| d.category_id.clone()).unwrap_or_default());
    let device = RwSignal::new(old.as_ref().and_then(|d| d.device.clone()).map(|v| DeviceHit {
        id: v.id,
        code: v.code,
        name: v.name,
        group_name: v.group_name,
        location: v.location,
        out_of_service: v.out_of_service,
        active_code: None,
        active_label: None,
    }));
    let dev_query = RwSignal::new(String::new());
    let target = RwSignal::new(old.as_ref().map(|d| d.item.target.clone()).unwrap_or_default());
    let detail = RwSignal::new(old.as_ref().map(|d| d.location_detail.clone()).unwrap_or_default());
    let description = RwSignal::new(old.as_ref().map(|d| d.item.description.clone()).unwrap_or_default());
    let quantity = RwSignal::new(old.as_ref().map(|d| d.item.quantity.to_string()).unwrap_or_else(|| "1".to_string()));
    let mut units = options.units.clone();
    if let Some(u) = old.as_ref().map(|d| d.item.unit.clone()) {
        if !u.is_empty() && !units.contains(&u) {
            units.insert(0, u);
        }
    }
    let unit = RwSignal::new(old.as_ref().map(|d| d.item.unit.clone()).filter(|u| !u.is_empty()).unwrap_or_else(|| units.first().cloned().unwrap_or_else(|| "cái".to_string())));
    let priority = RwSignal::new(old.as_ref().map(|d| d.item.priority.clone()).unwrap_or_else(|| "WEEKLY".to_string()));
    let supplement_id = old.as_ref().map(|d| d.item.id.clone());
    let is_supplement = supplement_id.is_some();
    // Bổ sung: chỉ thêm ảnh mới, tổng không quá giới hạn
    let photo_room = logic::MAX_PHOTOS_PER_STAGE.saturating_sub(old.as_ref().map(|d| d.photos.iter().filter(|p| p.stage == "REQUEST").count()).unwrap_or(0));
    let need_text = old.as_ref().and_then(|d| d.confirm_note.clone());
    let picks: RwSignal<Vec<Picked>, LocalStorage> = RwSignal::new_local(Vec::new());
    let error = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let progress = RwSignal::new(String::new());

    // Thiết bị chọn sẵn (từ danh sách thiết bị)
    if let Some(id) = prefill {
        spawn_local(async move {
            if let Ok(hits) = suachua_search_devices(id).await {
                if let Some(h) = hits.into_iter().next() {
                    let _ = device.try_set(Some(h));
                }
            }
        });
    }
    let hits = Resource::new(move || dev_query.get(), |q| async move { if q.trim().chars().count() < 2 { Ok(Vec::new()) } else { suachua_search_devices(q).await } });

    let cats = StoredValue::new(options.categories.clone());
    let requires = move || cats.with_value(|c| c.iter().find(|x| x.id == category.get()).map(|x| x.requires_location).unwrap_or(false));
    // Dấu * của ô Vị trí chỉ hiện khi bắt buộc (S4)
    let location_required = move || logic::location_required(requires(), device.with(Option::is_some));
    let my_dept = if options.my_department.is_empty() { "(chưa phân bộ phận)".to_string() } else { options.my_department.clone() };
    let my_name = options.my_name.clone();

    let submit = move |_| {
        error.set(String::new());
        if category.get_untracked().is_empty() {
            error.set("Chọn hạng mục sửa chữa.".to_string());
            return;
        }
        let dev = device.get_untracked();
        let qty: i64 = quantity.get_untracked().trim().parse().unwrap_or(0);
        let check = logic::ReportInput {
            category_requires_location: requires(),
            has_equipment: dev.is_some(),
            target: &target.get_untracked(),
            detail: &detail.get_untracked(),
            description: &description.get_untracked(),
            quantity: qty,
            priority: &priority.get_untracked(),
        };
        if let Err(m) = logic::validate_report(&check) {
            error.set(m);
            return;
        }
        let input = ReportInput {
            category_id: category.get_untracked(),
            equipment_id: dev.map(|d| d.id).unwrap_or_default(),
            target: target.get_untracked(),
            detail: detail.get_untracked(),
            description: description.get_untracked(),
            quantity: qty,
            unit: unit.get_untracked(),
            priority: priority.get_untracked(),
        };
        busy.set(true);
        let sid = supplement_id.clone();
        spawn_local(async move {
            let sent = match sid {
                Some(id) => suachua_supplement(id, input).await,
                None => suachua_report(input).await,
            };
            match sent {
                Ok(o) if o.ok => {
                    let list = picks.get_untracked();
                    let mut failed = 0;
                    if !list.is_empty() {
                        let _ = progress.try_set(format!("Đang gửi {} ảnh…", list.len()));
                        failed = gui_anh(&o.code, "REQUEST", &list).await.0;
                    }
                    if failed == 0 {
                        toasts.push(true, o.message);
                    } else {
                        toasts.push(false, format!("{} Nhưng {failed} ảnh chưa gửi được: mở yêu cầu và bấm “Thêm ảnh”.", o.message));
                    }
                    // Thành công: hộp thoại sắp đóng nên không đụng tới tín hiệu của nó nữa
                    on_done.run(());
                    return;
                }
                Ok(o) => { let _ = error.try_set(o.message); }
                Err(e) => { let _ = error.try_set(fail_text(&e)); }
            }
            let _ = busy.try_set(false);
            let _ = progress.try_set(String::new());
        });
    };

    view! {
        <Modal title=if is_supplement { "Bổ sung thông tin" } else { "Báo sửa chữa" } on_close=on_close wide=true>
            <div class="space-y-4">
                {need_text.map(|n| view! {
                    <div class="rounded-xl border border-amber-400/30 bg-amber-400/10 px-3.5 py-2.5 text-sm text-amber-100">
                        <p class="text-xs text-amber-300">"Cần bổ sung"</p>
                        <p class="whitespace-pre-wrap">{n}</p>
                    </div>
                })}
                <div class="grid gap-3 sm:grid-cols-2">
                    <div>
                        <span class=LABEL>"Bộ phận yêu cầu"</span>
                        <p class=READONLY>{my_dept}</p>
                    </div>
                    <div>
                        <span class=LABEL>"Người yêu cầu"</span>
                        <p class=READONLY>{my_name}</p>
                    </div>
                </div>

                <div>
                    <label class=LABEL>"Hạng mục sửa chữa *"</label>
                    <select class=FIELD on:change=move |ev| category.set(event_target_value(&ev))>
                        <option class="bg-slate-900" value="">"Chọn hạng mục…"</option>
                        {options.categories.iter().map(|c| { let sel = category.get_untracked() == c.id; view! { <option class="bg-slate-900" value=c.id.clone() selected=sel>{c.name.clone()}</option> } }).collect_view()}
                    </select>
                </div>

                <div>
                    <label class=LABEL>"Thiết bị trong danh sách (không bắt buộc; bàn, cửa... thì bỏ qua)"</label>
                    {move || match device.get() {
                        Some(d) => view! {
                            <div class="flex items-center justify-between gap-3 rounded-xl border border-cyan-400/30 bg-cyan-400/10 px-3.5 py-2.5 text-sm text-cyan-100">
                                <span class="min-w-0 truncate"><b>{d.code.clone()}</b>" · "{d.name.clone()}{d.location.clone().map(|l| format!(" · {l}"))}</span>
                                <button type="button" class="shrink-0 text-xs text-cyan-300 underline" on:click=move |_| device.set(None)>"Bỏ chọn"</button>
                            </div>
                        }.into_any(),
                        None => view! {
                            <div class="relative">
                                <input class=FIELD placeholder="Gõ tên hoặc mã thiết bị…" prop:value=move || dev_query.get() on:input=move |ev| dev_query.set(event_target_value(&ev)) />
                                <Suspense fallback=|| ()>
                                    {move || hits.get().and_then(|r| r.ok()).filter(|h| !h.is_empty()).map(|list| view! {
                                        <ul class="mt-1 max-h-52 overflow-y-auto rounded-xl border border-white/10 bg-slate-950/90">
                                            {list.into_iter().map(|h| {
                                                let blocked = h.active_code.clone().map(|c| format!("Đang có yêu cầu {c}")).or(h.out_of_service.then(|| "Ngưng sử dụng".to_string()));
                                                let hh = h.clone();
                                                let is_blocked = blocked.is_some();
                                                view! {
                                                    <li>
                                                        <button type="button" disabled=is_blocked class="flex w-full flex-wrap items-center justify-between gap-2 px-3.5 py-2 text-left text-sm text-slate-200 hover:bg-white/10 disabled:cursor-not-allowed disabled:opacity-50"
                                                            on:click=move |_| { device.set(Some(hh.clone())); dev_query.set(String::new()); }>
                                                            <span><b>{h.code.clone()}</b>" · "{h.name.clone()}{h.location.clone().map(|l| format!(" · {l}"))}</span>
                                                            {blocked.map(|b| view! { <span class="text-xs text-amber-300">{b}</span> })}
                                                        </button>
                                                    </li>
                                                }
                                            }).collect_view()}
                                        </ul>
                                    })}
                                </Suspense>
                            </div>
                        }.into_any(),
                    }}
                </div>

                <div class="grid gap-3 sm:grid-cols-2">
                    <div class="sm:col-span-2">
                        <label class=LABEL>{move || if device.get().is_some() { "Đối tượng cần sửa (bỏ trống = lấy tên thiết bị)" } else { "Đối tượng cần sửa * (ví dụ: Cửa, Bàn, Đèn)" }}</label>
                        <input class=FIELD maxlength="120" prop:value=move || target.get() on:input=move |ev| target.set(event_target_value(&ev)) />
                    </div>
                    <div class="sm:col-span-2">
                        <label class=LABEL>{move || if location_required() { "Vị trí *" } else { "Vị trí" }}</label>
                        <input class=FIELD maxlength="200" prop:value=move || detail.get() on:input=move |ev| detail.set(event_target_value(&ev)) />
                    </div>
                </div>

                <div>
                    <label class=LABEL>"Mô tả chi tiết tình trạng *"</label>
                    <textarea class=format!("{FIELD} min-h-24") maxlength="1000" placeholder="Ví dụ: Bản lề gãy, cửa không đóng được" prop:value=move || description.get() on:input=move |ev| description.set(event_target_value(&ev))></textarea>
                </div>

                <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
                    <div>
                        <label class=LABEL>"Số lượng *"</label>
                        <input class=FIELD type="number" min="1" max="100000" prop:value=move || quantity.get() on:input=move |ev| quantity.set(event_target_value(&ev)) />
                    </div>
                    <div>
                        <label class=LABEL>"Đơn vị"</label>
                        <select class=FIELD on:change=move |ev| unit.set(event_target_value(&ev))>
                            {units.into_iter().map(|u| { let sel = unit.get_untracked() == u; view! { <option class="bg-slate-900" value=u.clone() selected=sel>{u.clone()}</option> } }).collect_view()}
                        </select>
                    </div>
                    <div class="col-span-2">
                        <label class=LABEL>"Mức độ yêu cầu *"</label>
                        <div class="grid grid-cols-3 gap-1.5">
                            {logic::PRIORITIES.iter().map(|(k, l)| {
                                let k = *k;
                                view! {
                                    <button type="button"
                                        class=move || if priority.get() == k { "h-10 rounded-xl bg-cyan-400 px-1 text-xs font-semibold text-slate-950" } else { "h-10 rounded-xl border border-white/10 px-1 text-xs text-slate-200 hover:bg-white/10" }
                                        on:click=move |_| priority.set(k.to_string())>{*l}</button>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                </div>

                <AnhChon lop_nhan=LABEL picks=picks max=photo_room label=if is_supplement { "Thêm hình ảnh tình trạng" } else { "Hình ảnh tình trạng (chụp hoặc chọn ảnh)" } />

                {move || { let e = error.get(); (!e.is_empty()).then(|| view! { <p class=ERROR_CLASS role="alert">{e}</p> }) }}
                <div class=FOOTER>
                    <span class="mr-auto text-xs text-slate-400">{move || progress.get()}</span>
                    <button type="button" class=GHOST_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" class=PRIMARY_BTN disabled=move || busy.get() || (category.with(String::is_empty) && description.with(|d| d.trim().is_empty())) on:click=submit>{move || match (busy.get(), is_supplement) { (true, _) => "Đang gửi…", (false, true) => "Gửi bổ sung", (false, false) => "Gửi yêu cầu" }}</button>
                </div>
            </div>
        </Modal>
    }
}

// ================================================================ Chi tiết
