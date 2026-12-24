//! Bước 1: thêm nguồn (Google Sheet, File Excel, Database), chọn dòng tiêu đề, chọn bảng cần điền kết quả.

use leptos::prelude::*;

use super::huong_dan::TaiKhoanGoogle;
use super::*;
use crate::components::format::fmt_int;
use crate::components::gui_tep::{pick, send_fields, Picked};
use crate::components::ui::{CongTac, NutAnHien};
use crate::state::UserContext;

/// Cột đầu tiên hiện ra, còn lại ghi "+ n cột".
const COT_HIEN: usize = 14;

#[component]
pub(super) fn ChonNguon(p: Phien, ctx: Ctx) -> impl IntoView {
    let them = RwSignal::new(None::<Loai>);
    let nut = |l: Loai| {
        view! {
            <button type="button" class=move || format!("{NUT_CHINH} {}", if them.get() == Some(l) { "ring-2 ring-ui-accent-2 ring-offset-2" } else { "" }) aria-expanded=move || (them.get() == Some(l)).to_string()
                on:click=move |_| them.update(|t| *t = if *t == Some(l) { None } else { Some(l) })>
                {format!("+ {}", l.ten())}
            </button>
        }
    };
    let xong = Callback::new(move |_| { them.set(None); ctx.moi.update(|m| *m += 1); });
    let co = !p.nguon.is_empty();
    let du = !p.chinh.is_empty();
    let den = if p.phu.is_empty() { 4 } else { 2 };
    let chinh = p.chinh.clone();
    view! {
        <div class="flex flex-col gap-3" data-testid="buoc-1">
            <div class="flex flex-wrap items-center gap-2">{[Loai::Sheet, Loai::Excel, Loai::Db].map(nut).collect_view()}</div>
            {move || match them.get() {
                Some(Loai::Sheet) => view! { <ThemSheet id=ctx.id xong=xong /> }.into_any(),
                Some(Loai::Excel) => view! { <ThemExcel id=ctx.id xong=xong /> }.into_any(),
                Some(Loai::Db) => view! { <ThemBang id=ctx.id xong=xong /> }.into_any(),
                None => ().into_any(),
            }}
            {(!co).then(|| view! { <p class="m-0 rounded-xl border border-dashed border-ui-line-strong bg-ui-surface p-6 text-center text-sm text-ui-muted">"Chưa có nguồn nào."</p> })}
            {p.nguon.into_iter().map(|n| { let la = n.id == chinh; view! { <TheNguon n=n chinh=la co_chinh=du ctx=ctx /> } }).collect_view()}
            {du.then(|| tiep(den))}
        </div>
    }
}

#[component]
fn TheNguon(n: NguonXem, chinh: bool, co_chinh: bool, ctx: Ctx) -> impl IntoView {
    let mo = RwSignal::new(false);
    let (id1, id2, id3) = (n.id.clone(), n.id.clone(), n.id.clone());
    let du = n.cot.len().saturating_sub(COT_HIEN);
    let vien = if chinh { "border-2! border-ui-accent-2!" } else { "" };
    let dong_dau = n.dong_dau;
    let cot: Vec<String> = n.cot.iter().map(|c| c.1.clone()).collect();
    let (dau, dau_cot) = (StoredValue::new(n.dau), StoredValue::new(cot.clone()));
    let ghi = if n.loai == Loai::Excel { "Kết quả ra file mới".to_string() } else { n.khong_ghi };
    view! {
        <section class=format!("{KHUNG} the-noi {vien}") data-testid="the-nguon">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="flex min-w-0 flex-wrap items-center gap-2">
                    {nhan_loai(n.loai)}
                    <h2 class=format!("{H2} break-words")>{n.ten}</h2>
                    <span class="text-xs text-ui-muted">{format!("{} dòng · {} cột", fmt_int(n.so_dong as i64), cot.len())}</span>
                    {(!ghi.is_empty()).then(|| view! { <span class=format!("{NHAN} {XAM}")>{ghi.clone()}</span> })}
                </div>
                <div class="flex flex-wrap items-center gap-1.5">
                    {if chinh {
                        view! { <span class=format!("{NHAN} {XANH}") data-testid="la-chinh">"★ Bảng cần điền kết quả"</span> }.into_any()
                    } else {
                        view! {
                            {co_chinh.then(|| view! { <span class=format!("{NHAN} {XAM}")>"Bảng dữ liệu"</span> })}
                            <button type="button" class=NUT_PHU data-testid="chon-chinh" on:click=move |_| ctx.lenh(Lenh::Chinh(id1.clone()))>"Chọn làm bảng cần điền kết quả"</button>
                        }.into_any()
                    }}
                    <button type="button" class=NUT_PHU on:click=move |_| ctx.lenh(Lenh::BoNguon(id2.clone()))>"Bỏ"</button>
                </div>
            </div>
            {(n.loai != Loai::Db).then(|| view! {
                <label class="flex flex-wrap items-center gap-2 text-[0.8125rem] text-ui-muted">
                    "Dòng tiêu đề"
                    <select class="h-9 max-w-[36rem] rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-[0.8125rem] text-ui-ink" aria-label="Dòng tiêu đề"
                        on:change=move |ev| if let Ok(d) = event_target_value(&ev).parse() { ctx.lenh(Lenh::TieuDe(id3.clone(), d)) }>
                        {(n.tieu_de >= dong_dau.len()).then(|| view! { <option value=n.tieu_de.to_string() selected=true>{format!("Dòng {}", n.tieu_de + 1)}</option> })}
                        {dong_dau.into_iter().enumerate().map(|(i, s)| view! { <option value=i.to_string() selected=i == n.tieu_de>{format!("Dòng {}: {s}", i + 1)}</option> }).collect_view()}
                    </select>
                </label>
            })}
            <div class="flex flex-wrap items-center gap-1.5">
                {cot.into_iter().take(COT_HIEN).map(|c| view! { <span class=format!("{NHAN} {XAM} max-w-[14rem] overflow-hidden text-ellipsis")>{c}</span> }).collect_view()}
                {(du > 0).then(|| view! { <span class="text-xs text-ui-muted">{format!("+ {du} cột")}</span> })}
            </div>
            <div class="flex items-center gap-2 text-[0.8125rem]">"Dòng mẫu" <NutAnHien mo=mo /></div>
            <Show when=move || mo.get()>
                <div class="bang-cuon overflow-x-auto">
                    <table class=BANG data-testid="bang-mau">
                        {dau_bang(dau_cot.get_value())}
                        <tbody>{dau.get_value().into_iter().map(|r| view! { <tr>{r.into_iter().map(|c| view! { <td class=TD>{c}</td> }).collect_view()}</tr> }).collect_view()}</tbody>
                    </table>
                </div>
            </Show>
        </section>
    }
}

