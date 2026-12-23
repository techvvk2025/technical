//! Admin-only preview of the shared UI building blocks (`components::ui`) with made-up numbers.
//! Not on the menu; it writes nothing. Used to check hydrate / F5 / parallel loading before real pages use the blocks.

use leptos::prelude::*;

use crate::components::ui::day::parse_iso;
use crate::components::ui::{
    provide_period_years, use_period_query, CardError, CardFrame, CardLoadError, LoadError, CardLoading, CardNote, CardProgress, CardStat, CardStats, DateInput,
    DeviceChoice, DevicePicker, Dialog, PeriodSelect, SectionCard, StatTile,
};
use crate::state::UserContext;

#[component]
pub fn MauGiaoDienPage() -> impl IntoView {
    let user = expect_context::<UserContext>();
    // The admin check reads a Resource, so the whole body sits inside Suspense (hydrate rule).
    view! {
        <div class="bg-ui-bg px-4 py-6 text-ui-ink md:px-8 md:py-7">
            <Suspense fallback=|| view! { <p class="text-sm text-ui-muted">"Đang tải…"</p> }>
                {move || Suspend::new(async move {
                    match user.0.await {
                        Ok(Some(u)) if u.role == "ADMIN" => view! { <PreviewBody /> }.into_any(),
                        _ => view! { <p class="text-sm">"Trang này chỉ dành cho Admin."</p> }.into_any(),
                    }
                })}
            </Suspense>
        </div>
    }
}

