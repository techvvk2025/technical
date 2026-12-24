//! Tool hỗ trợ › Đổi ID thiết bị (`/tool/doi-ma`): soạn bảng ID mới, tên mới (gợi ý, Excel, Google Sheet, sửa tay), xem trước,
//! đổi một lượt, lịch sử, trả lại như cũ. Phần đã chốt: `docs/giao-dien/tool-ho-tro.md` mục 4.

use leptos::prelude::*;

use super::super::api::*;
use super::super::kieu::KetQua;
use super::super::kieu_doi_ma::*;
use super::chuyen_doi::{loi_view, ChonTab, Hoi, TaiKhoanGoogle, BANG, DO, H2, NHAN, O_NHAP, VANG, XAM, XANH};
use super::{KHUNG, NUT_CHINH, NUT_LOC, NUT_PHU, TD, TH};
use crate::api::export::build;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::gui_tep::{pick, send_fields, Picked};
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, Dialog, DialogActions, ExportButtons, NutAnHien, PhanTrang, CHON};
use crate::state::UserContext;

const XUAT: &str = "/tool/doi-ma/xuat";
const LAN_MOI_TRANG: i64 = 20;
const XEM: [(&str, &str); 4] = [("", "Tất cả"), ("doi", "Có thay đổi"), ("loi", "Lỗi"), ("nhac", "Cần xem")];

#[derive(Clone, Copy)]
struct Ctx {
    loc: RwSignal<LocDoi>,
    /// Trang đang xem; giữ nguyên trong lúc tải lại để không mất chỗ đang gõ
    bang: RwSignal<Option<Result<TrangDoi, String>>>,
    moi: RwSignal<u32>,
    toasts: Toasts,
}

impl Ctx {
    fn xong(&self, k: Result<KetQua, ServerFnError>) -> bool {
        let ok = matches!(&k, Ok(k) if k.ok);
        match k {
            Ok(k) if k.message.is_empty() => {}
            Ok(k) => self.toasts.push(k.ok, k.message),
            Err(e) => self.toasts.push(false, err_text(&e)),
        }
        self.moi.update(|m| *m += 1);
        ok
    }
    fn dem(&self, f: fn(&TrangDoi) -> usize) -> usize {
        self.bang.with(|b| b.as_ref().and_then(|b| b.as_ref().ok()).map(f).unwrap_or_default())
    }
}

fn dau_bang(cot: &'static [&'static str]) -> impl IntoView {
    view! { <thead><tr>{cot.iter().map(|c| view! { <th class=TH>{*c}</th> }).collect_view()}</tr></thead> }
}

