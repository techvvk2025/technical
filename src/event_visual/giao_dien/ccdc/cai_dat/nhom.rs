//! Ô 13: Nhóm thiết bị (người dùng chọn 1a 2b 3a 4a, 22/12/2026). Mỗi dòng là một Nhóm thiết bị của Danh sách thiết bị:
//! Nhóm · Mã nhóm (phần nhóm trong ID thiết bị) · Kiểu đếm (A số lượng nhập tay / B từng cái tự đếm) · Thiết bị trong
//! nhóm (chọn từ Danh mục thiết bị) · Từ khóa BEO (4a, 24/12/2026: ô O22, O26 không có từ khóa nào thì không tính nhóm đó). Nút "Lưu" chỉ sáng khi có thay đổi.
//! Bên dưới: "ID chờ admin xác nhận": admin tích từng ID rồi bấm "Xác nhận đổi ID" (sáng khi đã tích ít nhất một ID);
//! người khác chỉ xem danh sách.
//! Điện thoại: mỗi nhóm 2 hàng (tên · mã · kiểu đếm, rồi thiết bị), không có hàng tiêu đề cột.
//! Số nhóm cố định theo Danh sách thiết bị nên các dòng dựng một lần, chỉ ô bên trong đổi theo dữ liệu (gõ không mất con trỏ).

use super::super::chung::*;
use super::luu_khung;
use crate::event_visual::api::ccdc::*;
use leptos::prelude::*;

const O_MA: &str = "h-8 w-20 rounded-md border border-ui-line-strong bg-ui-surface px-2 text-center text-sm uppercase disabled:bg-ui-chip-soft";
const CHIP: &str = "inline-flex h-7 items-center gap-1 rounded-md bg-ui-chip px-2 text-xs font-semibold text-ui-ink-2";