#[component]
fn PreviewBody() -> impl IntoView {
    let query = use_period_query();
    // One year list for this page, reused by the first PeriodSelect (same app).
    let years = provide_period_years("maintenance");
    let period = move || {
        years.get().and_then(|r| r.ok()).map(|py| query.get().resolve(py.today))
    };
    let scope = Signal::derive(move || period().map(|p| p.label()).unwrap_or_default());

    let date_value = RwSignal::new(String::new());
    let date_invalid = RwSignal::new(false);
    // Preset date + `name`: the server HTML must carry both values (RV-2-01).
    let preset_date = RwSignal::new("2026-03-05".to_string());
    let sample_devices: Vec<DeviceChoice> = (1..=60)
        .map(|i| DeviceChoice { code: format!("M{i:04}"), name: format!("Thiết bị mẫu {i:02}") })
        .collect();
    let picked = RwSignal::new(None::<DeviceChoice>);
    let picker_invalid = RwSignal::new(false);
    // Nested dialogs demo (Esc closes only the top-most one). Both are built only after a click.
    let dlg_a = RwSignal::new(false);
    let dlg_b = RwSignal::new(false);

    view! {
        <div class="flex flex-col gap-6">
            <div class="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
                <h1 class="m-0 text-2xl font-bold md:text-[1.75rem]">"Mẫu giao diện"</h1>
                <PeriodSelect app="maintenance" />
            </div>
            <Suspense fallback=|| view! { <p class="text-sm text-ui-muted">"Đang tải…"</p> }>
                <p class="text-sm text-ui-ink-2" data-testid="period-info">
                    {move || {
                        period().map(|p| {
                            let (from, to) = p.range();
                            let months = p.months();
                            format!(
                                "Kỳ đang chọn: {} · Khoảng ngày: {} – {} · Các tháng: {}",
                                p.label(),
                                from.dmy(),
                                to.dmy(),
                                months.map(|m| m.to_string()).collect::<Vec<_>>().join(", "),
                            )
                        })
                    }}
                </p>
            </Suspense>

            <section class="flex flex-col gap-2">
                <h2 class="m-0 text-sm font-bold text-ui-ink-3">"Ô chọn kỳ, bản gọn 38px (trang chức năng)"</h2>
                <div><PeriodSelect app="events" compact=true /></div>
            </section>

            <section class="flex max-w-sm flex-col gap-2">
                <h2 class="m-0 text-sm font-bold text-ui-ink-3">"Ô ngày"</h2>
                <label class="flex flex-col gap-1 text-[0.8125rem] text-ui-ink-3">
                    <span>"Ngày thử"</span>
                    <DateInput value=date_value invalid=date_invalid id="mau-ngay" />
                </label>
                <p class="text-xs text-ui-ink-3" data-testid="date-info">
                    {move || {
                        let v = date_value.get();
                        format!(
                            "Giá trị gửi lên: {} · Hợp lệ: {}",
                            if v.is_empty() { "(trống)".to_string() } else { v.clone() },
                            if !date_invalid.get() && (v.is_empty() || parse_iso(&v).is_some()) { "có" } else { "không" },
                        )
                    }}
                </p>
            </section>

            <section class="flex max-w-sm flex-col gap-2">
                <h2 class="m-0 text-sm font-bold text-ui-ink-3">"Ô ngày có giá trị sẵn"</h2>
                <label class="flex flex-col gap-1 text-[0.8125rem] text-ui-ink-3">
                    <span>"Ngày có sẵn"</span>
                    <DateInput value=preset_date id="mau-ngay-san" name="ngay-mau" />
                </label>
            </section>

            <section class="flex max-w-sm flex-col gap-2">
                <h2 class="m-0 text-sm font-bold text-ui-ink-3">"Ô chọn thiết bị (60 thiết bị giả)"</h2>
                <label class="flex flex-col gap-1 text-[0.8125rem] text-ui-ink-3" for="mau-thiet-bi">
                    <span>"Thiết bị (ID)"</span>
                </label>
                <DevicePicker devices=sample_devices chosen=picked invalid=picker_invalid id="mau-thiet-bi" />
                <p id="mau-thiet-bi-err" class="text-xs text-ui-danger" class:hidden=move || !picker_invalid.get()>
                    "Chỉ chọn được thiết bị có trong danh sách."
                </p>
                <p class="text-xs text-ui-ink-3" data-testid="picker-info">
                    {move || match picked.get() {
                        Some(d) => format!("Đã chọn: {} · {}", d.code, d.name),
                        None => "Đã chọn: (chưa chọn)".to_string(),
                    }}
                </p>
            </section>

            <section class="flex max-w-sm flex-col gap-2">
                <h2 class="m-0 text-sm font-bold text-ui-ink-3">"Cửa sổ (Esc đóng cửa sổ trên cùng)"</h2>
                <div>
                    <button type="button" id="mau-mo-cua-so" class="rounded-lg border border-ui-line-strong bg-ui-surface px-3 py-2 text-[0.8125rem]" on:click=move |_| dlg_a.set(true)>
                        "Mở cửa sổ"
                    </button>
                </div>
                {move || dlg_a.get().then(|| view! {
                    <Dialog title="Cửa sổ A" on_close=Callback::new(move |_| { dlg_b.set(false); dlg_a.set(false); })>
                        <div class="flex flex-col gap-3 p-4">
                            <p class="m-0 text-sm">"Cửa sổ ngoài."</p>
                            <button type="button" id="mau-mo-cua-so-con" class="rounded-lg border border-ui-line-strong px-3 py-2 text-[0.8125rem]" on:click=move |_| dlg_b.set(true)>
                                "Mở cửa sổ con"
                            </button>
                        </div>
                    </Dialog>
                })}
                {move || dlg_b.get().then(|| view! {
                    <Dialog title="Cửa sổ B" narrow=true on_close=Callback::new(move |_| dlg_b.set(false))>
                        <p class="m-0 p-4 text-sm">"Cửa sổ con."</p>
                    </Dialog>
                })}
            </section>

            <section class="flex flex-col gap-2">
                <h2 class="m-0 text-sm font-bold text-ui-ink-3">"Khung thẻ"</h2>
                <div class="grid grid-cols-[repeat(auto-fit,minmax(13.75rem,1fr))] gap-4">
                    <CardFrame title="Bảo trì" scope=scope href="/bao-tri/tong-quan">
                        <Suspense fallback=|| view! { <CardLoading /> }>
                            <CardStats stats=vec![
                                CardStat { label: "Đã hoàn thành".into(), value: 148, warn: false },
                                CardStat { label: "Sắp đến hạn".into(), value: 80, warn: false },
                                CardStat { label: "Trễ hạn".into(), value: 12, warn: true },
                            ] />
                            <CardProgress label="Tiến độ" unit="việc" done=148 total=240 />
                        </Suspense>
                    </CardFrame>
                    <CardFrame title="MAINTENANCE REQUIRED" scope="Đang mở">
                        <CardStats stats=vec![
                            CardStat { label: "Chờ xử lý".into(), value: 7, warn: false },
                            CardStat { label: "Đang sửa".into(), value: 5, warn: false },
                            CardStat { label: "Đang chờ duyệt".into(), value: 5, warn: false },
                        ] />
                        <CardNote>"Đã đóng trong tháng 12: 21 phiếu"</CardNote>
                    </CardFrame>
                    <CardFrame title="Số lớn" scope="Thử dấu chấm">
                        <CardStats stats=vec![
                            CardStat { label: "Thiết bị".into(), value: 1500, warn: false },
                            CardStat { label: "Lượt".into(), value: 20, warn: false },
                            CardStat { label: "Trễ hạn".into(), value: 3, warn: true },
                        ] />
                        <CardNote>"Ghi chú một dòng"</CardNote>
                    </CardFrame>
                    <CardFrame title="Số lớn 1" scope="Bốn chữ số">
                        <CardStats stats=vec![
                            CardStat { label: "Đã hoàn thành".into(), value: 1500, warn: false },
                            CardStat { label: "Sắp đến hạn".into(), value: 12345, warn: false },
                            CardStat { label: "Trễ hạn".into(), value: 999, warn: true },
                        ] />
                        <CardNote>"Ghi chú một dòng"</CardNote>
                    </CardFrame>
                    <CardFrame title="Số lớn 2" scope="Triệu">
                        <CardStats stats=vec![
                            CardStat { label: "Đã hoàn thành".into(), value: 123456, warn: false },
                            CardStat { label: "Sắp đến hạn".into(), value: 1234567, warn: false },
                            CardStat { label: "Trễ hạn".into(), value: 7, warn: true },
                        ] />
                        <CardNote>"Ghi chú một dòng"</CardNote>
                    </CardFrame>
                    <CardFrame title="Lịch tiệc" scope="Tính từ hôm nay">
                        <CardStats stats=vec![
                            CardStat { label: "Hôm nay".into(), value: 2, warn: false },
                            CardStat { label: "7 ngày tới".into(), value: 14, warn: false },
                            CardStat { label: "Tháng 12".into(), value: 31, warn: false },
                        ] />
                        <CardNote warn=true>"1 tiệc cần kiểm tra sân khấu"</CardNote>
                    </CardFrame>
                    <CardFrame title="Đang tải" scope="Tháng 12/2026">
                        <CardLoading />
                    </CardFrame>
                    <CardFrame title="Lỗi" scope="Tháng 12/2026">
                        <CardError />
                    </CardFrame>
                    // Same card as seen by an Admin (`show=true`); anyone else gets the frame with an empty body.
                    <CardFrame title="Lỗi (viên gạch dùng chung)" scope="Tháng 12/2026">
                        <CardLoadError show=true />
                    </CardFrame>
                </div>
                <p class="text-xs text-ui-muted">"Số liệu giả, chỉ để xem kiểu."</p>
                <LoadError show=true title="Không tải được dữ liệu." message="Chi tiết lỗi chỉ Admin thấy (mẫu)." />
            </section>
            <section class="flex flex-col gap-2">
                <h2 class="m-0 text-sm font-bold text-ui-ink-3">"Ô số và khung khối (Tổng quan)"</h2>
                <div class="grid grid-cols-2 gap-2 md:flex md:flex-wrap md:[&>*]:flex-[1_1_11.25rem] md:gap-3" data-testid="stat-tiles">
                    <StatTile label="Kế hoạch" value=240 />
                    <StatTile label="Đã hoàn thành" value=1500 />
                    <StatTile label="Sắp đến hạn" value=1234567 />
                    <StatTile label="Trễ hạn" value=12 warn=true />
                    <StatTile label="Thiết bị đang quản lý" value=9999999 class="col-span-2 md:col-span-1" />
                </div>
                <div class="max-w-md">
                    <SectionCard title="Khối mẫu" scope="Tháng 12/2026">
                        <p class="px-4 pb-4 text-sm text-ui-muted md:px-5 md:pb-5">"Chưa có việc bảo trì nào trong kỳ."</p>
                    </SectionCard>
                </div>
            </section>
        </div>
    }
}