#[component]
pub fn DoiMaPage() -> impl IntoView {
    let ctx = Ctx { loc: RwSignal::new(LocDoi { trang: 1, ..Default::default() }), bang: RwSignal::new(None), moi: RwSignal::new(0), toasts: expect_context::<Toasts>() };
    let tai = LocalResource::new(move || { ctx.moi.track(); tool_dm_trang(ctx.loc.get()) });
    Effect::new(move |_| {
        if let Some(r) = tai.get() {
            ctx.bang.set(Some(r.map_err(|e| err_text(&e))));
        }
    });
    let nguoi = expect_context::<UserContext>().0;
    let la_admin = LocalResource::new(move || async move { matches!(nguoi.await, Ok(Some(u)) if u.role == "ADMIN") });
    let admin = Signal::derive(move || la_admin.get().unwrap_or(false));
    // Nguồn đang mở: "" | "excel" | "sheet"
    let them = RwSignal::new("");
    let (hoi_bo, hoi_doi) = (RwSignal::new(false), RwSignal::new(false));
    let goi_y = Action::new(move |_: &()| async move { ctx.xong(tool_dm_goi_y(ctx.loc.get_untracked()).await); });
    let bo_het = Action::new(move |_: &()| async move { ctx.xong(tool_dm_bo_het().await); });
    let lam_tiep = Action::new(move |_: &()| async move { ctx.xong(tool_dm_lam_tiep().await); });
    let mo_them = move |k: &'static str| them.update(|t| *t = if *t == k { "" } else { k });
    let dong_them = Callback::new(move |_| { them.set(""); ctx.moi.update(|m| *m += 1); });
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:px-0 md:pt-3.5" data-testid="tool-doi-ma">
            <h1 class="m-0 text-2xl font-bold md:text-[1.75rem]">"Đổi ID thiết bị"</h1>
            <p class="m-0 rounded-xl border border-ui-line bg-ui-surface p-6 text-center text-sm text-ui-muted md:hidden">"Tool hỗ trợ chỉ dùng trên máy tính."</p>
            <div class="flex flex-col gap-3 max-md:hidden">
                <Show when=move || ctx.bang.with(|b| matches!(b, Some(Ok(t)) if t.do_dang))>
                    <div class="flex items-center justify-between gap-3 rounded-xl border border-ui-line bg-ui-warn-bg px-4 py-3 text-sm text-ui-warn-ink" role="alert" data-testid="do-dang">
                        "Lần đổi trước bị ngắt giữa chừng. Đồng bộ Google Sheet đang tạm dừng cho tới khi làm xong."
                        <Show when=move || admin.get()><button type="button" class=NUT_CHINH disabled=move || lam_tiep.pending().get() on:click=move |_| { lam_tiep.dispatch(()); }>"Làm tiếp"</button></Show>
                    </div>
                </Show>
                <section class=KHUNG>
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <div class="flex flex-wrap items-center gap-1.5">
                            <button type="button" class=NUT_CHINH disabled=move || goi_y.pending().get() on:click=move |_| { goi_y.dispatch(()); }>{move || if goi_y.pending().get() { "Đang gợi ý…" } else { "Gợi ý ID" }}</button>
                            <button type="button" class=NUT_PHU aria-expanded=move || (them.get() == "excel").to_string() on:click=move |_| mo_them("excel")>"Đưa file Excel"</button>
                            <button type="button" class=NUT_PHU aria-expanded=move || (them.get() == "sheet").to_string() on:click=move |_| mo_them("sheet")>"Đưa Google Sheet"</button>
                            <button type="button" class=NUT_PHU disabled=move || ctx.dem(|t| t.so_doi) == 0 on:click=move |_| hoi_bo.set(true)>"Bỏ bảng đang soạn"</button>
                        </div>
                        <ExportButtons path=XUAT feature="tool.doi_ma" query=Signal::stored(String::new()) />
                    </div>
                    <Show when=move || them.get() == "excel"><NhanExcel ctx=ctx xong=dong_them /></Show>
                    <Show when=move || them.get() == "sheet"><NhanSheet ctx=ctx xong=dong_them /></Show>
                    <BoLoc ctx=ctx />
                    <BangSoan ctx=ctx />
                    <div class="flex flex-wrap items-center justify-end gap-2">
                        <Show when=move || ctx.dem(|t| t.so_loi).gt(&0)><span class=format!("{NHAN} {DO}")>{move || format!("{} dòng lỗi", ctx.dem(|t| t.so_loi))}</span></Show>
                        <Show when=move || !admin.get()><span class="text-[0.8125rem] text-ui-muted">"Admin bấm đổi"</span></Show>
                        <button type="button" class=NUT_CHINH data-testid="nut-xem-truoc" disabled=move || !admin.get() || ctx.dem(|t| t.so_doi) == 0 || (ctx.dem(|t| t.so_loi) > 0) on:click=move |_| hoi_doi.set(true)>
                            {move || match ctx.dem(|t| t.so_doi) { 0 => "Xem trước và đổi".to_string(), n => format!("Xem trước và đổi {n} thiết bị") }}
                        </button>
                    </div>
                </section>
                <LichSu ctx=ctx admin=admin />
            </div>
            {move || hoi_bo.get().then(|| view! {
                <Hoi tieu_de="Bỏ bảng đang soạn?" nut="Bỏ bảng" on_close=Callback::new(move |_| hoi_bo.set(false)) on_ok=Callback::new(move |_| { hoi_bo.set(false); bo_het.dispatch(()); })>
                    <p class="m-0 text-sm">"Xóa mọi ID mới, tên mới đang soạn. Thiết bị giữ nguyên."</p>
                </Hoi>
            })}
            {move || hoi_doi.get().then(|| view! { <XemTruoc ctx=ctx mo=hoi_doi /> })}
        </div>
    }
}