#[component]
pub fn Nhom(s: CcdcSettings, tai_lai: Callback<()>) -> impl IntoView {
    let goc = s.nhom.clone();
    let dong = RwSignal::new(goc.clone());
    let doi = Memo::new({
        let goc = goc.clone();
        move |_| dong.with(|d| *d != goc)
    });
    let msg = RwSignal::new(None::<Result<String, String>>);
    let dang = RwSignal::new(false);
    let mo = expect_context::<super::MoKhung>().nhom;
    let sua = s.sua_nhom;
    // (id, tên, sửa được) của thiết bị trong Danh mục người này xem được
    let tb = StoredValue::new(s.thiet_bi.iter().map(|t| (t.id.clone(), t.ten.clone(), t.sua_duoc)).collect::<Vec<_>>());
    let ten_tb = move |id: &str| tb.with_value(|v| v.iter().find(|x| x.0 == id).map(|x| (x.1.clone(), x.2)));
    let luu = move |_| {
        let rows = dong.get_untracked();
        luu_khung(dang, msg, tai_lai, move || ccdc_luu_nhom(rows));
    };
    // Mã nhóm đang trùng (5b: app báo, người dùng tự sửa)
    let trung = Memo::new(move |_| {
        dong.with(|d| {
            let ma: Vec<String> = d.iter().map(|n| n.ma.trim().to_uppercase()).collect();
            ma.iter().filter(|m| !m.is_empty() && ma.iter().filter(|x| x == m).count() > 1).cloned().collect::<Vec<_>>()
        })
    });

    let hang = goc
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let ma = move || dong.with(|d| d.get(i).map(|x| x.ma.clone()).unwrap_or_default());
            let kieu_a = move || dong.with(|d| d.get(i).is_some_and(|x| x.kieu_dem == "A"));
            let bi_trung = move || trung.with(|t| t.contains(&ma().trim().to_uppercase()));
            let chips = move || {
                dong.with(|d| d.get(i).map(|x| x.thiet_bi.clone()).unwrap_or_default())
                    .into_iter()
                    .map(|id| {
                        let (ten, sua_tb) = ten_tb(&id).unwrap_or_default();
                        let bo = id.clone();
                        view! {
                            <span class=CHIP>
                                {ten}
                                {(sua && sua_tb).then(|| view! {
                                    <button
                                        type="button"
                                        class="cursor-pointer text-ui-muted hover:text-ui-danger"
                                        aria-label="Bỏ khỏi nhóm"
                                        on:click=move |_| dong.update(|d| if let Some(x) = d.get_mut(i) { x.thiet_bi.retain(|t| *t != bo) })
                                    >"×"</button>
                                })}
                            </span>
                        }
                    })
                    .collect_view()
            };
            // Ô chọn thêm: thiết bị sửa được, chưa thuộc nhóm nào (một thiết bị chỉ thuộc một nhóm)
            let them = move || {
                let co: Vec<(String, String)> = dong.with(|d| {
                    tb.with_value(|v| v.iter().filter(|x| x.2 && !d.iter().any(|n| n.thiet_bi.contains(&x.0))).map(|x| (x.0.clone(), x.1.clone())).collect())
                });
                (sua && !co.is_empty()).then(|| {
                    view! {
                        <select
                            class="h-7 cursor-pointer rounded-md border border-dashed border-ui-line-strong bg-ui-surface px-1 text-xs text-ui-ink-2"
                            aria-label="Thêm thiết bị vào nhóm"
                            on:change=move |ev| {
                                let v = event_target_value(&ev);
                                if !v.is_empty() {
                                    dong.update(|d| if let Some(x) = d.get_mut(i) { x.thiet_bi.push(v) });
                                }
                            }
                        >
                            <option value="" selected=true>"+ Thêm thiết bị"</option>
                            {co.into_iter().map(|(id, ten)| view! { <option value=id>{ten}</option> }).collect_view()}
                        </select>
                    }
                })
            };
            view! {
                <tr class="border-t border-ui-line-soft align-top max-md:grid max-md:grid-cols-[minmax(0,1fr)_auto_auto] max-md:items-center">
                    <td class="px-2 py-1.5 font-semibold whitespace-nowrap">{n.ten.clone()}</td>
                    <td class="px-2 py-1.5">
                        <input
                            class=O_MA
                            maxlength="8"
                            disabled=!sua
                            aria-label="Mã nhóm"
                            prop:value=ma
                            on:input=move |ev| { let v = event_target_value(&ev); dong.update(|d| if let Some(x) = d.get_mut(i) { x.ma = v }) }
                        />
                        <Show when=bi_trung>
                            <div class="mt-0.5 text-xs text-ui-danger">"Trùng mã"</div>
                        </Show>
                    </td>
                    <td class="px-2 py-1.5">
                        <select
                            class="h-8 cursor-pointer rounded-md border border-ui-line-strong bg-ui-surface px-1 text-xs disabled:cursor-default disabled:bg-ui-chip-soft"
                            disabled=!sua
                            aria-label="Kiểu đếm"
                            prop:value=move || if kieu_a() { "A" } else { "B" }
                            on:change=move |ev| { let v = event_target_value(&ev); dong.update(|d| if let Some(x) = d.get_mut(i) { x.kieu_dem = v }) }
                        >
                            <option value="B">"B · Từng cái (tự đếm)"</option>
                            <option value="A">"A · Số lượng (nhập tay)"</option>
                        </select>
                    </td>
                    <td class="px-2 py-1.5 max-md:col-span-3 max-md:pt-0">
                        <input
                            class="h-8 w-full min-w-40 rounded-md border border-ui-line-strong bg-ui-surface px-2 text-sm disabled:bg-ui-chip-soft"
                            maxlength="3000"
                            disabled=!sua
                            placeholder="Từ khóa BEO: âm thanh, loa"
                            aria-label=format!("Từ khóa BEO của nhóm {}", n.ten)
                            prop:value=move || dong.with(|d| d.get(i).map(|x| x.tu_khoa.clone()).unwrap_or_default())
                            on:input=move |ev| { let v = event_target_value(&ev); dong.update(|d| if let Some(x) = d.get_mut(i) { x.tu_khoa = v }) }
                        />
                    </td>
                    <td class="px-2 py-1.5 max-md:col-span-3 max-md:pt-0">
                        <div class="flex flex-wrap items-center gap-1.5">{chips}{them}</div>
                    </td>
                </tr>
            }
        })
        .collect_view();

    view! {
        <section class=KHUNG>
            <div class="flex flex-wrap items-center gap-2 border-b border-ui-line px-4 py-2.5">
                <h2 class="m-0 text-base font-bold">"Nhóm thiết bị"</h2>
                <NutAnHien mo/>
                <span class="ml-auto"><LoiNhan msg/></span>
                {sua.then(|| view! { <button type="button" class=NUT_CHINH on:click=luu disabled=move || dang.get() || !doi.get()>"Lưu"</button> })}
            </div>
            // Dựng một lần, thu gọn bằng ẩn (dòng dựng sẵn không dựng lại được trong <Show>)
            <div class:hidden=move || !mo.get()>
                <p class="m-0 px-4 pt-2 text-xs text-ui-muted">
                    "Nhóm lấy từ Danh sách thiết bị. Kiểu B: Có trong kho tự đếm số thiết bị cùng nhóm, cùng tên trong Danh sách thiết bị (không tính thiết bị đã ngưng sử dụng hoặc đã xóa). Kiểu A: nhập tay ở Danh mục thiết bị. Nhóm có Từ khóa BEO: phiếu không có từ khóa nào ở ô Kỹ thuật và Biểu ngữ & phông màn thì không tính thiết bị của nhóm. Đổi nhóm hoặc mã nhóm thì ID thiết bị chỉ đổi khi admin xác nhận."
                </p>
                <div class="bang-cuon">
                    <table class="w-full border-collapse text-sm">
                        <thead class="max-md:hidden">
                            <tr>
                                <th class=TH>"Nhóm"</th>
                                <th class=format!("{TH} w-24")>"Mã nhóm"</th>
                                <th class=format!("{TH} w-48")>"Kiểu đếm"</th>
                                <th class=format!("{TH} w-64")>"Từ khóa BEO"</th>
                                <th class=TH>"Thiết bị trong nhóm"</th>
                            </tr>
                        </thead>
                        <tbody>{hang}</tbody>
                    </table>
                </div>
                <DoiMa s=s.clone() tai_lai/>
            </div>
        </section>
    }
}