/// Chọn một tab khi file có nhiều tab.
#[component]
pub(in crate::tool::giao_dien) fn ChonTab(tab: RwSignal<Vec<String>>, ban: Signal<bool>, on_chon: Callback<String>) -> impl IntoView {
    move || tab.with(|t| !t.is_empty()).then(|| view! {
        <div class="flex flex-col gap-1.5" data-testid="chon-tab">
            <span class="text-[0.8125rem] font-semibold">"File có nhiều tab, chọn một tab:"</span>
            <div class="flex flex-wrap gap-1.5">
                {tab.get().into_iter().map(|t| { let g = t.clone(); view! { <button type="button" class=NUT_PHU disabled=move || ban.get() on:click=move |_| on_chon.run(g.clone())>{t}</button> } }).collect_view()}
            </div>
        </div>
    })
}

pub(in crate::tool::giao_dien) fn loi_view(loi: RwSignal<String>) -> impl IntoView {
    move || loi.with(|l| !l.is_empty()).then(|| view! { <p class="m-0 rounded-lg bg-ui-late-bg px-3 py-2 text-[0.8125rem] text-ui-late-ink" role="alert">{loi.get()}</p> })
}

#[component]
fn ThemSheet(id: RwSignal<String>, xong: Callback<()>) -> impl IntoView {
    let (link, loi, tab) = (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new(Vec::new()));
    let doc = Action::new(move |t: &String| {
        let t = t.clone();
        loi.set(String::new());
        async move {
            match tool_cd_them_sheet(id.get_untracked(), link.get_untracked(), t).await {
                Ok(k) if k.ok => xong.run(()),
                Ok(k) if !k.tab.is_empty() => tab.set(k.tab),
                Ok(k) => loi.set(k.message),
                Err(e) => loi.set(err_text(&e)),
            }
        }
    });
    let ban = doc.pending();
    view! {
        <form class=KHUNG data-testid="them-sheet" on:submit=move |ev| { ev.prevent_default(); tab.set(vec![]); doc.dispatch(String::new()); }>
            <TaiKhoanGoogle />
            <label class="flex flex-col gap-1 text-[0.8125rem] font-semibold">"Link Google Sheet"
                <input type="text" id="cd-link" class=O_NHAP placeholder="https://docs.google.com/spreadsheets/d/…" prop:value=move || link.get() on:input=move |ev| link.set(event_target_value(&ev)) />
            </label>
            <ChonTab tab=tab ban=ban.into() on_chon=Callback::new(move |t| { doc.dispatch(t); }) />
            {loi_view(loi)}
            <div><button type="submit" class=NUT_CHINH disabled=move || ban.get() || link.with(|l| l.trim().is_empty())>{move || if ban.get() { "Đang đọc…" } else { "Đọc Sheet" }}</button></div>
        </form>
    }
}