#[component]
fn BoLoc(ctx: Ctx) -> impl IntoView {
    let loc = ctx.loc;
    let nhom = Memo::new(move |_| ctx.bang.with(|b| match b { Some(Ok(t)) => t.nhom.clone(), _ => vec![] }));
    let so = move |k: &str| match k { "" => ctx.dem(|t| t.tat_ca), "doi" => ctx.dem(|t| t.so_doi), "loi" => ctx.dem(|t| t.so_loi), _ => ctx.dem(|t| t.so_nhac) };
    view! {
        <div class="flex flex-wrap items-center gap-1.5">
            {XEM.map(|(k, ten)| view! {
                <button type="button" aria-pressed=move || loc.with(|l| l.xem == k).to_string() on:click=move |_| loc.update(|l| (l.xem, l.trang) = (k.into(), 1))
                    class=move || format!("{NUT_LOC} {}", if loc.with(|l| l.xem == k) { "border-ui-accent-2 bg-ui-accent-2 text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })>
                    {move || format!("{ten} {}", so(k))}
                </button>
            }).collect_view()}
            <input type="search" class=O_NHAP placeholder="Tìm ID, tên, vị trí" aria-label="Tìm" on:change=move |ev| loc.update(|l| (l.tim, l.trang) = (event_target_value(&ev), 1)) />
            <select class=CHON aria-label="Nhóm thiết bị" on:change=move |ev| loc.update(|l| (l.nhom, l.trang) = (event_target_value(&ev), 1))>
                <option value="">"Mọi nhóm"</option>
                {move || nhom.get().into_iter().map(|n| { let c = loc.with_untracked(|l| l.nhom == n); view! { <option value=n.clone() selected=c>{n.clone()}</option> } }).collect_view()}
            </select>
        </div>
    }
}

#[component]
fn BangSoan(ctx: Ctx) -> impl IntoView {
    let sua = Action::new(move |(id, ma, ten): &(String, String, String)| {
        let f = tool_dm_sua(id.clone(), ma.clone(), ten.clone());
        async move { ctx.xong(f.await); }
    });
    // Khóa theo thiết bị: lưu một ô thì chỉ đổi chữ trong dòng, con trỏ vẫn ở ô đang gõ
    let khoa = Memo::new(move |_| ctx.bang.with(|b| match b { Some(Ok(t)) => t.dong.iter().map(|d| d.id.clone()).collect::<Vec<_>>(), _ => vec![] }));
    let trang_thai = Memo::new(move |_| ctx.bang.with(|b| match b { None => 0, Some(Err(_)) => 1, Some(Ok(t)) if t.dong.is_empty() => 2, _ => 3 }));
    let tong = Memo::new(move |_| ctx.dem(|t| t.tong));
    move || match trang_thai.get() {
        0 => view! { <TableSkeleton /> }.into_any(),
        1 => { let m = ctx.bang.with(|b| match b { Some(Err(m)) => m.clone(), _ => String::new() }); view! { <ErrorNotice title="Không tải được danh sách thiết bị." message=m /> }.into_any() }
        2 => view! { <p class="m-0 py-4 text-center text-sm text-ui-muted">"Không có thiết bị nào."</p> }.into_any(),
        _ => view! {
            <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-doi-ma">
                {dau_bang(&["ID đang dùng", "Tên đang dùng", "ID mới", "Tên mới", ""])}
                <tbody><For each=move || khoa.get() key=|id| id.clone() children=move |id| {
                    let k = id.clone();
                    let d = Memo::new(move |truoc: Option<&DongDoi>| ctx.bang.with(|b| match b { Some(Ok(t)) => t.dong.iter().find(|x| x.id == k).cloned(), _ => None }).or_else(|| truoc.cloned()).unwrap_or_default());
                    let id = StoredValue::new(id);
                    let khong_doi = d.get_untracked();
                    view! { <tr>
                        <td class=format!("{TD} whitespace-nowrap font-mono")>{move || d.with(|d| d.ma.clone())}</td>
                        <td class=TD><div>{khong_doi.ten.clone()}</div><div class="text-xs text-ui-muted">{[khong_doi.nhom.clone(), khong_doi.vi_tri.clone()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")}</div></td>
                        <td class=TD><input type="text" maxlength="32" class=format!("{O_NHAP} w-48 font-mono uppercase placeholder:font-sans placeholder:normal-case") aria-label=format!("ID mới của {}", khong_doi.ma) placeholder="Giữ nguyên"
                            prop:value=move || d.with(|d| d.ma_moi.clone()) on:change=move |ev| { sua.dispatch((id.get_value(), event_target_value(&ev), d.with_untracked(|d| d.ten_moi.clone()))); } /></td>
                        <td class=TD><input type="text" maxlength="200" class=format!("{O_NHAP} w-full min-w-56") aria-label=format!("Tên mới của {}", khong_doi.ma) placeholder="Giữ nguyên"
                            prop:value=move || d.with(|d| d.ten_moi.clone()) on:change=move |ev| { sua.dispatch((id.get_value(), d.with_untracked(|d| d.ma_moi.clone()), event_target_value(&ev))); } /></td>
                        <td class=format!("{TD} min-w-44 text-xs")>{move || d.with(|d| if !d.loi.is_empty() {
                            Some(view! { <span class="rounded-md bg-ui-count-3-bg px-2 py-1 font-semibold text-ui-count-3-ink" role="alert">{d.loi.clone()}</span> })
                        } else {
                            (!d.nhac.is_empty()).then(|| view! { <span class="rounded-md bg-ui-count-2-bg px-2 py-1 font-semibold text-ui-count-2-ink" role="note">{d.nhac.clone()}</span> })
                        })}</td>
                    </tr> }
                } /></tbody>
            </table></div>
            {move || view! { <PhanTrang trang=ctx.loc.with(|l| l.trang.max(1)) as i64 tong=tong.get().div_ceil(MOI_TRANG) as i64 on_toi=Callback::new(move |t: i64| ctx.loc.update(|l| l.trang = t.max(1) as usize)) /> }}
        }.into_any(),
    }
}

const COT_CAN: &str = "Bảng có cột “ID cũ” và cột “ID mới” hoặc “Tên mới”. Ô trống thì giữ nguyên.";

#[component]
fn NhanExcel(ctx: Ctx, xong: Callback<()>) -> impl IntoView {
    let file: StoredValue<Option<(Picked, String)>, LocalStorage> = StoredValue::new_local(None);
    let (loi, tab, ban) = (RwSignal::new(String::new()), RwSignal::new(Vec::<String>::new()), RwSignal::new(false));
    let gui = move |t: String| {
        let Some((f, ten)) = file.get_value() else { return };
        loi.set(String::new());
        ban.set(true);
        leptos::task::spawn_local(async move {
            let r = send_fields("/tool/doi-ma/tep", &[("file_name", &ten), ("tab", &t)], &f, 10).await;
            ban.set(false);
            match r {
                Ok((true, m, _)) => { ctx.toasts.push(true, m); xong.run(()); }
                Ok((_, _, Some(k))) if !k.is_empty() => tab.set(k.lines().map(String::from).collect()),
                Ok((_, m, _)) | Err(m) => loi.set(m),
            }
        });
    };
    view! {
        <div class=KHUNG data-testid="doi-ma-excel">
            <p class="m-0 text-[0.8125rem]">{COT_CAN}</p>
            <input type="file" aria-label="Chọn file Excel" accept=".xlsx,.xlsm,.xls,.ods" class="text-[0.8125rem]" disabled=move || ban.get()
                on:change=move |ev| if let Some((f, t, _)) = pick(ev) { file.set_value(Some((f, t))); tab.set(vec![]); gui(String::new()); } />
            {move || ban.get().then(|| view! { <p class="m-0 text-[0.8125rem] text-ui-muted" role="status">"Đang đọc…"</p> })}
            <ChonTab tab=tab ban=ban.into() on_chon=Callback::new(gui) />
            {loi_view(loi)}
        </div>
    }
}

#[component]
fn NhanSheet(ctx: Ctx, xong: Callback<()>) -> impl IntoView {
    let (link, loi, tab) = (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new(Vec::<String>::new()));
    let doc = Action::new(move |t: &String| {
        let t = t.clone();
        loi.set(String::new());
        async move {
            match tool_dm_sheet(link.get_untracked(), t).await {
                Ok(k) if k.ok => { ctx.toasts.push(true, k.message); xong.run(()); }
                Ok(k) if !k.tab.is_empty() => tab.set(k.tab),
                Ok(k) => loi.set(k.message),
                Err(e) => loi.set(err_text(&e)),
            }
        }
    });
    let ban = doc.pending();
    view! {
        <form class=KHUNG data-testid="doi-ma-sheet" on:submit=move |ev| { ev.prevent_default(); tab.set(vec![]); doc.dispatch(String::new()); }>
            <p class="m-0 text-[0.8125rem]">{COT_CAN}</p>
            <TaiKhoanGoogle />
            <input type="text" class=O_NHAP aria-label="Link Google Sheet" placeholder="https://docs.google.com/spreadsheets/d/…" prop:value=move || link.get() on:input=move |ev| link.set(event_target_value(&ev)) />
            <ChonTab tab=tab ban=ban.into() on_chon=Callback::new(move |t| { doc.dispatch(t); }) />
            {loi_view(loi)}
            <div><button type="submit" class=NUT_CHINH disabled=move || ban.get() || link.with(|l| l.trim().is_empty())>{move || if ban.get() { "Đang đọc…" } else { "Đọc Sheet" }}</button></div>
        </form>
    }
}

#[component]
fn XemTruoc(ctx: Ctx, mo: RwSignal<bool>) -> impl IntoView {
    let xem = LocalResource::new(tool_dm_xem);
    let chay = Action::new(move |dau: &String| {
        let f = tool_dm_chay(dau.clone());
        async move { if ctx.xong(f.await) { mo.set(false); } else { xem.refetch(); } }
    });
    let ban = chay.pending();
    let dong = |ten: &'static str, so: String| view! { <div class="flex items-baseline justify-between gap-4 border-b border-ui-line-soft py-1.5"><span>{ten}</span><b class="text-right">{so}</b></div> };
    view! {
        <Dialog title="Đổi ID, tên thiết bị?" on_close=Callback::new(move |_| if !ban.get_untracked() { mo.set(false) })>
            <div class="flex flex-col gap-3 px-5 pb-5 pt-4 text-sm text-ui-ink" data-testid="xem-truoc-doi-ma">
                {move || match xem.get() {
                    None => view! { <TableSkeleton /> }.into_any(),
                    Some(Err(e)) => view! { <ErrorNotice title="Không xem trước được." message=err_text(&e) /> }.into_any(),
                    Some(Ok(x)) => {
                        let (chan, dau) = (x.chan.clone(), x.dau.clone());
                        let khong_chan = chan.is_empty();
                        view! {
                            <div>
                                {dong("Đổi ID", format!("{} thiết bị", x.so_ma))}
                                {dong("Đổi tên", format!("{} thiết bị", x.so_ten))}
                                {dong("Lịch sử bảo trì theo ID mới", format!("{} lần", x.bao_tri))}
                                {dong("Lịch sử sửa chữa theo ID mới", format!("{} lần", x.sua_chua))}
                                {dong("Ảnh thiết bị", x.anh.to_string())}
                                {dong("Mã QR (tem cũ vẫn quét được)", x.qr.to_string())}
                                {dong("Google Sheet chờ duyệt ghi", if x.sheet.is_empty() { "Không có".into() } else { x.sheet.join(", ") })}
                            </div>
                            {(!khong_chan).then(|| view! { <p class="m-0 rounded-lg bg-ui-late-bg px-3 py-2 text-[0.8125rem] text-ui-late-ink" role="alert">{chan}</p> })}
                            <DialogActions>
                                <button type="button" class=NUT_PHU disabled=move || ban.get() on:click=move |_| mo.set(false)>"Đóng"</button>
                                <button type="button" class=NUT_CHINH data-testid="nut-dong-y" disabled=move || ban.get() || !khong_chan on:click=move |_| { chay.dispatch(dau.clone()); }>{move || if ban.get() { "Đang đổi…" } else { "Đồng ý và đổi" }}</button>
                            </DialogActions>
                        }.into_any()
                    }
                }}
            </div>
        </Dialog>
    }
}

#[component]
fn LichSu(ctx: Ctx, admin: Signal<bool>) -> impl IntoView {
    let (mo, trang, lan) = (RwSignal::new(false), RwSignal::new(1i64), RwSignal::new(None::<LanDoi>));
    let ds = LocalResource::new(move || { ctx.moi.track(); tool_dm_lich_su(trang.get()) });
    let hoi = RwSignal::new(None::<LanDoi>);
    let tra = Action::new(move |id: &String| { let f = tool_dm_tra_lai(id.clone()); async move { ctx.xong(f.await); } });
    view! {
        <section class=KHUNG data-testid="lich-su-doi-ma">
            <div class="flex items-center gap-2"><h2 class=H2>"Lịch sử"</h2><NutAnHien mo=mo /></div>
            <Show when=move || mo.get()>
                {move || match ds.get() {
                    None => view! { <TableSkeleton /> }.into_any(),
                    Some(Err(e)) => view! { <ErrorNotice title="Không tải được lịch sử." message=err_text(&e) /> }.into_any(),
                    Some(Ok((0, _))) => view! { <p class="m-0 text-[0.8125rem] text-ui-muted">"Chưa đổi lần nào."</p> }.into_any(),
                    Some(Ok((tong, v))) => view! {
                        <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-lan-doi-ma">
                            {dau_bang(&["Lúc", "Người đổi", "Đổi ID", "Đổi tên", "", ""])}
                            <tbody>{v.into_iter().map(|l| {
                                let (l1, l2) = (l.clone(), l.clone());
                                let nut_tra = l.xong && !l.tra_lai && !l.da_tra_lai;
                                view! { <tr>
                                    <td class=format!("{TD} whitespace-nowrap")>{l.luc.clone()}</td><td class=TD>{l.nguoi.clone()}</td>
                                    <td class=TD>{l.so_ma}</td><td class=TD>{l.so_ten}</td>
                                    <td class=TD>
                                        {if !l.xong { view! { <span class=format!("{NHAN} {VANG}")>"Dở dang"</span> } } else if l.tra_lai { view! { <span class=format!("{NHAN} {VANG}")>"Trả lại như cũ"</span> } } else if l.da_tra_lai { view! { <span class=format!("{NHAN} {XAM}")>"Đã trả lại"</span> } } else { view! { <span class=format!("{NHAN} {XANH}")>"Xong"</span> } }}
                                    </td>
                                    <td class=format!("{TD} whitespace-nowrap text-right")>
                                        <button type="button" class=NUT_PHU on:click=move |_| lan.set(Some(l1.clone()))>"Xem"</button>
                                        <Show when=move || nut_tra && admin.get()>{ let l = l2.clone(); view! { <button type="button" class=format!("{NUT_PHU} ml-1.5") disabled=move || tra.pending().get() on:click=move |_| hoi.set(Some(l.clone()))>"Trả lại như cũ"</button> } }</Show>
                                    </td>
                                </tr> }
                            }).collect_view()}</tbody>
                        </table></div>
                        <PhanTrang trang=trang.get_untracked() tong=(tong + LAN_MOI_TRANG - 1) / LAN_MOI_TRANG on_toi=Callback::new(move |t: i64| trang.set(t.max(1))) />
                    }.into_any(),
                }}
            </Show>
            {move || lan.get().map(|l| view! { <MotLan l=l dong=Callback::new(move |_| lan.set(None)) /> })}
            {move || hoi.get().map(|l| { let id = l.id.clone(); view! {
                <Hoi tieu_de="Trả lại như cũ?" nut="Trả lại" on_close=Callback::new(move |_| hoi.set(None)) on_ok=Callback::new(move |_| { hoi.set(None); tra.dispatch(id.clone()); })>
                    <p class="m-0 text-sm">{format!("ID, tên của lần đổi lúc {} quay về như trước. Thiết bị đã đổi tiếp sau đó thì giữ nguyên.", l.luc)}</p>
                </Hoi>
            } })}
        </section>
    }
}

#[component]
fn MotLan(l: LanDoi, dong: Callback<()>) -> impl IntoView {
    let id = l.id.clone();
    let ds = LocalResource::new(move || tool_dm_mot_lan(id.clone()));
    let q = build(&[("lan", l.id.clone())]);
    // Lần đổi lớn: chỉ vẽ phần đầu, tải file để xem hết
    const VE: usize = 200;
    let giu = || view! { <span class="font-sans text-ui-muted">"Giữ nguyên"</span> }.into_any();
    view! {
        <Dialog title=format!("Lần đổi lúc {}", l.luc) on_close=dong size=crate::components::ui::DialogSize::Wide>
            <div class="flex flex-col gap-2 px-5 pb-5 pt-4 text-ui-ink">
                <div class="flex justify-end"><ExportButtons path=XUAT feature="tool.doi_ma" query=Signal::stored(q) /></div>
                {move || match ds.get() {
                    None => view! { <TableSkeleton /> }.into_any(),
                    Some(Err(e)) => view! { <ErrorNotice title="Không tải được." message=err_text(&e) /> }.into_any(),
                    Some(Ok(v)) => { let con = v.len().saturating_sub(VE); view! {
                        <div class="bang-cuon max-h-[60vh] overflow-auto"><table class=BANG data-testid="mot-lan-doi-ma">
                            {dau_bang(&["ID cũ", "ID mới", "Tên cũ", "Tên mới"])}
                            <tbody>{v.into_iter().take(VE).map(|d| { let (ma, ten) = (d.ma_cu != d.ma_moi, d.ten_cu != d.ten_moi); view! { <tr>
                                <td class=format!("{TD} font-mono")>{d.ma_cu}</td><td class=format!("{TD} font-mono")>{if ma { view! { <b>{d.ma_moi}</b> }.into_any() } else { giu() }}</td>
                                <td class=TD>{d.ten_cu}</td><td class=TD>{if ten { view! { <b>{d.ten_moi}</b> }.into_any() } else { giu() }}</td>
                            </tr> } }).collect_view()}</tbody>
                        </table></div>
                        {(con > 0).then(|| view! { <p class="m-0 text-[0.8125rem] text-ui-muted">{format!("Còn {con} dòng, tải Excel để xem hết.")}</p> })}
                    }.into_any() }
                }}
            </div>
        </Dialog>
    }
}
