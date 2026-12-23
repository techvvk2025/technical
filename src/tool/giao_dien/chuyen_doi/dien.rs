//! Bước 4: ghi vào đâu, điền thế nào, xem mẫu rồi mới chạy.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use super::so::BangDong;
use super::*;
use crate::components::ui::{NutAnHien, PhanTrang, StatTile};

#[component]
pub(super) fn Dien(p: Phien, ctx: Ctx) -> impl IntoView {
    let p = StoredValue::new(p);
    let (mo_them, mo_o) = (RwSignal::new(false), RwSignal::new(false));
    view! {
        <div class="flex flex-col gap-3" data-testid="buoc-4">
            <NoiGhi p=p.get_value() ctx=ctx />
            <Transition fallback=|| view! { <TableSkeleton /> }>
                {move || Suspend::new(async move {
                    match ctx.ke.await {
                        Ok(Some(k)) => view! { <Ke k=k p=p.get_value() ctx=ctx mo_them=mo_them mo_o=mo_o /> }.into_any(),
                        Ok(None) => view! { <TableSkeleton /> }.into_any(),
                        Err(e) => view! { <ErrorNotice title="Không tính được phần sẽ điền." message=err_text(&e) /> }.into_any(),
                    }
                })}
            </Transition>
        </div>
    }
}

fn la_excel(p: &Phien) -> bool {
    p.nguon.iter().any(|n| n.id == p.chinh && n.loai == Loai::Excel)
}

/// Bảng kết quả có nhận thêm cột không: chỉ khi kết quả là bảng mới hoặc file mới.
fn nhan_cot(p: &Phien) -> bool {
    p.dich != Dich::BangChinh || la_excel(p)
}

