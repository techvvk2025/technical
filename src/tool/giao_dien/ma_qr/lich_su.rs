//! Lịch sử mã đã tạo (`/tool/lich-su-ma-qr[?tab=quet|in]`): các bản của mẫu, các lần quét, các lần in và tải.

use std::future::Future;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use super::*;
use crate::components::ui::{DateInput, NutAnHien, PhanTrang};

const TAB: [(&str, &str); 3] = [("", "Tạo tool"), ("quet", "Quét mã"), ("in", "In tem / tải ảnh")];

/// Dữ liệu của một tab; chỉ tải khi tab đang mở.
fn tai<T, F>(co: impl Fn() -> bool + Copy + Send + Sync + 'static, loc: RwSignal<LocQr>, ham: fn(LocQr) -> F) -> Resource<Result<TrangLs<T>, ServerFnError>>
where
    T: Clone + Default + Send + Sync + serde::Serialize + serde::de::DeserializeOwned + 'static,
    F: Future<Output = Result<TrangLs<T>, ServerFnError>> + Send + 'static,
{
    Resource::new(move || co().then(|| loc.get()), move |l| async move { match l { Some(l) => ham(l).await, None => Ok(TrangLs::default()) } })
}

#[component]
pub fn LichSuMaQrPage() -> impl IntoView {
    let q = use_query_map();
    let tab = Memo::new(move |_| q.with(|m| m.get("tab")).and_then(|t| TAB.iter().find(|x| x.0 == t)).map_or("", |x| x.0));
    let loc = RwSignal::new(LocQr { trang: 1, ..Default::default() });
    let (tu, den) = (RwSignal::new(String::new()), RwSignal::new(String::new()));
    let mo = RwSignal::new(false);
    Effect::new(move |truoc: Option<&'static str>| {
        let nay = tab.get();
        if truoc.is_some_and(|t| t != nay) {
            tu.set(String::new());
            den.set(String::new());
            loc.set(LocQr { trang: 1, ..Default::default() });
            mo.set(false);
        }
        nay
    });
    Effect::new(move |truoc: Option<(String, String)>| {
        let nay = (tu.get(), den.get());
        if truoc.is_some_and(|t| t != nay) {
            loc.update(|l| (l.tu, l.den, l.trang) = (nay.0.clone(), nay.1.clone(), 1));
        }
        nay
    });
    let ban = tai(move || tab.get().is_empty(), loc, tool_qr_ls_ban);
    let quet = tai(move || tab.get() == "quet", loc, tool_qr_ls_quet);
    let lan_in = tai(move || tab.get() == "in", loc, tool_qr_ls_in);

    let nut_tab = TAB.map(|(k, t)| {
        let h = if k.is_empty() { HREF_LS.to_string() } else { format!("{HREF_LS}?tab={k}") };
        view! {
            <a href=h aria-current=move || (tab.get() == k).then_some("page")
                class=move || format!("{NUT_LOC} {NUT_LINK} {}", if tab.get() == k { "border-ui-accent-2 bg-ui-accent-2 text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })>{t}</a>
        }
    });
    let loi = |e: &ServerFnError| view! { <ErrorNotice title="Không tải được lịch sử." message=err_text(e) /> }.into_any();
    let than = view! {
        <div class="flex flex-wrap gap-1.5">{nut_tab.collect_view()}</div>
        <section class=KHUNG>
            <Transition fallback=|| view! { <TableSkeleton /> }>
                {move || Suspend::new(async move {
                    match tab.get() {
                        "quet" => match quet.await {
                            Ok(t) => view! { <Loc loc=loc mau=t.mau nguoi=t.nguoi nhan_nguoi="Mọi người quét" tu=tu den=den /> <BangQuet dong=t.dong tong=t.tong loc=loc mo=mo /> }.into_any(),
                            Err(e) => loi(&e),
                        },
                        "in" => match lan_in.await {
                            Ok(t) => view! { <Loc loc=loc mau=t.mau nguoi=t.nguoi nhan_nguoi="Mọi người in" tu=tu den=den /> <BangIn dong=t.dong tong=t.tong loc=loc mo=mo /> }.into_any(),
                            Err(e) => loi(&e),
                        },
                        _ => match ban.await {
                            Ok(t) => view! { <Loc loc=loc mau=t.mau nguoi=t.nguoi nhan_nguoi="Mọi người làm" tu=tu den=den /> <BangBan dong=t.dong tong=t.tong loc=loc mo=mo /> }.into_any(),
                            Err(e) => loi(&e),
                        },
                    }
                })}
            </Transition>
        </section>
    };
    khung(|| "Lịch sử mã đã tạo", ().into_any(), than.into_any())
}

#[component]
fn Loc(loc: RwSignal<LocQr>, mau: Vec<(String, String)>, nguoi: Vec<String>, nhan_nguoi: &'static str, tu: RwSignal<String>, den: RwSignal<String>) -> impl IntoView {
    let nay = loc.get_untracked();
    view! {
        <div class="flex flex-wrap items-center gap-1.5">
            <select class=CHON aria-label="Mẫu" on:change=move |ev| loc.update(|l| (l.mau, l.trang) = (event_target_value(&ev), 1))>
                <option value="">"Mọi mẫu"</option>
                {mau.into_iter().map(|(id, t)| { let c = id == nay.mau; view! { <option value=id selected=c>{t}</option> } }).collect_view()}
            </select>
            <select class=CHON aria-label=nhan_nguoi on:change=move |ev| loc.update(|l| (l.nguoi, l.trang) = (event_target_value(&ev), 1))>
                <option value="">{nhan_nguoi}</option>
                {nguoi.into_iter().map(|n| { let c = n == nay.nguoi; view! { <option value=n.clone() selected=c>{n.clone()}</option> } }).collect_view()}
            </select>
            <label class="flex items-center gap-1.5 text-[0.8125rem]">"Từ" <DateInput value=tu id="qr-tu" /></label>
            <label class="flex items-center gap-1.5 text-[0.8125rem]">"đến" <DateInput value=den id="qr-den" /></label>
        </div>
    }
}

fn dem(tong: i64, don_vi: &'static str, mo: RwSignal<bool>) -> impl IntoView {
    view! { <div class="flex items-center gap-2 text-[0.8125rem]"><span class="font-semibold" data-testid="dem-ls">{if tong == 0 { "Chưa có gì.".to_string() } else { format!("{tong} {don_vi}") }}</span>{(tong > 0).then(|| view! { <NutAnHien mo=mo /> })}</div> }
}

fn trang(loc: RwSignal<LocQr>, tong: i64) -> impl IntoView {
    view! { <PhanTrang trang=loc.with_untracked(|l| l.trang.max(1)) tong=(tong as usize).div_ceil(MOI_TRANG) as i64 on_toi=Callback::new(move |t: i64| loc.update(|l| l.trang = t.max(1))) /> }
}

fn cot(c: &[&str]) -> impl IntoView {
    dau_bang(c.iter().map(|s| s.to_string()).collect())
}

#[component]
fn BangQuet(dong: Vec<LanQuet>, tong: i64, loc: RwSignal<LocQr>, mo: RwSignal<bool>) -> impl IntoView {
    let dong = StoredValue::new(dong);
    view! {
        {dem(tong, "lần quét", mo)}
        <Show when=move || mo.get() && (tong > 0)>
            <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-quet">
                {cot(&["Lúc", "Người quét", "Mã", "Tên", "Mẫu"])}
                <tbody>{dong.get_value().into_iter().map(|d| view! { <tr>
                    <td class=format!("{TD} whitespace-nowrap")>{d.luc}</td><td class=TD>{d.nguoi}</td><td class=format!("{TD} break-all font-semibold")>{d.ma}</td><td class=TD>{d.ten}</td><td class=TD>{d.mau}</td>
                </tr> }).collect_view()}</tbody>
            </table></div>
            {trang(loc, tong)}
        </Show>
    }
}

#[component]
fn BangIn(dong: Vec<LanIn>, tong: i64, loc: RwSignal<LocQr>, mo: RwSignal<bool>) -> impl IntoView {
    let dong = StoredValue::new(dong);
    let xem = RwSignal::new(String::new());
    view! {
        {dem(tong, "lần", mo)}
        <Show when=move || mo.get() && (tong > 0)>
            <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-in">
                {cot(&["Lúc", "Người làm", "Việc", "Mẫu", "Cài đặt", "Đọc lại đúng", ""])}
                <tbody>{dong.get_value().into_iter().map(|d| {
                    let (a, b, c) = (d.id.clone(), d.id.clone(), d.id.clone());
                    let ma = StoredValue::new(d.ma);
                    view! {
                        <tr>
                            <td class=format!("{TD} whitespace-nowrap")>{d.luc}</td><td class=TD>{d.nguoi}</td><td class=TD><span class=format!("{NHAN} {XAM}")>{ten_viec(&d.viec)}</span></td><td class=TD>{d.mau}</td><td class=TD>{d.cai_dat}</td>
                            <td class=format!("{TD} font-semibold")>{format!("{0}/{0} mã", d.so_ma)}</td>
                            <td class=format!("{TD} text-right")><button type="button" class=NUT_PHU on:click=move |_| xem.update(|x| *x = if *x == a { String::new() } else { a.clone() })>{move || if xem.with(|x| *x == b) { "Ẩn mã" } else { "Xem mã" }}</button></td>
                        </tr>
                        {move || xem.with(|x| *x == c).then(|| view! {
                            <tr><td colspan="7" class=format!("{TD} bg-ui-accent-bg-soft")><div class="flex max-h-60 flex-wrap gap-1.5 overflow-y-auto" data-testid="cac-ma-in">
                                {ma.get_value().into_iter().map(|m| view! { <span class=format!("{NHAN} {XANH}")>{format!("✓ {m}")}</span> }).collect_view()}
                            </div></td></tr>
                        })}
                    }
                }).collect_view()}</tbody>
            </table></div>
            {trang(loc, tong)}
        </Show>
    }
}

#[component]
fn BangBan(dong: Vec<BanMau>, tong: i64, loc: RwSignal<LocQr>, mo: RwSignal<bool>) -> impl IntoView {
    let dong = StoredValue::new(dong);
    // Các bản đang xem: một bản = xem chi tiết, hai bản = so chỗ khác nhau
    let chon = RwSignal::new(Vec::<(String, i32)>::new());
    view! {
        {dem(tong, "bản", mo)}
        <Show when=move || mo.get() && (tong > 0)>
            <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-ban">
                {cot(&["Xem / so", "Lúc", "Người làm", "Việc", "Mẫu", "Bản", ""])}
                <tbody>{dong.get_value().into_iter().map(|d| {
                    let k = StoredValue::new((d.mau.clone(), d.ban));
                    let co = move || chon.with(|c| k.with_value(|k| c.contains(k)));
                    let ban = d.ban.to_string();
                    let sao = href(&[("tao", "1"), ("tu", &d.mau), ("ban", &ban)]);
                    let phuc = StoredValue::new((sao, href(&[("sua", &d.mau), ("ban", &ban)])));
                    let viec = if d.tu_ban.is_empty() { ten_viec(&d.viec).to_string() } else { format!("{} từ {}", ten_viec(&d.viec), d.tu_ban) };
                    view! {
                        <tr class=move || if co() { "bg-ui-accent-bg-soft" } else { "" }>
                            <td class=TD><input type="checkbox" class="size-4 align-middle" aria-label=format!("Xem {} bản {}", d.ten, d.ban) prop:checked=co
                                on:change=move |ev| { let them = event_target_checked(&ev); chon.update(|c| { let k = k.get_value(); c.retain(|x| *x != k); if them { if c.len() == 2 { c.remove(0); } c.push(k); } }) } /></td>
                            <td class=format!("{TD} whitespace-nowrap")>{d.luc}</td><td class=TD>{d.nguoi}</td><td class=TD>{viec}</td><td class=format!("{TD} font-semibold")>{d.ten}</td><td class=TD>{d.ban}</td>
                            <td class=format!("{TD} whitespace-nowrap text-right")>
                                <TheoQuyen feature=SUA>
                                    <a class=format!("{NUT_PHU} {NUT_LINK} mr-1.5") href=phuc.with_value(|p| p.0.clone())>"Tạo bản sao"</a>
                                    <a class=format!("{NUT_PHU} {NUT_LINK}") href=phuc.with_value(|p| p.1.clone())>"Khôi phục"</a>
                                </TheoQuyen>
                            </td>
                        </tr>
                    }
                }).collect_view()}</tbody>
            </table></div>
            {trang(loc, tong)}
            {move || {
                let ban: Vec<BanMau> = chon.with(|c| dong.with_value(|d| d.iter().filter(|b| c.contains(&(b.mau.clone(), b.ban))).cloned().collect()));
                (!ban.is_empty()).then(|| view! { <SoBan ban=ban /> })
            }}
        </Show>
    }
}

/// Cài đặt của một bản, hoặc hai bản cạnh nhau với chỗ khác nhau tô nổi.
#[component]
fn SoBan(mut ban: Vec<BanMau>) -> impl IntoView {
    ban.reverse(); // bản cũ bên trái
    let ten: Vec<String> = std::iter::once("Cài đặt".to_string()).chain(ban.iter().map(|b| format!("{}, bản {} ({})", b.ten, b.ban, b.luc))).collect();
    let cot: Vec<_> = ban.iter().map(BanMau::cac_dong).collect();
    let khac = |i: usize| cot.len() == 2 && cot[0][i].1 != cot[1][i].1;
    let so_khac = (0..cot[0].len()).filter(|i| khac(*i)).count();
    view! {
        <div class="flex flex-col gap-1.5 pt-2" data-testid="so-ban">
            <h2 class=H2>{match (cot.len(), so_khac) { (1, _) => "Cài đặt của bản".to_string(), (_, 0) => "Hai bản giống nhau".to_string(), (_, n) => format!("Hai bản khác nhau {n} chỗ") }}</h2>
            <div class="overflow-x-auto"><table class=BANG>
                {dau_bang(ten)}
                <tbody>{(0..cot[0].len()).map(|i| view! {
                    <tr class=if khac(i) { "bg-ui-count-2-bg" } else { "" }>
                        <td class=format!("{TD} font-semibold")>{cot[0][i].0}</td>
                        {cot.iter().map(|c| view! { <td class=format!("{TD} break-words")>{c[i].1.clone()}</td> }).collect_view()}
                    </tr>
                }).collect_view()}</tbody>
            </table></div>
        </div>
    }
}
