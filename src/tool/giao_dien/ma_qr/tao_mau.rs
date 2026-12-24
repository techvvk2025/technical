//! Tạo, sửa mẫu QR: chọn nguồn, chọn cột, gắn form, kiểm tra, đồng ý mẫu rồi mới lưu.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use super::*;
use crate::browser::copy_text;
use crate::components::format::fmt_int;
use crate::tool::kieu::Loai;

const NHAN_O: &str = "flex flex-col gap-1 text-[0.8125rem] text-ui-ink-3";
const CHON_RONG: &str = "h-9 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-[0.8125rem] text-ui-ink";

fn loi_view(m: String) -> impl IntoView {
    view! { <p class="m-0 rounded-lg bg-ui-late-bg px-3 py-2 text-[0.8125rem] text-ui-late-ink" role="alert">{m}</p> }
}

/// `id` rỗng = mẫu mới. `goc` = cài đặt điền sẵn. `tu_ban` = bản cũ đang khôi phục hoặc sao chép.
#[component]
pub(super) fn TaoMau(id: String, goc: MauChiTiet, tu_ban: Option<i32>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let sao = id.is_empty() && !goc.id.is_empty();
    let ghi_tu_ban = match tu_ban {
        Some(b) if sao => format!("{}, bản {b}", goc.ten),
        Some(b) => format!("bản {b}"),
        None if sao => goc.ten.clone(),
        None => String::new(),
    };
    let ten = RwSignal::new(if sao { format!("{} (bản sao)", goc.ten) } else { goc.ten.clone() });
    let co_san = !goc.id.is_empty();
    let ch = RwSignal::new(goc.cau_hinh);
    let nguon_kq = RwSignal::new(None::<KiemNguon>);
    let kiem_kq = RwSignal::new(None::<KiemMau>);
    let dong_y = RwSignal::new(false);
    let ma = StoredValue::new(id);
    // Đổi bất cứ gì thì phải kiểm tra và đồng ý lại
    Effect::new(move |truoc: Option<()>| {
        ten.track();
        ch.track();
        if truoc.is_some() {
            kiem_kq.set(None);
            dong_y.set(false);
        }
    });

    let doc = Action::new(move |giu_cot: &bool| {
        let giu = *giu_cot;
        async move {
            let n = ch.with_untracked(|c| c.nguon.clone());
            let k = tool_qr_nguon(n).await.unwrap_or_else(|e| KiemNguon { message: err_text(&e), ..Default::default() });
            if k.ok && !giu {
                ch.update(|c| (c.cot_ma, c.cot_ten) = k.goi_y.clone());
            }
            nguon_kq.set(Some(k));
        }
    });
    if co_san {
        Effect::new(move |_| { doc.dispatch(true); });
    }
    let kiem = Action::new(move |_: &()| async move {
        match tool_qr_kiem(ma.get_value(), ten.get_untracked(), ch.get_untracked()).await {
            Ok(k) => kiem_kq.set(Some(k)),
            Err(e) => toasts.push(false, err_text(&e)),
        }
    });
    let navigate = StoredValue::new(use_navigate());
    let tu = StoredValue::new(ghi_tu_ban);
    let luu = Action::new(move |_: &()| async move {
        match tool_qr_luu(ma.get_value(), ten.get_untracked(), ch.get_untracked(), tu.get_value()).await {
            Ok(k) => {
                toasts.push(k.ok, k.message);
                if k.ok {
                    navigate.with_value(|n| n(&href(&[("mau", &k.ma)]), Default::default()));
                }
            }
            Err(e) => toasts.push(false, err_text(&e)),
        }
    });

    let doi_nguon = move |f: Box<dyn FnOnce(&mut NguonQr)>| {
        ch.update(|c| f(&mut c.nguon));
        nguon_kq.set(None);
    };
    let bang = Resource::new(|| (), |_| tool_qr_bang());
    let loai = Memo::new(move |_| ch.with(|c| c.nguon.loai));
    let nut_loai = move |l: Loai| view! {
        <button type="button" aria-pressed=move || (loai.get() == l).to_string()
            class=move || format!("{NUT_LOC} {}", if loai.get() == l { "border-ui-accent-2 bg-ui-accent-2 text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })
            on:click=move |_| if loai.get_untracked() != l { doi_nguon(Box::new(move |n| *n = NguonQr { loai: l, ..Default::default() })) }>{l.ten()}</button>
    };
    let o_nguon = move || match loai.get() {
        Loai::Db => view! {
            <label class=format!("{NHAN_O} min-w-[18rem] flex-1")>"Bảng"
                <Suspense fallback=|| view! { <span class="h-9 text-ui-muted">"Đang tải…"</span> }>
                    {move || Suspend::new(async move {
                        let ds = bang.await.map(|b| b.0).unwrap_or_default();
                        let dang = ch.with_untracked(|c| c.nguon.bang.clone());
                        view! {
                            <select class=CHON_RONG data-testid="chon-bang" on:change=move |ev| { let v = event_target_value(&ev); doi_nguon(Box::new(move |n| n.bang = v)) }>
                                <option value="">"— Chọn —"</option>
                                {ds.into_iter().map(|b| { let c = b.ma == dang; view! { <option value=b.ma selected=c>{b.ten}</option> } }).collect_view()}
                            </select>
                        }
                    })}
                </Suspense>
            </label>
        }.into_any(),
        _ => view! {
            <label class=format!("{NHAN_O} min-w-[18rem] flex-1")>"Link Google Sheet"
                <input type="text" class=O_NHAP data-testid="link-sheet" prop:value=move || ch.with(|c| c.nguon.link.clone())
                    on:change=move |ev| { let v = event_target_value(&ev); doi_nguon(Box::new(move |n| { n.link = v; n.tab.clear(); })) } />
            </label>
        }.into_any(),
    };
    let email = move || (loai.get() == Loai::Sheet).then(|| view! {
        <Suspense fallback=|| ()>{move || Suspend::new(async move {
            match bang.await.ok().and_then(|b| b.1) {
                Some(e) => {
                    let chep = e.clone();
                    view! {
                        <div class="flex flex-wrap items-center gap-2 text-[0.8125rem]">"Chia sẻ Sheet cho:"
                            <span class="break-all rounded-md border border-ui-line-strong px-2 py-1 font-mono text-xs">{e}</span>
                            <button type="button" class=NUT_PHU on:click=move |_| copy_text(&chep, move |ok| toasts.push(ok, if ok { "Đã chép email" } else { "Không chép được. Hãy chọn email rồi chép bằng tay." }))>"Chép email"</button>
                        </div>
                    }.into_any()
                }
                None => loi_view("App chưa có khóa Google cho mục này nên chưa đọc được Google Sheet. Nhờ Admin thêm ở Quản trị.".into()).into_any(),
            }
        })}</Suspense>
    });
    let kq_nguon = move || nguon_kq.get().map(|k| {
        if !k.tab.is_empty() {
            return view! {
                <div class="flex flex-col gap-1.5" data-testid="chon-tab">
                    <span class="text-[0.8125rem] font-semibold">"File có nhiều tab, chọn một tab:"</span>
                    <div class="flex flex-wrap gap-1.5">{k.tab.into_iter().map(|t| { let g = t.clone(); view! {
                        <button type="button" class=NUT_PHU on:click=move |_| { let g = g.clone(); doi_nguon(Box::new(move |n| n.tab = g)); doc.dispatch(false); }>{t}</button>
                    } }).collect_view()}</div>
                </div>
            }.into_any();
        }
        if !k.ok {
            return loi_view(k.message).into_any();
        }
        let vi_du = StoredValue::new(k.cot.clone());
        let o = move |nhan: &'static str, id: &'static str, la_ma: bool, cot: &[CotNguon]| {
            let dang = Memo::new(move |_| ch.with(|c| if la_ma { c.cot_ma.clone() } else { c.cot_ten.clone() }));
            let nay = dang.get_untracked();
            view! {
                <div class="flex min-w-[16rem] flex-1 flex-col gap-1">
                    <label class=NHAN_O>{nhan}
                        <select class=CHON_RONG data-testid=id on:change=move |ev| { let v = event_target_value(&ev); ch.update(|c| if la_ma { c.cot_ma = v } else { c.cot_ten = v }) }>
                            <option value="">"— Chọn —"</option>
                            {cot.iter().map(|c| view! { <option value=c.ten.clone() selected=c.ten == nay>{c.ten.clone()}</option> }).collect_view()}
                        </select>
                    </label>
                    <span class="break-words text-xs text-ui-muted">{move || vi_du.with_value(|v| dang.with(|d| v.iter().find(|c| c.ten == *d).map(|c| format!("Ví dụ: {}", c.vi_du.join(" · ")))))}</span>
                </div>
            }
        };
        view! {
            <p class="m-0 text-[0.8125rem] font-semibold text-ui-beo-ink" data-testid="nguon-dat">{format!("✓ Đọc được {}: {} dòng, {} cột", k.ten, fmt_int(k.so_dong as i64), k.cot.len())}</p>
            <div class="flex flex-wrap gap-3">{o("Cột làm mã", "cot-ma", true, &k.cot)} {o("Cột tên in trên tem", "cot-ten", false, &k.cot)}</div>
        }.into_any()
    });
    let dat = move || kiem_kq.with(|k| k.as_ref().is_some_and(|k| k.dat));

    view! {
        <section class=KHUNG>
            <label class=format!("{NHAN_O} max-w-[36rem]")>"Tên mẫu"
                <input type="text" class=O_NHAP maxlength="100" data-testid="ten-mau" prop:value=move || ten.get() on:input=move |ev| ten.set(event_target_value(&ev)) />
            </label>
        </section>
        <section class=KHUNG>
            <h2 class=H2>"1. Nguồn mã"</h2>
            <div class="flex flex-wrap gap-1.5">{nut_loai(Loai::Db)} {nut_loai(Loai::Sheet)}</div>
            {email}
            <div class="flex flex-wrap items-end gap-2">
                {o_nguon}
                <button type="button" class=NUT_CHINH data-testid="kiem-nguon" disabled=move || doc.pending().get() on:click=move |_| { doc.dispatch(false); }>
                    {move || if doc.pending().get() { "Đang đọc…" } else { "Kiểm tra nguồn" }}
                </button>
            </div>
            {kq_nguon}
        </section>
        <section class=KHUNG>
            <h2 class=H2>"2. Form mở ra khi quét"</h2>
            <div class="flex flex-wrap gap-x-6 gap-y-2">
                {FORM.map(|(khoa, ten, _)| view! {
                    <label class="flex items-center gap-2 text-sm">
                        <input type="checkbox" class="size-4" data-testid=format!("form-{khoa}") prop:checked=move || ch.with(|c| c.form.iter().any(|f| f == khoa))
                            on:change=move |ev| { let co = event_target_checked(&ev); ch.update(|c| { c.form.retain(|f| f != khoa); if co { c.form.push(khoa.into()); } }) } />
                        {ten}
                        <span class=format!("{NHAN} {XAM}")>"Bắt buộc đăng nhập"</span>
                    </label>
                }).collect_view()}
            </div>
        </section>
        <section class=KHUNG>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h2 class=H2>"3. Kiểm tra và xem mẫu"</h2>
                <button type="button" class=NUT_CHINH data-testid="kiem-mau" disabled=move || kiem.pending().get() || !nguon_kq.with(|k| k.as_ref().is_some_and(|k| k.ok)) on:click=move |_| { kiem.dispatch(()); }>
                    {move || if kiem.pending().get() { "Đang kiểm tra…" } else { "Kiểm tra" }}
                </button>
            </div>
            {move || kiem_kq.get().map(|k| view! {
                <div class="flex flex-wrap items-start gap-4" data-testid="ket-qua-kiem">
                    <ul class="m-0 flex min-w-[20rem] flex-1 list-none flex-col gap-1.5 p-0 text-[0.8125rem]">
                        {k.muc.into_iter().map(|m| view! {
                            <li class="flex gap-2">
                                <span class=if m.ok { "font-bold text-ui-beo-ink" } else { "font-bold text-ui-late-ink" } aria-label=if m.ok { "Đạt" } else { "Chưa đạt" }>{if m.ok { "✓" } else { "✗" }}</span>
                                <span class="min-w-0 break-words"><b class="font-semibold">{m.ten}</b>": "{m.chi_tiet}</span>
                            </li>
                        }).collect_view()}
                    </ul>
                    {(!k.tem.is_empty()).then(|| view! { <div class="w-[17rem] shrink-0 [&>svg]:block [&>svg]:w-full" data-testid="tem-mau" inner_html=k.tem></div> })}
                </div>
            })}
            <div class="flex flex-wrap items-center justify-end gap-3">
                <label class="flex items-center gap-2 text-sm">
                    <input type="checkbox" class="size-4" data-testid="dong-y" disabled=move || !dat() prop:checked=move || dong_y.get() on:change=move |ev| dong_y.set(event_target_checked(&ev)) />
                    "Đồng ý mẫu"
                </label>
                <button type="button" class=NUT_CHINH data-testid="luu-mau" disabled=move || !dat() || !dong_y.get() || luu.pending().get() on:click=move |_| { luu.dispatch(()); }>
                    {move || if luu.pending().get() { "Đang lưu…" } else { "Lưu mẫu" }}
                </button>
            </div>
        </section>
    }
}
