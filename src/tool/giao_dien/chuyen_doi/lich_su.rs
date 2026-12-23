//! Lịch sử: ai làm gì, lúc nào, từng ô trước và sau; tải file; trả lại như cũ.

use leptos::prelude::*;

use super::huong_dan::HuongDanLichSu;
use super::*;
use crate::api::export::build;
use crate::components::ui::{DateInput, ExportButtons, NutAnHien, PhanTrang};

const XUAT: &str = "/tool/chuyen-doi/xuat";

fn truy_van(l: &LocLichSu) -> String {
    build(&[("viec", l.viec.clone()), ("nguoi", l.nguoi.clone()), ("bang", l.bang.clone()), ("tu", l.tu.clone()), ("den", l.den.clone())])
}

#[component]
pub(super) fn LichSu(lan: Memo<String>) -> impl IntoView {
    let loc = RwSignal::new(LocLichSu { trang: 1, ..Default::default() });
    let moi = RwSignal::new(0u32);
    let ds = Resource::new(move || (loc.get(), moi.get()), |(l, _)| tool_cd_lich_su(l));
    let (tu, den) = (RwSignal::new(String::new()), RwSignal::new(String::new()));
    Effect::new(move |truoc: Option<(String, String)>| {
        let nay = (tu.get(), den.get());
        if truoc.is_some_and(|t| t != nay) {
            loc.update(|l| (l.tu, l.den, l.trang) = (nay.0.clone(), nay.1.clone(), 1));
        }
        nay
    });
    // Bảng dài thu gọn khi mở trang
    let mo = RwSignal::new(false);
    let trang_doi = RwSignal::new(1usize);
    let mot = Resource::new(move || (lan.get(), trang_doi.get(), moi.get()), |(id, t, _)| async move { if id.is_empty() { Ok(None) } else { tool_cd_mot_lan(id, t).await } });
    Effect::new(move |truoc: Option<String>| {
        let nay = lan.get();
        if truoc.is_some_and(|t| t != nay) { trang_doi.set(1); }
        nay
    });
    view! {
        <div class="flex flex-col gap-3" data-testid="lich-su-cd">
            <h2 class="m-0 text-lg font-semibold">"Lịch sử"</h2>
            <HuongDanLichSu />
            <Transition fallback=|| ()>
                {move || Suspend::new(async move {
                    let id = lan.get();
                    let l = ds.await.ok().and_then(|t| t.lan.into_iter().find(|l| l.id == id));
                    match mot.await {
                        Ok(Some(m)) => view! { <Mot m=m id=id l=l trang=trang_doi moi=moi /> }.into_any(),
                        Ok(None) => ().into_any(),
                        Err(e) => view! { <ErrorNotice title="Không tải được lần chạy này." message=err_text(&e) /> }.into_any(),
                    }
                })}
            </Transition>
            <section class=KHUNG>
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <div class="flex items-center gap-2"><h2 class=H2>"Các lần đã chạy"</h2><NutAnHien mo=mo /></div>
                    <ExportButtons path=XUAT feature="tool.cd" query=Signal::derive(move || loc.with(truy_van)) />
                </div>
                <div class="flex flex-wrap items-center gap-1.5">
                    <input type="search" class=O_NHAP placeholder="Tên bảng" aria-label="Tên bảng" on:change=move |ev| loc.update(|l| (l.bang, l.trang) = (event_target_value(&ev), 1)) />
                    <select class=CHON aria-label="Việc" on:change=move |ev| loc.update(|l| (l.viec, l.trang) = (event_target_value(&ev), 1))>
                        <option value="">"Mọi việc"</option>{VIEC.map(|(m, t)| view! { <option value=m>{t}</option> }).collect_view()}
                    </select>
                    <Suspense fallback=|| ()>{move || Suspend::new(async move {
                        let ng = ds.await.map(|d| d.nguoi).unwrap_or_default();
                        (ng.len() > 1).then(|| view! {
                            <select class=CHON aria-label="Người làm" on:change=move |ev| loc.update(|l| (l.nguoi, l.trang) = (event_target_value(&ev), 1))>
                                <option value="">"Mọi người làm"</option>
                                {ng.into_iter().map(|n| { let c = loc.with_untracked(|l| l.nguoi == n); view! { <option value=n.clone() selected=c>{n.clone()}</option> } }).collect_view()}
                            </select>
                        })
                    })}</Suspense>
                    <label class="flex items-center gap-1.5 text-[0.8125rem]">"Từ" <DateInput value=tu id="cd-tu" /></label>
                    <label class="flex items-center gap-1.5 text-[0.8125rem]">"đến" <DateInput value=den id="cd-den" /></label>
                </div>
                <Transition fallback=|| view! { <TableSkeleton /> }>
                    {move || Suspend::new(async move {
                        match ds.await {
                            Ok(t) => view! { <BangLan t=t lan=lan loc=loc mo=mo /> }.into_any(),
                            Err(e) => view! { <ErrorNotice title="Không tải được lịch sử." message=err_text(&e) /> }.into_any(),
                        }
                    })}
                </Transition>
            </section>
        </div>
    }
}

