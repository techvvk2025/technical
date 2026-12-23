//! Bước 2: cặp cột nào ở hai bảng có cùng nội dung, cột nào dùng để nhận dạng.

use leptos::prelude::*;

use super::*;

#[component]
pub(super) fn KhopCot(p: Phien, ctx: Ctx) -> impl IntoView {
    let p = StoredValue::new(p);
    view! {
        <div class="flex flex-col gap-3" data-testid="buoc-2">
            <ChonPhu p=p.get_value() ctx=ctx />
            <Transition fallback=|| view! { <TableSkeleton /> }>
                {move || Suspend::new(async move {
                    match ctx.khop.await {
                        Ok(Some(k)) => view! { <Bang k=k p=p.get_value() ctx=ctx /> }.into_any(),
                        Ok(None) => view! { <TableSkeleton /> }.into_any(),
                        Err(e) => view! { <ErrorNotice title="Không khớp được cột." message=err_text(&e) /> }.into_any(),
                    }
                })}
            </Transition>
        </div>
    }
}

#[component]
fn Bang(k: KhopXem, p: Phien, ctx: Ctx) -> impl IntoView {
    let phu = ctx.phu.get_untracked();
    let tim = |id: &str| p.nguon.iter().find(|n| n.id == id).cloned().unwrap_or_default();
    let (a, b) = (tim(&p.chinh), tim(&phu));
    let cap = StoredValue::new(k.cap.iter().map(|c| c.cap.clone()).collect::<Vec<_>>());
    let phu = StoredValue::new(phu);
    let sua = move |f: &dyn Fn(&mut Vec<Cap>)| {
        let mut c = cap.get_value();
        f(&mut c);
        ctx.lenh(Lenh::Cap(phu.get_value(), c));
    };
    let con = |cot: &[(usize, String)], da: Vec<usize>| cot.iter().map(|c| c.0).find(|c| !da.contains(c));
    let moi = con(&a.cot, k.cap.iter().map(|c| c.cap.chinh).collect()).zip(con(&b.cot, k.cap.iter().map(|c| c.cap.phu).collect()));
    let (du, nhan_ra) = (k.du, k.nhan_ra);
    let dong = k.cap.into_iter().enumerate().map(|(i, c)| {
        // Cột đã dùng ở cặp khác thì không cho chọn nữa
        let chon = |cot: &[(usize, String)], nay: usize, la_chinh: bool| {
            let da: Vec<usize> = cap.with_value(|v| v.iter().map(|x| if la_chinh { x.chinh } else { x.phu }).collect());
            let o = cot.iter().filter(|x| x.0 == nay || !da.contains(&x.0)).map(|(j, t)| view! { <option value=j.to_string() selected=*j == nay>{t.clone()}</option> }).collect_view();
            let doi = move |ev| {
                if let Ok(j) = event_target_value(&ev).parse::<usize>() {
                    sua(&|v| if la_chinh { v[i].chinh = j } else { v[i].phu = j });
                }
            };
            let nhan = if la_chinh { "Cột bảng cần điền kết quả" } else { "Cột bảng dữ liệu" };
            view! {
                <select class=CHON aria-label=nhan
                    on:change=doi>{o}</select>
            }
        };
        let mau = if c.trung >= 60 { XANH } else if c.trung >= 25 { VANG } else { DO };
        let nd = c.cap.nhan_dang;
        view! { <tr>
            <td class=TD>{chon(&a.cot, c.cap.chinh, true)}</td>
            <td class=TD>{chon(&b.cot, c.cap.phu, false)}</td>
            <td class=TD><span class=format!("{NHAN} {mau}")>{format!("{}%", c.trung)}</span>{c.chua_ro.then(|| view! { <span class=format!("{NHAN} {VANG} ml-1")>"Có cột khác gần bằng, xem lại"</span> })}</td>
            <td class=format!("{TD} max-w-[22rem] text-ui-muted")>{c.vi_du}</td>
            <td class=TD>
                <select class=CHON aria-label="Dùng để" on:change=move |ev| { let co = event_target_value(&ev) == "1"; sua(&|v| v[i].nhan_dang = co) }>
                    <option value="1" selected=nd>"Nhận dạng"</option><option value="0" selected=!nd>"Chỉ báo lệch"</option>
                </select>
            </td>
            <td class=format!("{TD} text-right")><button type="button" class=NUT_PHU on:click=move |_| sua(&|v| { v.remove(i); })>"Bỏ"</button></td>
        </tr> }
    }).collect_view();
    let (nut_mau, ten_mau) = (RwSignal::new(false), RwSignal::new(String::new()));
    let mau = p.mau.clone();
    view! {
        <section class=KHUNG>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h2 class=H2>{format!("{}{CAN_DIEN} ↔ {} (dữ liệu)", a.ten, b.ten)}</h2>
                <div class="flex flex-wrap items-center gap-1.5">
                    {(!mau.is_empty()).then(|| view! {
                        <select class=CHON aria-label="Mẫu khớp cột đã lưu" on:change=move |ev| { let m = event_target_value(&ev); if !m.is_empty() { ctx.lenh(Lenh::DungMau(phu.get_value(), m)); } }>
                            <option value="">"Dùng mẫu đã lưu"</option>
                            {mau.into_iter().map(|(id, t)| view! { <option value=id>{t}</option> }).collect_view()}
                        </select>
                    })}
                    <button type="button" class=NUT_PHU on:click=move |_| nut_mau.update(|x| *x = !*x)>"Lưu thành mẫu"</button>
                    <button type="button" class=NUT_PHU data-testid="them-cap" disabled=moi.is_none() on:click=move |_| if let Some((x, y)) = moi { sua(&|v| v.push(Cap { chinh: x, phu: y, ..Default::default() })) }>"+ Thêm cặp cột"</button>
                </div>
            </div>
            <Show when=move || nut_mau.get()>
                <form class="flex flex-wrap items-center gap-1.5" on:submit=move |ev| { ev.prevent_default(); ctx.lenh(Lenh::LuuMau(phu.get_value(), ten_mau.get_untracked())); nut_mau.set(false); }>
                    <input type="text" class=O_NHAP aria-label="Tên mẫu" placeholder="Tên mẫu" maxlength="100" prop:value=move || ten_mau.get() on:input=move |ev| ten_mau.set(event_target_value(&ev)) />
                    <button type="submit" class=NUT_PHU>"Lưu"</button>
                    <span class="text-xs text-ui-muted">"Lần sau đọc bảng có cùng tên cột thì chọn mẫu này, khỏi khớp lại."</span>
                </form>
            </Show>
            <div class="overflow-x-auto">
                <table class=BANG data-testid="bang-khop">
                    {dau_bang(["Cột bảng cần điền kết quả", "Cột bảng dữ liệu", "Giá trị trùng", "Ví dụ trùng", "Dùng để", ""].map(String::from).to_vec())}
                    <tbody>{dong}</tbody>
                </table>
            </div>
            <p class=format!("m-0 rounded-lg px-3 py-2 text-[0.8125rem] {}", if du { XANH } else { DO }) data-testid="du-can-cu">
                {if du {
                    format!("✓ Đủ căn cứ: các cột nhận dạng phân biệt được {nhan_ra}% số dòng.")
                } else {
                    format!("Chưa đủ căn cứ: các cột nhận dạng chỉ phân biệt được {nhan_ra}% số dòng. Thêm cột tên, mã, model hoặc quy cách và để “Nhận dạng”.")
                }}
            </p>
        </section>
        {du.then(|| tiep(3))}
    }
}