#[component]
fn NoiGhi(p: Phien, ctx: Ctx) -> impl IntoView {
    let ten = p.nguon.iter().find(|n| n.id == p.chinh).map(|n| n.ten.clone()).unwrap_or_default();
    let dau = if la_excel(&p) { format!("File Excel mới từ {ten}") } else { format!("Điền vào bảng: {ten}") };
    let nay = p.dich;
    view! {
        <section class=KHUNG>
            <h2 class=H2>"Ghi kết quả vào đâu"</h2>
            <div class="flex flex-wrap gap-1.5" role="group" aria-label="Ghi kết quả vào đâu">
                {[(Dich::BangChinh, dau), (Dich::BangMoi, "Bảng mới trên Database".to_string()), (Dich::File, "Chỉ xuất file, không ghi vào bảng nào".to_string())].map(|(d, t)| view! {
                    <button type="button" aria-pressed=(d == nay).to_string() class=format!("{NUT_LOC} {}", if d == nay { "border-ui-accent-2 bg-ui-accent-2 font-semibold text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })
                        on:click=move |_| if d != nay { ctx.lenh(Lenh::Dich(d)) }>{t}</button>
                }).collect_view()}
            </div>
        </section>
    }
}

#[component]
fn Ke(k: KeXem, p: Phien, ctx: Ctx, mo_them: RwSignal<bool>, mo_o: RwSignal<bool>) -> impl IntoView {
    let co_phu = !p.phu.is_empty();
    let cot_goc = p.nguon.iter().find(|n| n.id == p.chinh).map_or(0, |n| n.cot.len());
    let sua_phu: usize = k.sua_phu.iter().map(|x| x.1).sum();
    let dau = if k.dich == Dich::BangMoi { ("Dòng của bảng mới", k.dong_moi) } else { ("Thêm dòng", k.them) };
    let o_so = [dau, ("Sửa ô bảng cần điền", k.sua_chinh), ("Sửa ô bảng dữ liệu", sua_phu), ("Chưa duyệt, bỏ qua", k.chua_duyet)].map(|(t, n)| view! { <StatTile label=t value=n as i64 /> }).collect_view();
    let pp = StoredValue::new(p.clone());
    view! {
        {(k.dich == Dich::BangMoi).then(|| view! { <BangMoi ten=k.ten_bang_moi.clone() cot=k.cot_moi.clone() ctx=ctx /> })}
        {co_phu.then(|| view! {
            <CachDien cot=k.cot.iter().filter(|c| c.1.chinh < cot_goc).cloned().collect() p=p.clone() ctx=ctx />
            <LayThem p=p.clone() ctx=ctx />
            <SuaTheo p=p.clone() dem=k.sua_phu.clone() ctx=ctx />
            <section class=KHUNG>
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <div class="flex items-center gap-2"><h2 class=H2>"Dòng chỉ có ở bảng dữ liệu: thêm vào kết quả"</h2><NutAnHien mo=mo_them /></div>
                    <div class="flex gap-1.5">
                        <button type="button" class=NUT_PHU data-testid="them-het" on:click=move |_| ctx.lenh(Lenh::Them(ctx.phu.get_untracked(), None, true))>"Chọn hết"</button>
                        <button type="button" class=NUT_PHU on:click=move |_| ctx.lenh(Lenh::Them(ctx.phu.get_untracked(), None, false))>"Bỏ chọn hết"</button>
                    </div>
                </div>
                <ChonPhu p=p.clone() ctx=ctx />
                <Show when=move || mo_them.get()>
                    <Transition fallback=|| view! { <TableSkeleton /> }>
                        {move || Suspend::new(async move {
                            match ctx.them.await {
                                Ok(Some(s)) => {
                                    let tong = s.tong.div_ceil(MOI_TRANG) as i64;
                                    view! {
                                        <BangDong s=s nhom=NhomXem::ChiPhu p=pp.get_value() ctx=ctx />
                                        <PhanTrang trang=ctx.trang_them.get_untracked() as i64 tong=tong on_toi=Callback::new(move |t: i64| ctx.trang_them.set(t.max(1) as usize)) />
                                    }.into_any()
                                }
                                Ok(None) => ().into_any(),
                                Err(e) => view! { <ErrorNotice title="Không tải được." message=err_text(&e) /> }.into_any(),
                            }
                        })}
                    </Transition>
                </Show>
            </section>
        })}
        <section class=KHUNG>
            <h2 class=H2>"Xem mẫu"</h2>
            <div class="grid grid-cols-4 gap-3" data-testid="so-ke">{o_so}</div>
            {co_phu.then(|| view! { <OKhacNhau k=k.clone() ctx=ctx mo=mo_o /> })}
            <Chay k=k.clone() ctx=ctx />
        </section>
    }
}

#[component]
fn BangMoi(ten: String, cot: Vec<CotMoi>, ctx: Ctx) -> impl IntoView {
    let (ten, cot) = (StoredValue::new(ten), StoredValue::new(cot));
    let sua = move |f: &dyn Fn(&mut Vec<CotMoi>)| {
        cot.update_value(|c| f(c));
        ctx.lenh(Lenh::BangMoi(ten.get_value(), cot.get_value()));
    };
    view! {
        <section class=KHUNG data-testid="bang-moi">
            <h2 class=H2>"Bảng mới"</h2>
            <p class="m-0 text-[0.8125rem] text-ui-ink">"App tự tạo bảng đúng theo các cột của nguồn. Bỏ tích cột không cần, sửa tên cột nếu muốn."</p>
            <label class="flex items-center gap-2 text-[0.8125rem] font-semibold">"Tên bảng"
                <input type="text" id="cd-ten-bang" class=format!("{O_NHAP} w-80 font-normal") maxlength="100" prop:value=ten.get_value() on:change=move |ev| { ten.set_value(event_target_value(&ev)); sua(&|_| {}); } />
            </label>
            <div class="bang-cuon overflow-x-auto">
                <table class=BANG>
                    {dau_bang(["Tạo cột", "Tên cột", "Kiểu", "Ví dụ"].map(String::from).to_vec())}
                    <tbody>{cot.get_value().into_iter().enumerate().map(|(i, c)| view! { <tr>
                        <td class=format!("{TD} w-20")><input type="checkbox" class="size-4 accent-ui-accent-2" aria-label=format!("Tạo cột {}", c.ten) prop:checked=c.tao on:change=move |ev| { let co = event_target_checked(&ev); sua(&|v| v[i].tao = co) } /></td>
                        <td class=TD><input type="text" class=format!("{O_NHAP} w-64") aria-label="Tên cột" maxlength="100" prop:value=c.ten.clone() on:change=move |ev| { let t = event_target_value(&ev); sua(&|v| v[i].ten = t.clone()) } /></td>
                        <td class=TD><select class=CHON aria-label="Kiểu" on:change=move |ev| { let so = event_target_value(&ev) == "so"; sua(&|v| v[i].la_so = so) }><option value="chu" selected=!c.la_so>"Chữ"</option><option value="so" selected=c.la_so>"Số"</option></select></td>
                        <td class=format!("{TD} text-ui-muted")>{c.vi_du}</td>
                    </tr> }).collect_view()}</tbody>
                </table>
            </div>
        </section>
    }
}

#[component]
fn CachDien(cot: Vec<(String, Cap, usize)>, p: Phien, ctx: Ctx) -> impl IntoView {
    let tat_ca = StoredValue::new(cot.clone());
    let ten = |id: &str, c: usize| p.nguon.iter().find(|n| n.id == id).and_then(|n| n.cot.iter().find(|x| x.0 == c)).map(|x| x.1.clone()).unwrap_or_default();
    let ten_bang = |id: &str| p.nguon.iter().find(|n| n.id == id).map(|n| n.ten.clone()).unwrap_or_default();
    view! {
        <section class=KHUNG>
            <h2 class=H2>"Cách điền từng cột"</h2>
            <div class="overflow-x-auto"><table class=BANG data-testid="cach-dien">
                {dau_bang(["Cột bảng cần điền kết quả", "Lấy từ bảng dữ liệu", "Khi hai bên khác nhau", "Số ô sẽ đổi"].map(String::from).to_vec())}
                <tbody>{cot.iter().map(|(id, c, n)| {
                    let (id2, c2) = (id.clone(), c.clone());
                    view! { <tr>
                        <td class=TD>{ten(&p.chinh, c.chinh)}</td>
                        <td class=TD>{ten(id, c.phu)} <span class="text-xs text-ui-muted">{format!(" · {}", ten_bang(id))}</span></td>
                        <td class=TD><select class=CHON aria-label="Khi hai bên khác nhau" on:change=move |ev| {
                            let Some(cach) = Cach::ALL.into_iter().find(|x| x.ten() == event_target_value(&ev)) else { return };
                            let cap = tat_ca.with_value(|v| v.iter().filter(|x| x.0 == id2).map(|x| Cap { cach: if x.1.chinh == c2.chinh { cach } else { x.1.cach }, ..x.1.clone() }).collect());
                            ctx.lenh(Lenh::Cap(id2.clone(), cap));
                        }>{Cach::ALL.map(|x| view! { <option value=x.ten() selected=x == c.cach>{x.ten()}</option> }).collect_view()}</select></td>
                        <td class=format!("{TD} font-semibold")>{*n}</td>
                    </tr> }
                }).collect_view()}</tbody>
            </table></div>
        </section>
    }
}

/// Cột chỉ có ở bảng dữ liệu, ví dụ Ngày bảo trì.
#[component]
fn LayThem(p: Phien, ctx: Ctx) -> impl IntoView {
    let nhan = nhan_cot(&p);
    let ten = |id: &str| p.nguon.iter().find(|n| n.id == id).map(|n| n.ten.clone()).unwrap_or_default();
    let co = p.phu.iter().any(|x| !x.con_lai.is_empty());
    co.then(|| view! {
        <section class=KHUNG data-testid="lay-them">
            <h2 class=H2>"Lấy thêm cột từ bảng dữ liệu"</h2>
            {if nhan {
                view! {
                    <p class="m-0 text-[0.8125rem] text-ui-ink">"Các cột dưới đây chỉ có ở bảng dữ liệu. Tích cột nào thì kết quả có thêm cột đó; món nào bảng dữ liệu không có thì để trống."</p>
                    {p.phu.iter().filter(|x| !x.con_lai.is_empty()).map(|x| view! {
                        <div class="flex flex-wrap items-center gap-x-4 gap-y-1.5 text-[0.8125rem]">
                            <b class="font-semibold">{ten(&x.id)}</b>
                            {x.con_lai.iter().map(|(j, t, chon)| { let (id, j) = (x.id.clone(), *j); view! {
                                <label class="inline-flex items-center gap-1.5"><input type="checkbox" class="size-4 accent-ui-accent-2" prop:checked=*chon on:change=move |ev| ctx.lenh(Lenh::LayThem(id.clone(), j, event_target_checked(&ev))) />{t.clone()}</label>
                            } }).collect_view()}
                        </div>
                    }).collect_view()}
                }.into_any()
            } else {
                let cot = p.phu.iter().flat_map(|x| x.con_lai.iter().map(|c| c.1.clone())).collect::<Vec<_>>().join(", ");
                view! {
                    <p class="m-0 text-[0.8125rem] text-ui-ink">{format!("Các cột này chỉ có ở bảng dữ liệu nên không ghi: {cot}.")}</p>
                    <p class="m-0 text-[0.8125rem] text-ui-ink">"Muốn lấy: ghép với một cột có sẵn của bảng cần điền ở bước Khớp cột, hoặc chọn ghi ra bảng mới, file mới. Tool không tự thêm cột vào bảng đang có."</p>
                }.into_any()
            }}
        </section>
    })
}

#[component]
fn SuaTheo(p: Phien, dem: Vec<(String, usize)>, ctx: Ctx) -> impl IntoView {
    view! {
        <section class=KHUNG>
            <h2 class=H2>"Sửa bảng dữ liệu theo kết quả"</h2>
            <div class="overflow-x-auto"><table class=BANG data-testid="sua-theo">
                {dau_bang(["Bảng dữ liệu", "Sửa theo kết quả", "Số ô sẽ đổi", ""].map(String::from).to_vec())}
                <tbody>{p.phu.iter().map(|x| {
                    let n = p.nguon.iter().find(|n| n.id == x.id).cloned().unwrap_or_default();
                    let nay = x.sua_theo;
                    let nut = |co: bool| { let id = x.id.clone(); view! {
                        <button type="button" aria-pressed=(co == nay).to_string() class=format!("h-8 border-0 px-3.5 text-[0.8125rem] {}", if co == nay { "bg-ui-accent-2 font-semibold text-ui-surface" } else { "bg-ui-surface text-ui-ink" })
                            on:click=move |_| if co != nay { ctx.lenh(Lenh::SuaTheo(id.clone(), co)) }>{if co { "Có" } else { "Không" }}</button>
                    } };
                    let ghi_chu = match n.loai { Loai::Excel => "Chọn Có thì tải được một file Excel mới đã sửa".to_string(), _ if !n.khong_ghi.is_empty() => n.khong_ghi.clone(), _ => "Chỉ sửa ô ở cột đã ghép, không thêm cột, không thêm dòng".to_string() };
                    view! { <tr>
                        <td class=TD>{nhan_loai(n.loai)} " " {n.ten.clone()}</td>
                        <td class=TD><span class="inline-flex overflow-hidden rounded-full border border-ui-line-strong">{nut(true)}{nut(false)}</span></td>
                        <td class=format!("{TD} font-semibold")>{dem.iter().find(|d| d.0 == x.id).map_or(0, |d| d.1)}</td>
                        <td class=format!("{TD} text-ui-muted")>{ghi_chu}</td>
                    </tr> }
                }).collect_view()}</tbody>
            </table></div>
        </section>
    }
}

#[component]
fn OKhacNhau(k: KeXem, ctx: Ctx, mo: RwSignal<bool>) -> impl IntoView {
    let (chi_doi, trang) = ctx.loc_ke.get_untracked();
    let o = StoredValue::new(k.o);
    let tong = k.tong_o;
    view! {
        <div class="flex flex-wrap items-center gap-3">
            <b class="text-[0.8125rem]">{format!("Từng ô ({tong})")}</b><NutAnHien mo=mo />
            <label class="inline-flex items-center gap-1.5 text-[0.8125rem]"><input type="checkbox" class="size-4 accent-ui-accent-2" prop:checked=!chi_doi on:change=move |ev| ctx.loc_ke.set((!event_target_checked(&ev), 1)) />"Hiện cả ô khác nhau nhưng giữ nguyên"</label>
        </div>
        <Show when=move || mo.get()>
            <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-o">
                {dau_bang(["Dòng", "Cột", "Đang có", "Bảng dữ liệu có", "Sẽ thành (bấm để sửa)", "Bảng dữ liệu"].map(String::from).to_vec())}
                <tbody>{o.get_value().into_iter().map(|x| {
                    let (d, c) = (x.dong, x.cot);
                    let doi = x.se_thanh != x.chinh;
                    view! { <tr>
                        <td class=TD>{x.ten_dong}</td><td class=TD>{x.ten_cot.clone()}</td>
                        <td class=TD>{o_chu(&x.chinh)}</td>
                        <td class=TD>{o_chu(&x.phu)}<div class="text-xs text-ui-muted">{x.ten_phu}</div></td>
                        <td class=TD><div class="flex items-center gap-1.5">
                            <input type="text" class=format!("{O_NHAP} w-56 {}", if doi { "border-ui-accent-2!" } else { "" }) aria-label=format!("Sẽ thành, cột {}", x.ten_cot) maxlength="2000" prop:value=x.se_thanh on:change=move |ev| ctx.lenh(Lenh::SuaTay(d, c, Some(event_target_value(&ev)))) />
                            {x.sua_tay.then(|| view! { <button type="button" class=format!("{NHAN} {VANG} cursor-pointer border-0") title="Bỏ phần sửa tay" on:click=move |_| ctx.lenh(Lenh::SuaTay(d, c, None))>"Sửa tay ✕"</button> })}
                        </div></td>
                        <td class=TD>{if x.phu_theo { view! { <span class=format!("{NHAN} {XANH}")>"Sửa theo"</span> }.into_any() } else { view! { <span class="text-ui-muted">"Giữ nguyên"</span> }.into_any() }}</td>
                    </tr> }
                }).collect_view()}</tbody>
            </table></div>
            <PhanTrang trang=trang as i64 tong=tong.div_ceil(MOI_TRANG) as i64 on_toi=Callback::new(move |t: i64| ctx.loc_ke.update(|l| l.1 = t.max(1) as usize)) />
        </Show>
    }
}

#[component]
fn Chay(k: KeXem, ctx: Ctx) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let di = use_navigate();
    let hoi = RwSignal::new(false);
    let ban_so = k.phien_ban;
    let chay = Action::new(move |_: &()| tool_cd_chay(ctx.id.get_untracked(), ban_so));
    let ban = chay.pending();
    Effect::new(move |_| match chay.value().get() {
        Some(Ok(r)) => {
            hoi.set(false);
            toasts.push(r.ok && !r.canh_bao, r.message.clone());
            ctx.moi.update(|m| *m += 1);
            if r.ok {
                di(&format!("{HREF_LS}&lan={}", r.ma), Default::default());
            }
        }
        Some(Err(e)) => { hoi.set(false); toasts.push(false, err_text(&e)); }
        None => {}
    });
    let co_chan = !k.chan.is_empty();
    let sua_phu: usize = k.sua_phu.iter().map(|x| x.1).sum();
    let cau = match k.dich {
        Dich::File => "Tạo file kết quả để tải về. Không bảng nào bị đổi.".to_string(),
        Dich::BangMoi => format!("Tạo bảng “{}” có {} dòng trên Database.", k.ten_bang_moi, k.dong_moi),
        Dich::BangChinh => format!("Thêm {} dòng, sửa {} ô ở bảng cần điền kết quả.", k.them, k.sua_chinh),
    };
    let cau_phu = (k.dich != Dich::File && sua_phu > 0).then(|| format!("Sửa {sua_phu} ô ở bảng dữ liệu."));
    let bo = (k.chua_duyet > 0).then(|| format!("{} dòng gần giống chưa duyệt: bỏ qua.", k.chua_duyet));
    let noi = StoredValue::new((cau, cau_phu, bo));
    view! {
        <div class="flex flex-wrap items-center justify-end gap-3">
            {co_chan.then(|| view! { <span class=format!("rounded-lg px-3 py-2 text-[0.8125rem] {VANG}") data-testid="ly-do-chan">{k.chan.clone()}</span> })}
            <button type="button" class=NUT_CHINH data-testid="nut-chay" disabled=co_chan on:click=move |_| hoi.set(true)>"Đồng ý mẫu và chạy"</button>
        </div>
        {move || hoi.get().then(|| { let (a, b, c) = noi.get_value(); view! {
            <Hoi tieu_de="Chạy theo mẫu này?" nut="Đồng ý và chạy" ban=ban on_close=Callback::new(move |_| hoi.set(false)) on_ok=Callback::new(move |_| { chay.dispatch(()); })>
                <ul class="m-0 list-disc pl-5 text-sm"><li>{a}</li>{b.map(|x| view! { <li>{x}</li> })}{c.map(|x| view! { <li>{x}</li> })}</ul>
                {move || ban.get().then(|| view! { <p class="m-0 text-[0.8125rem] text-ui-muted" role="status">"Đang ghi, không tắt trang…"</p> })}
            </Hoi>
        } })}
    }
}