/// ID chờ admin xác nhận đổi (2b, quy tắc đổi mã: admin xác nhận từng ID).
#[component]
fn DoiMa(s: CcdcSettings, tai_lai: Callback<()>) -> impl IntoView {
    if s.doi_ma.is_empty() {
        return ().into_any();
    }
    let admin = s.xac_nhan_ma;
    let tat_ca: Vec<String> = s.doi_ma.iter().map(|d| d.id.clone()).collect();
    let chon = RwSignal::new(Vec::<String>::new());
    let msg = RwSignal::new(None::<Result<String, String>>);
    let dang = RwSignal::new(false);
    let xac_nhan = move |_| {
        let ids = chon.get_untracked();
        luu_khung(dang, msg, tai_lai, move || ccdc_xac_nhan_doi_ma(ids));
    };
    let hang = s
        .doi_ma
        .iter()
        .map(|d| {
            let id = d.id.clone();
            let id2 = d.id.clone();
            view! {
                <li class="flex flex-wrap items-center gap-2 py-1 text-sm">
                    {admin.then(|| view! {
                        <input
                            type="checkbox"
                            class="size-4 accent-ui-accent"
                            aria-label="Chọn ID này"
                            prop:checked=move || chon.with(|c| c.contains(&id))
                            on:change=move |ev| {
                                let v = event_target_checked(&ev);
                                let id = id2.clone();
                                chon.update(|c| { c.retain(|x| *x != id); if v { c.push(id) } })
                            }
                        />
                    })}
                    <span class="font-semibold">{d.ten.clone()}</span>
                    <code class="text-xs text-ui-muted">{d.ma_cu.clone()}</code>
                    <span aria-hidden="true">"→"</span>
                    <code class="text-xs font-semibold text-ui-ink">{d.ma_moi.clone()}</code>
                </li>
            }
        })
        .collect_view();
    view! {
        <div class="mx-4 my-3 rounded-lg border border-[#f0d9a8] bg-[#fdf7ea] px-3 py-2">
            <div class="flex flex-wrap items-center gap-2">
                <b class="text-sm">{format!("ID chờ admin xác nhận ({})", s.doi_ma.len())}</b>
                <span class="ml-auto"><LoiNhan msg/></span>
                {admin.then(|| view! {
                    <button type="button" class=NUT on:click=move |_| chon.set(tat_ca.clone())>"Chọn hết"</button>
                    <button type="button" class=NUT_CHINH on:click=xac_nhan disabled=move || dang.get() || chon.with(|c| c.is_empty())>"Xác nhận đổi ID"</button>
                })}
            </div>
            {(!admin).then(|| view! { <p class="m-0 text-xs text-ui-muted">"ID thiết bị chỉ đổi khi admin xác nhận."</p> })}
            <ul class="m-0 list-none p-0">{hang}</ul>
        </div>
    }
    .into_any()
}