fn nhan_viec(v: &str) -> impl IntoView {
    let mau = match v { "dien" => XANH, "bang_moi" => "bg-ui-hall-nora-bg text-ui-hall-nora-ink", "tra_lai" => VANG, _ => XAM };
    view! { <span class=format!("{NHAN} {mau}")>{ten_viec(v)}</span> }
}

fn ket_qua(l: &Lan) -> impl IntoView {
    let (mau, t) = if !l.xong { (DO, "Bị ngắt giữa chừng".to_string()) } else if l.chua_duoc > 0 { (VANG, format!("Còn {} chỗ chưa ghi", l.chua_duoc)) } else { (XANH, "Xong".to_string()) };
    view! { <span class=format!("{NHAN} {mau}")>{t}</span>{l.da_tra_lai.then(|| view! { <span class=format!("{NHAN} {XAM} ml-1")>"Đã trả lại"</span> })} }
}

#[component]
fn BangLan(t: TrangLichSu, lan: Memo<String>, loc: RwSignal<LocLichSu>, mo: RwSignal<bool>) -> impl IntoView {
    let tong = t.tong;
    let ds = StoredValue::new(t.lan);
    view! {
        <p class="m-0 text-[0.8125rem] text-ui-muted" data-testid="dem-lan-cd">{if tong == 0 { "Chưa có lần chạy nào.".to_string() } else { format!("{tong} lần") }}</p>
        <Show when=move || mo.get() && (tong > 0)>
            <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-lan-cd">
                {dau_bang(["Lúc", "Người làm", "Việc", "Bảng", "Thêm dòng", "Sửa ô bảng cần điền", "Sửa ô bảng dữ liệu", "Kết quả", ""].map(String::from).to_vec())}
                <tbody>{ds.get_value().into_iter().map(|l| { let id = l.id.clone(); view! { <tr class=move || if lan.with(|x| *x == id) { "bg-ui-accent-bg-soft" } else { "" }>
                    <td class=format!("{TD} whitespace-nowrap")>{l.luc.clone()}</td><td class=TD>{l.nguoi.clone()}</td><td class=TD>{nhan_viec(&l.viec)}</td>
                    <td class=TD>{l.bang.iter().map(|b| view! { <div>{b.clone()}</div> }).collect_view()}</td>
                    <td class=format!("{TD} font-semibold")>{l.them}</td><td class=format!("{TD} font-semibold")>{l.sua_chinh}</td><td class=format!("{TD} font-semibold")>{l.sua_phu}</td>
                    <td class=TD>{ket_qua(&l)}</td>
                    <td class=format!("{TD} text-right")><a class=format!("{NUT_PHU} inline-flex items-center no-underline") href=format!("{HREF_LS}&lan={}", l.id)>"Xem"</a></td>
                </tr> } }).collect_view()}</tbody>
            </table></div>
            <PhanTrang trang=loc.with_untracked(|l| l.trang.max(1)) as i64 tong=tong.div_ceil(MOI_TRANG) as i64 on_toi=Callback::new(move |t: i64| loc.update(|l| l.trang = t.max(1) as usize)) />
        </Show>
    }
}

