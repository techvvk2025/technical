//! Bước 3: giống, gần giống, chỉ có ở một bên; người dùng quyết từng dòng gần giống.

use leptos::prelude::*;

use super::*;
use crate::components::ui::{NutAnHien, PhanTrang, StatTile};

#[component]
pub(super) fn SoSanh(p: Phien, ctx: Ctx) -> impl IntoView {
    let p = StoredValue::new(p);
    // Bảng dài thu gọn khi mở trang; bấm một ô số thì mở nhóm đó
    let mo = RwSignal::new(false);
    view! {
        <div class="flex flex-col gap-3" data-testid="buoc-3">
            <ChonPhu p=p.get_value() ctx=ctx />
            <Transition fallback=|| view! { <TableSkeleton /> }>
                {move || Suspend::new(async move {
                    match ctx.so.await {
                        Ok(Some(s)) if !s.du => thieu("Chưa khớp đủ cột để nhận ra từng món. Quay lại bước Khớp cột."),
                        Ok(Some(s)) => view! { <Xem s=s p=p.get_value() ctx=ctx mo=mo /> }.into_any(),
                        Ok(None) => view! { <TableSkeleton /> }.into_any(),
                        Err(e) => view! { <ErrorNotice title="Không so sánh được." message=err_text(&e) /> }.into_any(),
                    }
                })}
            </Transition>
        </div>
    }
}

#[component]
fn Xem(s: SoXem, p: Phien, ctx: Ctx, mo: RwSignal<bool>) -> impl IntoView {
    let l = ctx.loc.get_untracked();
    let nhom = l.nhom;
    let o = NhomXem::ALL.into_iter().zip(s.dem).map(|(n, d)| {
        let ten = if n == NhomXem::GanGiong && s.chua_duyet > 0 { format!("{} · còn {} chưa duyệt", n.ten(), s.chua_duyet) } else { n.ten().to_string() };
        view! {
            <button type="button" class=format!("cursor-pointer rounded-xl border-0 bg-transparent p-0 text-left text-ui-ink {}", if n == nhom { "ring-2 ring-ui-accent-2 ring-offset-2" } else { "" }) aria-pressed=(n == nhom).to_string() data-testid="o-nhom"
                on:click=move |_| { mo.set(true); if n != nhom { ctx.loc.update(|l| { l.nhom = n; l.trang = 1; l.ly_do.clear(); }) } }>
                <StatTile label=ten value=d as i64 class="h-full" />
            </button>
        }
    }).collect_view();
    let ly_do = s.ly_do.clone();
    let dang_loc = l.ly_do.clone();
    let gui = l.ly_do.clone();
    let tong = s.tong;
    let co_duyet = nhom == NhomXem::GanGiong && s.chua_duyet > 0;
    let s = StoredValue::new(s);
    let p = StoredValue::new(p);
    view! {
        <div class="grid grid-cols-4 gap-3">{o}</div>
        <section class=KHUNG>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="flex items-center gap-2"><h2 class=H2>{format!("{} {tong}", nhom.ten())}</h2><NutAnHien mo=mo /></div>
                {(nhom == NhomXem::GanGiong).then(|| view! {
                    <div class="flex flex-wrap items-center gap-1.5">
                        <select class=format!("{CHON} max-w-[24rem]!") aria-label="Lý do" on:change=move |ev| ctx.loc.update(|l| { l.ly_do = event_target_value(&ev); l.trang = 1; })>
                            <option value="">"Lý do: tất cả"</option>
                            {ly_do.into_iter().map(|t| { let c = t == dang_loc; view! { <option value=t.clone() selected=c>{t.clone()}</option> } }).collect_view()}
                        </select>
                        <button type="button" class=NUT_PHU disabled=!co_duyet data-testid="duyet-het" on:click=move |_| ctx.lenh(Lenh::QuyetHet(ctx.phu.get_untracked(), gui.clone()))>"Cùng món hết nhóm đang lọc"</button>
                    </div>
                })}
            </div>
            <Show when=move || mo.get()>
                <BangDong s=s.get_value() nhom=nhom p=p.get_value() ctx=ctx />
                <PhanTrang trang=ctx.loc.with_untracked(|l| l.trang.max(1)) as i64 tong=tong.div_ceil(MOI_TRANG) as i64 on_toi=Callback::new(move |t: i64| ctx.loc.update(|l| l.trang = t.max(1) as usize)) />
            </Show>
        </section>
        {tiep(4)}
    }
}

/// Các ô của một dòng: ô đầu là tên, các ô sau nhỏ hơn; ô khác nhau tô vàng.
fn mot_ben(o: &[String], khac: &[bool]) -> AnyView {
    if o.iter().all(String::is_empty) {
        return view! { <span class="text-ui-muted">"—"</span> }.into_any();
    }
    let chu = |i: usize| {
        let k = khac.get(i).copied().unwrap_or(false);
        let s = if o[i].is_empty() && k { "trống".to_string() } else { o[i].clone() };
        if k { view! { <mark class="rounded-[3px] bg-[#ffe08a] px-0.5 text-ui-ink">{s}</mark> }.into_any() } else { s.into_any() }
    };
    let sau = (1..o.len()).filter(|&i| !o[i].is_empty() || khac.get(i).copied().unwrap_or(false)).map(|i| view! { <span>{chu(i)}</span> }).collect_view();
    view! { <div>{chu(0)}</div><div class="flex flex-wrap gap-x-2 text-xs text-ui-muted">{sau}</div> }.into_any()
}

