//! Danh sách mã của một mẫu: lọc có điều kiện, tick chọn, tải ảnh từng mã, in tem, tải ảnh nhiều mã.

use leptos::prelude::*;

use super::*;
use crate::components::format::fmt_int;
use crate::components::ui::{NutAnHien, PhanTrang};

#[component]
pub(super) fn DanhSachMa(t: TrangMa, loc: RwSignal<LocMa>, chon: RwSignal<BTreeSet<String>>, moi: RwSignal<u32>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let id = StoredValue::new(t.mau.id.clone());
    let l = loc.get_untracked();
    let dang_loc = !l.tim.trim().is_empty() || l.cot.iter().any(|c| !c.is_empty());
    // Bảng dài thu gọn khi mở trang; đang lọc, đã sang trang khác hoặc đã tick thì mở sẵn
    let mo = RwSignal::new(dang_loc || l.trang > 1 || chon.with_untracked(|c| !c.is_empty()));
    let tong = t.tong;
    let het = Action::new(move |_: &()| async move {
        match tool_qr_ma_het(LocMa { mau: id.get_value(), ..loc.get_untracked() }).await {
            Ok(m) => {
                if tong as usize > m.len() {
                    toasts.push(false, format!("Mỗi lần tối đa {} mã: đã chọn {} mã đầu.", fmt_int(IN_TOI_DA as i64), fmt_int(m.len() as i64)));
                }
                chon.set(m.into_iter().collect());
            }
            Err(e) => toasts.push(false, err_text(&e)),
        }
    });
    let doc_lai = Action::new(move |_: &()| async move {
        match tool_qr_doc_lai(id.get_value()).await {
            Ok(k) => toasts.push(k.ok, k.message),
            Err(e) => toasts.push(false, err_text(&e)),
        }
        moi.update(|m| *m += 1);
    });
    let so = move || chon.with(|c| c.len());
    let xuat = move |cach: &'static str, ten: &'static str, lop: &'static str| view! {
        <a class=move || format!("{lop} {NUT_LINK} {}", if so() == 0 { "pointer-events-none opacity-60" } else { "" }) aria-disabled=move || (so() == 0).to_string()
            tabindex=move || if so() == 0 { "-1" } else { "0" } href=href(&[("mau", &id.get_value()), ("xuat", cach)]) data-testid=format!("xuat-{cach}")>
            {move || if so() == 0 { ten.to_string() } else { format!("{ten} ({})", fmt_int(so() as i64)) }}
        </a>
    };
    let dau: Vec<String> = ["", "Mã", "Tên"].into_iter().map(String::from).chain(t.loc.iter().map(|c| c.ten.clone())).chain(["Ảnh QR".to_string()]).collect();
    let so_cot = t.loc.len();
    let dong = StoredValue::new(t.dong);
    let dau = StoredValue::new(dau);
    let anh = move |ma: &str, loai: &'static str| format!("{HREF}/anh?{}", build(&[("mau", id.get_value()), ("ma", ma.to_string()), ("loai", loai.to_string())]));
    view! {
        <section class=KHUNG>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h2 class=format!("{H2} min-w-0 break-words")>{t.mau.ten.clone()}</h2>
                <div class="flex flex-wrap items-center gap-1.5">
                    <span class="text-xs text-ui-muted">{format!("Đọc nguồn lúc {}", t.doc_luc)}</span>
                    <TheoQuyen feature=SUA>
                        <button type="button" class=NUT_PHU disabled=move || doc_lai.pending().get() on:click=move |_| { doc_lai.dispatch(()); }>{move || if doc_lai.pending().get() { "Đang đọc…" } else { "Đọc lại nguồn" }}</button>
                    </TheoQuyen>
                </div>
            </div>
            <div class="flex flex-wrap items-center gap-1.5">
                <input type="search" class=O_NHAP placeholder="Mã, tên" aria-label="Tìm mã, tên" prop:value=l.tim.clone() on:change=move |ev| loc.update(|l| (l.tim, l.trang) = (event_target_value(&ev), 1)) />
                {t.loc.into_iter().enumerate().map(|(i, c)| {
                    let nay = l.cot[i].clone();
                    view! {
                        <select class=CHON aria-label=c.ten.clone() on:change=move |ev| loc.update(|l| { l.cot[i] = event_target_value(&ev); l.trang = 1; })>
                            <option value="">{format!("{}: tất cả", c.ten)}</option>
                            {c.gia_tri.into_iter().map(|v| { let d = v == nay; view! { <option value=v.clone() selected=d>{v.clone()}</option> } }).collect_view()}
                        </select>
                    }
                }).collect_view()}
                {dang_loc.then(|| view! { <button type="button" class=NUT_PHU on:click=move |_| loc.set(LocMa { trang: 1, ..Default::default() })>"Xóa bộ lọc"</button> })}
            </div>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="flex flex-wrap items-center gap-2 text-[0.8125rem]">
                    <span class="font-semibold" data-testid="dem-ma">{format!("{} mã", fmt_int(tong))}</span>
                    <NutAnHien mo=mo />
                    <button type="button" class=NUT_PHU data-testid="chon-het" disabled=move || tong == 0 || het.pending().get() on:click=move |_| { het.dispatch(()); }>{format!("Chọn cả {} mã", fmt_int(tong))}</button>
                    {move || (so() > 0).then(|| view! { <button type="button" class=NUT_PHU on:click=move |_| chon.update(|c| c.clear())>"Bỏ chọn"</button> })}
                </div>
                <div class="flex flex-wrap items-center gap-1.5">{xuat("anh", "Tải ảnh", NUT_PHU)} {xuat("in", "In tem", NUT_CHINH)}</div>
            </div>
            <Show when=move || mo.get() && (tong > 0)>
                <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-ma">
                    {dau_bang(dau.get_value())}
                    <tbody>{dong.get_value().into_iter().map(|d| {
                        let (k1, k2) = (d.ma.clone(), d.ma.clone());
                        view! {
                            <tr class=move || if chon.with(|c| c.contains(&k1)) { "bg-ui-accent-bg-soft" } else { "" }>
                                <td class=format!("{TD} w-8")><input type="checkbox" class="size-4 align-middle" aria-label=format!("Chọn {}", d.ma)
                                    prop:checked={ let k = d.ma.clone(); move || chon.with(|c| c.contains(&k)) }
                                    on:change=move |ev| { let co = event_target_checked(&ev); chon.update(|c| { if co { c.insert(k2.clone()); } else { c.remove(&k2); } }) } /></td>
                                <td class=format!("{TD} break-all font-semibold")>{d.ma.clone()}</td>
                                <td class=TD>{d.ten.clone()}</td>
                                {d.cot.into_iter().take(so_cot).map(|c| view! { <td class=TD>{c}</td> }).collect_view()}
                                <td class=format!("{TD} whitespace-nowrap")>
                                    {["png", "svg"].map(|l| view! { <a class=format!("{NUT_PHU} {NUT_LINK} mr-1.5") href=anh(&d.ma, l) download rel="external">{l.to_uppercase()}</a> }).collect_view()}
                                </td>
                            </tr>
                        }
                    }).collect_view()}</tbody>
                </table></div>
                <PhanTrang trang=loc.with_untracked(|l| l.trang.max(1)) tong=(tong as usize).div_ceil(MOI_TRANG) as i64 on_toi=Callback::new(move |t: i64| loc.update(|l| l.trang = t.max(1))) />
            </Show>
        </section>
    }
}