#[component]
fn Mot(m: MotLan, id: String, l: Option<Lan>, trang: RwSignal<usize>, moi: RwSignal<u32>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let (mo, mo_cach, hoi) = (RwSignal::new(true), RwSignal::new(false), RwSignal::new(false));
    let ma = StoredValue::new(id.clone());
    let tra = Action::new(move |_: &()| tool_cd_tra_lai(ma.get_value()));
    let ban = tra.pending();
    Effect::new(move |_| match tra.value().get() {
        Some(r) => {
            hoi.set(false);
            match r {
                Ok(r) => toasts.push(r.ok && !r.canh_bao, r.message),
                Err(e) => toasts.push(false, err_text(&e)),
            }
            moi.update(|m| *m += 1);
        }
        None => {}
    });
    let l = l.unwrap_or_default();
    let duoc = l.viec == "dien" && l.xong && !l.da_tra_lai && l.them + l.sua_chinh + l.sua_phu > 0;
    let tep = |ten: String, loai: &str, bang: &str| view! {
        <span class="inline-flex items-center gap-1.5 text-[0.8125rem]"><span class="text-ui-muted">{ten}</span><ExportButtons path=XUAT feature="tool.cd" query=Signal::stored(build(&[("lan", id.clone()), ("loai", loai.to_string()), ("bang", bang.to_string())])) /></span>
    };
    let bang_phu: Vec<String> = if l.sua_phu > 0 { l.bang.iter().filter(|b| !b.ends_with(CAN_DIEN)).cloned().collect() } else { vec![] };
    let tong = m.tong;
    let (doi, cach) = (StoredValue::new(m.doi), StoredValue::new(m.cach));
    view! {
        <section class=format!("{KHUNG} border-ui-accent-2!") data-testid="mot-lan-cd">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="flex flex-wrap items-center gap-2"><h2 class=H2>{format!("Lần {}", l.luc)}</h2>{nhan_viec(&l.viec)}<span class="text-[0.8125rem] text-ui-muted">{l.nguoi.clone()}</span>{ket_qua(&l)}</div>
                {duoc.then(|| view! { <button type="button" class=format!("{NUT_PHU} border-ui-danger! text-ui-danger!") data-testid="nut-tra-lai" on:click=move |_| hoi.set(true)>"Trả lại như cũ"</button> })}
            </div>
            <div class="flex flex-wrap items-center gap-x-5 gap-y-2">
                {l.con_file.then(|| view! { {tep("File kết quả".into(), "ket-qua", "")} {bang_phu.iter().map(|b| tep(format!("File {b} đã sửa"), "phu", b)).collect_view()} })}
                {tep("Các ô đã đổi".into(), "", "")}
            </div>
            {(tong > 0).then(|| view! { <div class="flex items-center gap-2"><b class="text-[0.8125rem]">{format!("Từng ô ({tong})")}</b><NutAnHien mo=mo /></div> })}
            {(tong == 0 && l.them > 0).then(|| view! { <p class="m-0 text-[0.8125rem]">{format!("Bảng mới có {} dòng.", l.them)}</p> })}
            <Show when=move || mo.get() && (tong > 0)>
                <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-doi">
                    {dau_bang(["Bảng", "Dòng", "Cột", "Trước", "Sau", "Do đâu", "Kết quả"].map(String::from).to_vec())}
                    <tbody>{doi.get_value().into_iter().map(|d| {
                        let tot = matches!(d.ket_qua.as_str(), "Xong" | "Trong file");
                        view! { <tr>
                            <td class=TD>{d.bang}</td><td class=TD>{d.ten_dong}</td><td class=TD>{d.ten_cot}</td><td class=TD>{o_chu(&d.truoc)}</td><td class=format!("{TD} font-semibold")>{o_chu(&d.sau)}</td>
                            <td class=TD>{d.do_dau}</td><td class=TD><span class=format!("{NHAN} {} whitespace-normal!", if tot { XANH } else { DO })>{d.ket_qua}</span></td>
                        </tr> }
                    }).collect_view()}</tbody>
                </table></div>
                <PhanTrang trang=trang.get_untracked() as i64 tong=tong.div_ceil(MOI_TRANG) as i64 on_toi=Callback::new(move |t: i64| trang.set(t.max(1) as usize)) />
            </Show>
            {cach.with_value(|c| !c.is_empty()).then(|| view! {
                <div class="flex items-center gap-2"><b class="text-[0.8125rem]">"Cách đã chọn"</b><NutAnHien mo=mo_cach /></div>
                <Show when=move || mo_cach.get()><ul class="m-0 max-h-80 list-disc overflow-y-auto pl-5 text-[0.8125rem]">{cach.get_value().into_iter().map(|c| view! { <li>{c}</li> }).collect_view()}</ul></Show>
            })}
        </section>
        {move || hoi.get().then(|| view! {
            <Hoi tieu_de="Trả lại như cũ?" nut="Trả lại như cũ" ban=ban on_close=Callback::new(move |_| hoi.set(false)) on_ok=Callback::new(move |_| { tra.dispatch(()); })>
                <p class="m-0 text-sm">"Đưa các ô của lần này về nội dung trước khi chạy, bỏ các dòng đã thêm. Ô nào đã có người sửa sau đó thì giữ nguyên và báo ra."</p>
                {move || ban.get().then(|| view! { <p class="m-0 text-[0.8125rem] text-ui-muted" role="status">"Đang trả lại…"</p> })}
            </Hoi>
        })}
    }
}