#[component]
pub(super) fn BangDong(s: SoXem, nhom: NhomXem, p: Phien, ctx: Ctx) -> impl IntoView {
    let ten = |id: &str| p.nguon.iter().find(|n| n.id == id).map(|n| n.ten.clone()).unwrap_or_default();
    let (a, b) = (format!("{}{CAN_DIEN}", ten(&p.chinh)), format!("{} (dữ liệu)", ten(&ctx.phu.get_untracked())));
    let phu = StoredValue::new(ctx.phu.get_untracked());
    let quyet = move |d: usize, q: Option<Quyet>| ctx.lenh(Lenh::Quyet(phu.get_value(), d, q));
    let cot: Vec<String> = match nhom {
        NhomXem::ChiChinh => vec![a],
        NhomXem::ChiPhu => vec!["Thêm".into(), b, "Thật ra là món có sẵn".into()],
        NhomXem::Giong => vec![a, b, String::new()],
        NhomXem::GanGiong => vec![a, b, "Lý do".into(), "Quyết định".into()],
    };
    if s.dong.is_empty() {
        return view! { <p class="m-0 py-3 text-center text-[0.8125rem] text-ui-muted">"Không có dòng nào."</p> }.into_any();
    }
    let dong = s.dong.into_iter().map(|d| {
        let dp = d.dong_phu.unwrap_or_default();
        let nay = d.quyet;
        let chon_khac = |nhan: &'static str| {
            let ds = d.goi_y.clone();
            (!ds.is_empty()).then(|| view! {
                <select class=CHON aria-label=nhan on:change=move |ev| if let Ok(n) = event_target_value(&ev).parse() { quyet(dp, Some(Quyet::Cung(n))) }>
                    <option value="">{nhan}</option>
                    {ds.into_iter().map(|(n, t, phan)| view! { <option value=n.to_string()>{format!("{t} ({phan}%)")}</option> }).collect_view()}
                </select>
            })
        };
        match nhom {
            NhomXem::ChiChinh => view! { <tr><td class=TD>{mot_ben(&d.chinh, &[])}</td></tr> }.into_any(),
            NhomXem::ChiPhu => view! { <tr>
                <td class=format!("{TD} w-16")><input type="checkbox" class="size-4 accent-ui-accent-2" aria-label=format!("Thêm {}", d.phu.first().cloned().unwrap_or_default()) prop:checked=d.them
                    on:change=move |ev| ctx.lenh(Lenh::Them(phu.get_value(), Some(dp), event_target_checked(&ev))) /></td>
                <td class=TD>{mot_ben(&d.phu, &[])}</td>
                <td class=TD>{chon_khac("Chọn món")}</td>
            </tr> }.into_any(),
            NhomXem::Giong => view! { <tr>
                <td class=TD>{mot_ben(&d.chinh, &d.khac)}</td><td class=TD>{mot_ben(&d.phu, &d.khac)}</td>
                <td class=format!("{TD} text-right")><button type="button" class=NUT_PHU on:click=move |_| quyet(dp, if nay == Some(Quyet::Khac) { None } else { Some(Quyet::Khac) })>{if nay == Some(Quyet::Khac) { "Đã để khác món · Bỏ" } else { "Thật ra khác món" }}</button></td>
            </tr> }.into_any(),
            NhomXem::GanGiong => {
                let cung = matches!(nay, Some(Quyet::Cung(_)));
                let khac = nay == Some(Quyet::Khac);
                let n = d.dong_chinh;
                view! { <tr data-testid="dong-gan">
                    <td class=TD>{mot_ben(&d.chinh, &d.khac)}</td><td class=TD>{mot_ben(&d.phu, &d.khac)}</td>
                    <td class=TD><div class="flex flex-wrap gap-1">{d.ly_do.iter().map(|l| view! { <span class=format!("{NHAN} {VANG} whitespace-normal!")>{l.clone()}</span> }).collect_view()}</div></td>
                    <td class=TD><div class="flex flex-wrap items-center gap-1.5">
                        <button type="button" aria-pressed=cung.to_string() class=format!("{NUT_PHU} {}", if cung { "border-ui-ok! bg-ui-ok! text-ui-surface! font-semibold" } else { "" }) disabled=n.is_none()
                            on:click=move |_| quyet(dp, if cung { None } else { n.map(Quyet::Cung) })>"✓ Cùng món"</button>
                        <button type="button" aria-pressed=khac.to_string() class=format!("{NUT_PHU} {}", if khac { "border-ui-bar-late! bg-ui-bar-late! text-ui-surface! font-semibold" } else { "" })
                            on:click=move |_| quyet(dp, if khac { None } else { Some(Quyet::Khac) })>"✕ Khác món"</button>
                        {chon_khac("Chọn món khác")}
                    </div></td>
                </tr> }.into_any()
            }
        }
    }).collect_view();
    view! { <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-so">{dau_bang(cot)}<tbody>{dong}</tbody></table></div> }.into_any()
}