#[component]
fn ThemExcel(id: RwSignal<String>, xong: Callback<()>) -> impl IntoView {
    let file: StoredValue<Option<(Picked, String)>, LocalStorage> = StoredValue::new_local(None);
    let (ten, loi, tab, ban) = (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new(Vec::<String>::new()), RwSignal::new(false));
    let gui = move |t: String| {
        let Some((f, ten_file)) = file.get_value() else { return };
        loi.set(String::new());
        ban.set(true);
        leptos::task::spawn_local(async move {
            let id = id.get_untracked();
            let r = send_fields("/tool/chuyen-doi/tep", &[("phien", &id), ("file_name", &ten_file), ("tab", &t)], &f, 10).await;
            ban.set(false);
            match r {
                Ok((true, ..)) => xong.run(()),
                Ok((_, _, Some(k))) if !k.is_empty() => tab.set(k.lines().map(String::from).collect()),
                Ok((_, m, _)) => loi.set(m),
                Err(m) => loi.set(m),
            }
        });
    };
    view! {
        <div class=KHUNG data-testid="them-excel">
            <p class="m-0 text-[0.8125rem] text-ui-ink">"File Excel tối đa 10 MB. App chỉ đọc nội dung; file trên máy giữ nguyên, kết quả là file Excel mới để tải về."</p>
            <label class="flex flex-col gap-1 text-[0.8125rem] font-semibold">"Chọn file"
                <input type="file" id="cd-tep" accept=".xlsx,.xlsm,.xls,.ods" class="text-[0.8125rem] font-normal" disabled=move || ban.get()
                    on:change=move |ev| if let Some((f, t, _)) = pick(ev) { file.set_value(Some((f, t.clone()))); ten.set(t); tab.set(vec![]); gui(String::new()); } />
            </label>
            {move || ban.get().then(|| view! { <p class="m-0 text-[0.8125rem] text-ui-muted" role="status">{format!("Đang đọc {}…", ten.get())}</p> })}
            <ChonTab tab=tab ban=ban.into() on_chon=Callback::new(gui) />
            {loi_view(loi)}
        </div>
    }
}

#[component]
fn ThemBang(id: RwSignal<String>, xong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let admin = expect_context::<UserContext>().0;
    let moi = RwSignal::new(0);
    let bang = LocalResource::new(move || { moi.track(); tool_cd_cac_bang() });
    let loi = RwSignal::new(String::new());
    let them = Action::new(move |ma: &String| {
        let ma = ma.clone();
        loi.set(String::new());
        async move {
            match tool_cd_them_bang(id.get_untracked(), ma).await {
                Ok(k) if k.ok => xong.run(()),
                Ok(k) => loi.set(k.message),
                Err(e) => loi.set(err_text(&e)),
            }
        }
    });
    let cho_ghi = Action::new(move |x: &(String, bool)| {
        let (ma, co) = x.clone();
        async move {
            if let Err(e) = tool_cd_cho_ghi(ma, co).await {
                toasts.push(false, err_text(&e));
            }
            moi.update(|m| *m += 1);
        }
    });
    view! {
        <div class=KHUNG data-testid="them-bang">
            <p class="m-0 text-[0.8125rem] text-ui-ink">"Bảng của app chỉ đọc. Bảng do tool này tạo thì ghi được khi Admin cho phép."</p>
            {loi_view(loi)}
            <Transition fallback=|| view! { <TableSkeleton /> }>
                {move || Suspend::new(async move {
                    let la_admin = matches!(admin.await, Ok(Some(u)) if u.role == "ADMIN");
                    match bang.await {
                        Ok(b) => view! {
                            <div class="bang-cuon overflow-x-auto">
                                <table class=BANG data-testid="bang-db">
                                    {dau_bang(["Bảng", "Số dòng", "Cho phép ghi", ""].map(String::from).to_vec())}
                                    <tbody>{b.into_iter().map(|b| {
                                        let (ma, ma2, co) = (b.ma.clone(), b.ma.clone(), b.cho_ghi);
                                        let ghi = if !b.tu_tao { view! { <span class="text-ui-muted">"Chỉ đọc"</span> }.into_any() }
                                            else if la_admin { view! { <CongTac on=Signal::stored(co) busy=cho_ghi.pending() label=format!("Cho phép ghi vào {}", b.ten) on_click=Callback::new(move |_| { cho_ghi.dispatch((ma2.clone(), !co)); }) /> }.into_any() }
                                            else { (if co { "Có" } else { "Không" }).into_any() };
                                        view! { <tr>
                                            <td class=TD>{b.ten.clone()}</td>
                                            <td class=TD>{if b.so_dong < 0 { String::new() } else { fmt_int(b.so_dong) }}</td>
                                            <td class=TD>{ghi}</td>
                                            <td class=format!("{TD} text-right")><button type="button" class=NUT_PHU disabled=move || them.pending().get() on:click=move |_| { them.dispatch(ma.clone()); }>"Chọn bảng này"</button></td>
                                        </tr> }
                                    }).collect_view()}</tbody>
                                </table>
                            </div>
                        }.into_any(),
                        Err(e) => view! { <ErrorNotice title="Không tải được danh sách bảng." message=err_text(&e) /> }.into_any(),
                    }
                })}
            </Transition>
        </div>
    }
}
