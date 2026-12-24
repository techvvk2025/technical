//! In tem, tải PDF, tải ảnh: chọn cách xuất, app đọc lại từng mã, xem trước, đồng ý mẫu rồi mới xuất.

use leptos::prelude::*;

use super::*;
use crate::components::format::fmt_int;

const O_SO: &str = "h-9 w-20 rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-[0.8125rem] text-ui-ink";

#[component]
pub(super) fn InTem(mau: String, cach: Cach, chon: RwSignal<BTreeSet<String>>) -> impl IntoView {
    let cach = RwSignal::new(cach);
    let tem = RwSignal::new(CaiTem::default());
    let dong_y = RwSignal::new(false);
    let id = StoredValue::new(mau);
    let so = move || chon.with(|c| c.len());
    // Đổi cài đặt là kiểm và xem lại ngay. Các mã tick ở trình duyệt nên máy chủ dựng trang thì chưa có gì để kiểm
    let yeu_cau = Memo::new(move |_| YeuCauIn { mau: id.get_value(), ma: chon.with(|c| c.iter().cloned().collect()), cach: cach.get(), tem: tem.get() });
    let xem = Resource::new(move || yeu_cau.get(), |y| async move { if y.ma.is_empty() { Ok(XemIn::default()) } else { tool_qr_xem(y).await } });
    Effect::new(move |_| {
        yeu_cau.track();
        dong_y.set(false);
    });
    let la_anh = Memo::new(move |_| cach.get() == Cach::Anh);
    let o_so = move |nhan: &'static str, ma: &'static str, lay: fn(&CaiTem) -> f64, dat: fn(&mut CaiTem, f64)| view! {
        <label class="flex flex-col gap-1 text-[0.8125rem] text-ui-ink-3">{nhan}
            <input type="number" class=O_SO min="1" step="1" data-testid=ma prop:value=move || tem.with(lay).to_string()
                on:change=move |ev| tem.update(|t| dat(t, event_target_value(&ev).replace(',', ".").parse().unwrap_or(0.0))) />
        </label>
    };
    view! {
        <Show when=move || { so() > 0 } fallback=move || view! {
            <p class="m-0 rounded-xl border border-ui-line bg-ui-surface p-6 text-center text-sm text-ui-muted" data-testid="chua-chon">"Chưa chọn mã nào. "<a class="font-semibold text-ui-accent-2" href=href(&[("mau", &id.get_value())])>"Về danh sách mã"</a></p>
        }>
            <section class=KHUNG>
                <h2 class=H2>"Xuất ra"</h2>
                <div class="flex flex-wrap gap-1.5" role="radiogroup" aria-label="Xuất ra">
                    {Cach::HET.map(|c| view! {
                        <button type="button" role="radio" aria-checked=move || (cach.get() == c).to_string() data-testid=format!("cach-{}", c.khoa())
                            class=move || format!("{NUT_LOC} {}", if cach.get() == c { "border-ui-accent-2 bg-ui-accent-2 text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })
                            on:click=move |_| cach.set(c)>{c.ten()}</button>
                    }).collect_view()}
                </div>
                <Show when=move || !la_anh.get()>
                    <div class="flex flex-wrap items-end gap-3">
                        {o_so("Tem rộng (mm)", "tem-rong", |t| t.rong, |t, v| t.rong = v)}
                        {o_so("Tem cao (mm)", "tem-cao", |t| t.cao, |t, v| t.cao = v)}
                        <label class="flex flex-col gap-1 text-[0.8125rem] text-ui-ink-3">"Khổ giấy"
                            <select class=CHON data-testid="kho-giay" on:change=move |ev| tem.update(|t| t.kho = event_target_value(&ev))>
                                {KHO.map(|k| view! { <option value=k.0 selected=tem.with_untracked(|t| t.kho == k.0)>{k.1}</option> }).collect_view()}
                            </select>
                        </label>
                        {o_so("Số cột", "so-cot", |t| t.cot as f64, |t, v| t.cot = v.max(0.0) as usize)}
                        {o_so("Số hàng", "so-hang", |t| t.hang as f64, |t, v| t.hang = v.max(0.0) as usize)}
                        <span class="pb-2 text-[0.8125rem] text-ui-muted">{move || tem.with(|t| format!("= {} tem mỗi trang", t.cot.saturating_mul(t.hang)))}</span>
                    </div>
                </Show>
            </section>
            <Transition fallback=|| view! { <p class="m-0 text-sm text-ui-muted">"Đang đọc lại từng mã…"</p> }>
                {move || Suspend::new(async move {
                    match xem.await {
                        Ok(x) => view! { <KetQuaXem x=x yeu_cau=yeu_cau chon=chon dong_y=dong_y /> }.into_any(),
                        Err(e) => view! { <ErrorNotice title="Không kiểm tra được." message=err_text(&e) /> }.into_any(),
                    }
                })}
            </Transition>
        </Show>
    }
}

#[component]
fn KetQuaXem(x: XemIn, yeu_cau: Memo<YeuCauIn>, chon: RwSignal<BTreeSet<String>>, dong_y: RwSignal<bool>) -> impl IntoView {
    if !x.chan.is_empty() {
        return view! { <p class="m-0 rounded-lg bg-ui-late-bg px-3 py-2 text-[0.8125rem] text-ui-late-ink" role="alert" data-testid="chan-in">{x.chan}</p> }.into_any();
    }
    let cach = yeu_cau.with_untracked(|y| y.cach);
    let (dat, so_hong) = (x.dat, x.hong.len());
    let duoc = so_hong == 0 && dat > 0;
    let hong = StoredValue::new(x.hong.iter().map(|h| h.0.clone()).collect::<Vec<_>>());
    let nut = match cach {
        Cach::In => "In".to_string(),
        Cach::Pdf => "Tải PDF".to_string(),
        Cach::Anh => format!("Tải {} ảnh", fmt_int(dat as i64)),
    };
    let khung_xem = if cach == Cach::Anh { "w-[16rem]" } else { "w-full max-w-[40rem]" };
    view! {
        <section class=KHUNG>
            <h2 class=H2>"Kiểm tra đọc lại"</h2>
            <p class=format!("m-0 text-[0.8125rem] font-semibold {}", if duoc { "text-ui-beo-ink" } else { "text-ui-late-ink" }) data-testid="doc-lai">
                {if duoc { format!("✓ Đọc lại đúng {0}/{0} mã", fmt_int(dat as i64)) } else { format!("✗ {so_hong} mã đọc lại không đúng, {dat} mã đúng") }}
            </p>
            {(so_hong > 0).then(|| view! {
                <ul class="m-0 list-disc pl-5 text-[0.8125rem]">{x.hong.iter().take(10).map(|(m, v)| view! { <li class="break-words">{format!("{m}: {v}")}</li> }).collect_view()}</ul>
                <div><button type="button" class=NUT_PHU on:click=move |_| chon.update(|c| hong.with_value(|h| h.iter().for_each(|m| { c.remove(m); })))>{format!("Bỏ chọn {so_hong} mã này")}</button></div>
            })}
            {x.canh_bao.into_iter().map(|c| view! { <p class="m-0 rounded-lg bg-ui-warn-bg px-3 py-2 text-[0.8125rem] text-ui-warn-ink">{c}</p> }).collect_view()}
            <p class="m-0 break-all text-xs text-ui-muted">{format!("Địa chỉ trong mã: {}", x.dia_chi)}</p>
        </section>
        <section class=KHUNG>
            <h2 class=H2>{if cach == Cach::Anh { "Xem trước ảnh đầu tiên".to_string() } else { format!("Xem trước trang 1 / {}", x.so_trang) }}</h2>
            <div class=format!("{khung_xem} self-center border border-ui-line [&>svg]:block [&>svg]:h-auto [&>svg]:w-full") data-testid="xem-truoc" inner_html=x.trang></div>
            <form method="post" action=format!("{HREF}/tai") target=if cach == Cach::In { "_blank" } else { "_self" } class="flex flex-wrap items-center justify-end gap-3">
                <input type="hidden" name="yeu_cau" value=yeu_cau.with_untracked(|y| leptos::serde_json::to_string(y).unwrap_or_default()) />
                <label class="flex items-center gap-2 text-sm">
                    <input type="checkbox" class="size-4" name="dong_y" value="1" data-testid="dong-y" disabled=!duoc prop:checked=move || dong_y.get() on:change=move |ev| dong_y.set(event_target_checked(&ev)) />
                    "Đồng ý mẫu"
                </label>
                <button type="submit" class=NUT_CHINH data-testid="nut-xuat" disabled=move || !duoc || !dong_y.get()>{nut}</button>
            </form>
        </section>
    }.into_any()
}
