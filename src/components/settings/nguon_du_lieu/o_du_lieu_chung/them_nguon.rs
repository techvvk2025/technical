//! Thêm nguồn / Sửa nguồn, 3 bước: Chọn nguồn → Ghép cột → Xem trước. Bản vẽ: NguonDuLieu_DLC_ThemNguon1, 2, 3.
//! Tới nút "Lưu và đồng bộ" mới ghi; các bước trước chỉ đọc Sheet.

use std::collections::BTreeMap;

use leptos::prelude::*;

use super::super::chung::{interval_label, CANCEL_CLASS, ERROR_CLASS, INPUT_CLASS, INTERVAL_CHOICES, LABEL_CLASS, NETWORK_ERROR, SMALL_BTN_CLASS, SUBMIT_CLASS};
use super::{CHIP_CHU_Y, CHIP_LOI, CHIP_OK, CHIP_TIN, TD, TH};
use crate::api::du_lieu_chung::{dlc_doc_thu, dlc_luu_nguon, dlc_nguon, dlc_xem_truoc, DanhSach, DocThu, NguonInput, XemTruoc};
use crate::components::format::fmt_int;
use crate::components::modal::Modal;
use crate::components::toast::Toasts;

const CHON: &str = "h-9 w-full min-w-[9.375rem] rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-[0.8125rem] text-ui-ink";

fn so(n: usize) -> String {
    fmt_int(n as i64)
}

/// Ghép cột sau khi đọc được Sheet: giữ các cột đang ghép còn trên Sheet; không còn cột nào thì lấy gợi ý.
fn ghep_sau_khi_doc(cu: &BTreeMap<String, String>, d: &DocThu) -> BTreeMap<String, String> {
    let con: BTreeMap<String, String> = cu.iter().filter(|(_, h)| d.tieu_de.contains(h)).map(|(k, h)| (k.clone(), h.clone())).collect();
    if con.is_empty() { d.goi_y.clone() } else { con }
}

#[component]
pub(super) fn ThemNguon(ds: DanhSach, id: String, on_close: Callback<()>, on_saved: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let sua = !id.is_empty();
    let n = RwSignal::new(NguonInput { id: id.clone(), danh_sach_id: ds.id.clone(), hang_tieu_de: 1, tu_dong_bo: 0, ..Default::default() });
    let hang = RwSignal::new("1".to_string());
    let buoc = RwSignal::new(1u8);
    let doc = RwSignal::new(None::<DocThu>);
    let xem = RwSignal::new(None::<XemTruoc>);
    let error = RwSignal::new(None::<String>);
    let san_sang = RwSignal::new(!sua);

    let doc_thu = Action::new(|v: &NguonInput| {
        let v = v.clone();
        async move { (v.clone(), dlc_doc_thu(v).await) }
    });
    let xem_truoc = Action::new(|v: &NguonInput| {
        let v = v.clone();
        async move { dlc_xem_truoc(v).await }
    });
    let luu = Action::new(|v: &NguonInput| {
        let v = v.clone();
        async move { dlc_luu_nguon(v).await }
    });
    let busy = Signal::derive(move || doc_thu.pending().get() || xem_truoc.pending().get() || luu.pending().get());

    // Sửa: nạp nội dung đang lưu rồi tự đọc Sheet
    if sua {
        let nap = Action::new(move |_: &()| {
            let id = id.clone();
            async move { dlc_nguon(id).await }
        });
        nap.dispatch(());
        Effect::new(move |_| match nap.value().get() {
            Some(Ok(Some(v))) => {
                hang.set(v.hang_tieu_de.to_string());
                n.set(v.clone());
                san_sang.set(true);
                doc_thu.dispatch(v);
            }
            Some(Ok(None)) => error.set(Some("Không tìm thấy nguồn này. Đóng cửa sổ rồi tải lại trang.".into())),
            Some(Err(_)) => error.set(Some(NETWORK_ERROR.into())),
            None => {}
        });
    }
    let kiem_tra = move || {
        error.set(None);
        doc.set(None);
        match hang.get_untracked().trim().parse::<i32>() {
            Ok(h) if (1..=50).contains(&h) => {
                n.update(|n| n.hang_tieu_de = h);
                doc_thu.dispatch(n.get_untracked());
            }
            _ => error.set(Some("Hàng tiêu đề phải là số từ 1 đến 50".into())),
        }
    };
    Effect::new(move |_| {
        let Some((hoi, kq)) = doc_thu.value().get() else { return };
        // Người dùng đã đổi link hay tab trong lúc chờ: bỏ kết quả cũ
        if untrack(|| n.with(|n| (&n.link, &n.tab, n.hang_tieu_de) != (&hoi.link, &hoi.tab, hoi.hang_tieu_de))) {
            return;
        }
        let d = kq.unwrap_or_else(|_| DocThu { message: NETWORK_ERROR.into(), ..Default::default() });
        if d.ok {
            n.update(|n| {
                n.tab = d.tab.clone();
                n.ghep = ghep_sau_khi_doc(&n.ghep, &d);
            });
        }
        doc.set(Some(d));
    });
    Effect::new(move |_| match xem_truoc.value().get() {
        Some(Ok(x)) => xem.set(Some(x)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.into())),
        None => {}
    });
    Effect::new(move |_| match luu.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message);
            on_saved.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.into())),
        None => {}
    });

    let doc_ok = Signal::derive(move || doc.with(|d| d.as_ref().is_some_and(|d| d.ok)));
    let cot = StoredValue::new(ds.cot.clone());
    let so_ghep = Signal::derive(move || cot.with_value(|c| n.with(|n| c.iter().filter(|c| n.ghep.contains_key(&c.key)).count())));
    let thieu = Signal::derive(move || {
        cot.with_value(|c| n.with(|n| c.iter().filter(|c| c.bat_buoc && !n.ghep.contains_key(&c.key)).map(|c| c.ten.clone()).collect::<Vec<_>>()))
    });
    let duoc_tiep = Signal::derive(move || match buoc.get() {
        1 => doc_ok.get() && n.with(|n| !n.ten.trim().is_empty()),
        2 => thieu.with(|t| t.is_empty()),
        _ => xem.with(|x| x.as_ref().is_some_and(|x| x.ok)),
    });
    let tiep = move |_| {
        error.set(None);
        match buoc.get_untracked() {
            1 => buoc.set(2),
            2 => {
                xem.set(None);
                buoc.set(3);
                xem_truoc.dispatch(n.get_untracked());
            }
            _ => {
                luu.dispatch(n.get_untracked());
            }
        }
    };
    let ten_ds = ds.ten.clone();

    view! {
        <Modal title=if sua { "Sửa nguồn" } else { "Thêm nguồn" } on_close=on_close wide=true>
            <p class="-mt-4 mb-4 text-xs text-slate-400">{let t = ds.ten.clone(); move || n.with(|n| if n.ten.trim().is_empty() { t.clone() } else { format!("{t} · {}", n.ten) })}</p>
            <ThanhBuoc buoc=buoc />
            <div class:hidden=move || buoc.get() != 1>
                {move || (!san_sang.get()).then(|| view! { <p class="text-sm text-slate-400">"Đang tải…"</p> })}
                <Buoc1 ten_ds=ten_ds n=n hang=hang doc=doc busy=busy dang_doc=doc_thu.pending().into() on_kiem=Callback::new(move |_| kiem_tra()) />
            </div>
            {move || (buoc.get() == 2).then(|| view! { <Buoc2 cot=cot n=n doc=doc moi=!sua so_ghep=so_ghep thieu=thieu /> })}
            {move || (buoc.get() == 3).then(|| view! { <Buoc3 cot=cot xem=xem dang=xem_truoc.pending().into() moi=!sua /> })}
            <p class=format!("mt-4 {ERROR_CLASS}") class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
            <div class="mt-6 flex flex-wrap justify-end gap-2">
                {move || if buoc.get() == 1 {
                    view! { <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button> }.into_any()
                } else {
                    view! {
                        <button type="button" class=CANCEL_CLASS disabled=move || busy.get() on:click=move |_| { error.set(None); buoc.update(|b| *b -= 1); }>"Quay lại"</button>
                    }.into_any()
                }}
                <button type="button" class=SUBMIT_CLASS disabled=move || busy.get() || !duoc_tiep.get() on:click=tiep data-testid="nut-tiep">
                    {move || match buoc.get() {
                        1 => "Tiếp: Ghép cột",
                        2 => "Tiếp: Xem trước",
                        _ if luu.pending().get() => "Đang lưu và đồng bộ…",
                        _ => "Lưu và đồng bộ",
                    }}
                </button>
            </div>
        </Modal>
    }
}

#[component]
fn ThanhBuoc(buoc: RwSignal<u8>) -> impl IntoView {
    let cac = [(1u8, "Chọn nguồn"), (2, "Ghép cột"), (3, "Xem trước")]
        .into_iter()
        .map(|(i, ten)| {
            view! {
                <li class="flex items-center gap-1.5" aria-current=move || (buoc.get() == i).then_some("step")>
                    <span class=move || {
                        let c = match buoc.get() {
                            b if b == i => "bg-ui-accent-2 text-ui-surface",
                            b if b > i => "bg-ui-count-1-bg text-ui-count-1-ink",
                            _ => "bg-ui-chip text-ui-muted",
                        };
                        format!("inline-flex size-6 items-center justify-center rounded-full text-xs font-semibold {c}")
                    }>{move || if buoc.get() > i { "✔".to_string() } else { i.to_string() }}</span>
                    <span class=move || if buoc.get() == i { "text-sm font-semibold text-ui-ink" } else { "text-sm text-ui-muted" }>{ten}</span>
                </li>
            }
        })
        .collect_view();
    view! { <ol class="mb-4 flex list-none flex-wrap items-center gap-x-4 gap-y-1.5 p-0">{cac}</ol> }
}

#[component]
fn Buoc1(
    ten_ds: String,
    n: RwSignal<NguonInput>,
    hang: RwSignal<String>,
    doc: RwSignal<Option<DocThu>>,
    busy: Signal<bool>,
    dang_doc: Signal<bool>,
    on_kiem: Callback<()>,
) -> impl IntoView {
    let tu_dong = std::iter::once((0, "Chỉ khi bấm".to_string()))
        .chain(INTERVAL_CHOICES.iter().map(|m| (*m, interval_label(*m))))
        .map(|(m, t)| view! { <option value=m.to_string() selected=move || n.with(|n| n.tu_dong_bo) == m>{t}</option> })
        .collect_view();
    let tabs = Memo::new(move |_| doc.with(|d| d.as_ref().map(|d| d.tabs.clone()).unwrap_or_default()));
    view! {
        <div class="space-y-4">
            <div>
                <span class=LABEL_CLASS>"Danh sách"</span>
                <p class="flex h-11 items-center rounded-xl border border-white/10 bg-white/5 px-3.5 text-sm text-white">{ten_ds}</p>
            </div>
            <label class="block">
                <span class=LABEL_CLASS>"Tên nguồn * (không trùng tên nguồn khác)"</span>
                <input type="text" class=INPUT_CLASS maxlength="60" placeholder="Ví dụ: Vật tư kho"
                    prop:value=move || n.with(|n| n.ten.clone())
                    on:input=move |ev| { let v = event_target_value(&ev); n.update(|n| n.ten = v); } />
            </label>
            <label class="block">
                <span class=LABEL_CLASS>"Link Google Sheet *"</span>
                <input type="text" class=INPUT_CLASS autocomplete="off" spellcheck="false" placeholder="Dán ID hoặc link https://docs.google.com/spreadsheets/d/…"
                    prop:value=move || n.with(|n| n.link.clone())
                    on:input=move |ev| { let v = event_target_value(&ev); n.update(|n| { n.link = v; n.tab.clear(); }); doc.set(None); } />
            </label>
            <div class="grid gap-4 sm:grid-cols-[2fr_1fr]">
                <label class="block">
                    <span class=LABEL_CLASS>"Tab *"</span>
                    <select class=INPUT_CLASS disabled=move || busy.get() || tabs.with(|t| t.is_empty())
                        on:change=move |ev| { let v = event_target_value(&ev); n.update(|n| n.tab = v); on_kiem.run(()); }>
                        {move || {
                            let dang = n.with(|n| n.tab.clone());
                            let t = tabs.get();
                            if t.is_empty() {
                                let chu = if dang.is_empty() { "Bấm Kiểm tra kết nối để chọn tab".to_string() } else { dang };
                                return view! { <option value="" selected=true>{chu}</option> }.into_any();
                            }
                            t.into_iter().map(|t| { let s = t == dang; view! { <option value=t.clone() selected=s>{t.clone()}</option> } }).collect_view().into_any()
                        }}
                    </select>
                </label>
                <label class="block">
                    <span class=LABEL_CLASS>"Hàng tiêu đề"</span>
                    <input type="text" inputmode="numeric" class=INPUT_CLASS
                        prop:value=move || hang.get()
                        on:input=move |ev| { hang.set(event_target_value(&ev)); doc.set(None); } />
                </label>
            </div>
            <div>
                <span class=LABEL_CLASS>"Chiều đồng bộ *"</span>
                <div class="flex flex-wrap gap-2 text-sm">
                    {[(false, "Chỉ đọc (Sheet → app)"), (true, "Hai chiều (Sheet ⇄ app)")].map(|(v, ten)| view! {
                        <label class=move || format!("inline-flex h-10 cursor-pointer items-center gap-2 rounded-xl border px-3.5 text-ui-ink {}", if n.with(|n| n.hai_chieu == v) { "border-ui-accent-2" } else { "border-ui-line" })>
                            <input type="radio" name="dlc-chieu" class="accent-ui-accent-2" prop:checked=move || n.with(|n| n.hai_chieu == v) on:change=move |_| n.update(|n| n.hai_chieu = v) />
                            {ten}
                        </label>
                    }).collect_view()}
                </div>
            </div>
            <label class="block">
                <span class=LABEL_CLASS>"Tự đồng bộ"</span>
                <select class=INPUT_CLASS on:change=move |ev| { let m = event_target_value(&ev).parse().unwrap_or(0); n.update(|n| n.tu_dong_bo = m); }>{tu_dong}</select>
            </label>
            <div class="flex flex-wrap items-center gap-2">
                <button type="button" class=SMALL_BTN_CLASS disabled=move || busy.get() || n.with(|n| n.link.trim().is_empty()) on:click=move |_| on_kiem.run(())>
                    {move || if dang_doc.get() { "Đang kiểm tra…" } else { "Kiểm tra kết nối" }}
                </button>
                {move || doc.get().map(|d| if d.ok {
                    view! { <span class=CHIP_OK data-testid="doc-duoc">{format!("✔ {}", d.message)}</span> }.into_any()
                } else {
                    view! { <p class=format!("w-full {ERROR_CLASS}") role="alert">{d.message}</p> }.into_any()
                })}
            </div>
        </div>
    }
}

#[component]
fn Buoc2(
    cot: StoredValue<Vec<crate::api::du_lieu_chung::Cot>>,
    n: RwSignal<NguonInput>,
    doc: RwSignal<Option<DocThu>>,
    moi: bool,
    so_ghep: Signal<usize>,
    thieu: Signal<Vec<String>>,
) -> impl IntoView {
    let d = StoredValue::new(doc.get_untracked().unwrap_or_default());
    let hang = cot
        .get_value()
        .into_iter()
        .map(|c| {
            let key = StoredValue::new(c.key.clone());
            let dang = Memo::new(move |_| n.with(|n| n.ghep.get(&key.get_value()).cloned()));
            let lua = d
                .with_value(|d| d.tieu_de.clone())
                .into_iter()
                .map(|t| {
                    let so = t.clone();
                    view! { <option value=t.clone() selected=move || dang.with(|x| x.as_ref() == Some(&so))>{t.clone()}</option> }
                })
                .collect_view();
            let goi_y = Signal::derive(move || moi && dang.with(|x| x.is_some() && d.with_value(|d| d.goi_y.get(&key.get_value()) == x.as_ref())));
            let mau = move || {
                dang.with(|x| {
                    let t = x.as_ref()?;
                    d.with_value(|d| d.tieu_de.iter().position(|h| h == t).and_then(|i| d.mau.get(i).cloned()))
                })
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "—".into())
            };
            view! {
                <tr data-cot=c.key.clone()>
                    <td class=format!("{TD} font-semibold")>{c.ten.clone()} {c.bat_buoc.then(|| view! { <span class="text-ui-danger">" *"</span> })}</td>
                    <td class=TD>
                        <div class="flex items-center gap-1.5">
                            <select class=CHON aria-label=format!("Cột Sheet cho {}", c.ten)
                                on:change=move |ev| {
                                    let v = event_target_value(&ev);
                                    n.update(|n| if v.is_empty() { n.ghep.remove(&key.get_value()); } else { n.ghep.insert(key.get_value(), v); });
                                }>
                                <option value="" selected=move || dang.with(|x| x.is_none())>"— Bỏ trống —"</option>
                                {lua}
                            </select>
                            {move || goi_y.get().then(|| view! { <span class=format!("{CHIP_TIN} whitespace-nowrap")>"gợi ý"</span> })}
                        </div>
                    </td>
                    <td class=format!("{TD} [overflow-wrap:anywhere]")>{mau}</td>
                </tr>
            }
        })
        .collect_view();
    let tong = cot.with_value(|c| c.len());
    let dong_mau = d.with_value(|d| d.dong_mau);
    let khong_ghep = move || {
        let dung = n.with(|n| n.ghep.values().cloned().collect::<Vec<_>>());
        d.with_value(|d| d.tieu_de.iter().filter(|h| !dung.contains(h)).cloned().collect::<Vec<_>>())
    };
    view! {
        <div data-testid="buoc-ghep-cot">
            <div class="overflow-x-auto">
                <table class="w-full border-separate border-spacing-0">
                    <thead><tr>
                        <th class=TH>"Cột trong app"</th>
                        <th class=TH>"Cột trong Sheet"</th>
                        <th class=TH>{if dong_mau > 0 { format!("Dữ liệu mẫu (dòng {dong_mau})") } else { "Dữ liệu mẫu".into() }}</th>
                    </tr></thead>
                    <tbody>{hang}</tbody>
                </table>
            </div>
            {move || {
                let k = khong_ghep();
                (!k.is_empty()).then(|| view! {
                    <p class="mt-3 flex flex-wrap items-center gap-1.5 text-xs text-ui-muted">
                        "Cột Sheet không ghép, bỏ qua khi đồng bộ:"
                        {k.into_iter().map(|h| view! { <span class="rounded-full bg-ui-chip px-2 py-0.5 text-ui-ink-2">{h}</span> }).collect_view()}
                    </p>
                })
            }}
            <p class="mt-3 flex flex-wrap items-center gap-1.5">
                <span class=CHIP_TIN data-testid="so-ghep">{move || format!("Ghép {}/{tong} cột", so_ghep.get())}</span>
                {move || {
                    let t = thieu.get();
                    if t.is_empty() {
                        view! { <span class=CHIP_OK>"✔ Đủ cột bắt buộc"</span> }.into_any()
                    } else {
                        view! { <span class=CHIP_LOI>{format!("✖ Chưa ghép: {}", t.join(", "))}</span> }.into_any()
                    }
                }}
            </p>
        </div>
    }
}

#[component]
fn Buoc3(cot: StoredValue<Vec<crate::api::du_lieu_chung::Cot>>, xem: RwSignal<Option<XemTruoc>>, dang: Signal<bool>, moi: bool) -> impl IntoView {
    move || {
        let Some(x) = xem.get() else {
            return dang.get().then(|| view! { <p class="text-sm text-slate-400" role="status">"Đang đọc Sheet…"</p> }).into_any();
        };
        if !x.ok {
            return view! { <p class=ERROR_CLASS role="alert">{x.message}</p> }.into_any();
        }
        let trong = |v: String| if v.is_empty() { "—".to_string() } else { v };
        let dau = cot.with_value(|c| c.iter().map(|c| view! { <th class=TH>{c.ten.clone()}</th> }).collect_view());
        let dong = x.dau.into_iter().map(|r| view! { <tr>{r.into_iter().map(|v| view! { <td class=TD>{trong(v)}</td> }).collect_view()}</tr> }).collect_view();
        let so_loi = x.loi.len();
        let loi = x
            .loi
            .into_iter()
            .take(50)
            .map(|l| view! { <tr><td class=format!("{TD} whitespace-nowrap")>{format!("Dòng {}", so(l.line))}</td><td class=TD>{l.message}</td><td class=format!("{TD} text-ui-muted")>{l.hint}</td></tr> })
            .collect_view();
        view! {
            <div data-testid="buoc-xem-truoc">
                <p class="flex flex-wrap gap-1.5">
                    <span class=CHIP_OK>{format!("{} dòng đọc", so(x.dong_doc))}</span>
                    <span class=CHIP_OK>{format!("{} mục {}", so(x.se_them), if moi { "sẽ thêm" } else { "sau khi ghép" })}</span>
                    {(x.se_ngung > 0).then(|| view! { <span class=CHIP_CHU_Y data-testid="se-ngung">{format!("⚠ {} mục đang có sẽ chuyển sang Ngừng", fmt_int(x.se_ngung))}</span> })}
                    {x.trung.into_iter().map(|(ten, n)| view! { <span class=CHIP_CHU_Y>{format!("⚠ {} mã trùng với {ten}", fmt_int(n))}</span> }).collect_view()}
                    {(x.dong_loi > 0).then(|| view! { <span class=CHIP_LOI>{format!("✖ {} dòng lỗi", so(x.dong_loi))}</span> })}
                </p>
                <h3 class="mb-1 mt-4 text-sm font-semibold text-ui-ink">"5 dòng đầu sau khi ghép"</h3>
                <div class="overflow-x-auto">
                    <table class="w-full min-w-[53.75rem] border-separate border-spacing-0"><thead><tr>{dau}</tr></thead><tbody>{dong}</tbody></table>
                </div>
                {(so_loi > 0).then(|| view! {
                    <h3 class="mb-1 mt-4 text-sm font-semibold text-ui-ink">"Dòng lỗi"</h3>
                    <div class="overflow-x-auto">
                        <table class="w-full border-separate border-spacing-0">
                            <thead><tr><th class=TH>"Dòng Sheet"</th><th class=TH>"Lỗi"</th><th class=TH>"Cách xử lý"</th></tr></thead>
                            <tbody>{loi}</tbody>
                        </table>
                    </div>
                    {(so_loi > 50).then(|| view! { <p class="mt-1 text-xs text-ui-muted">"Đang hiện 50 dòng đầu; sau khi lưu xem đủ ở \"Chi tiết lỗi\" của nguồn."</p> })}
                })}
            </div>
        }
        .into_any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn giu_cot_dang_ghep_hoac_lay_goi_y() {
        let m = |v: &[(&str, &str)]| v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<BTreeMap<_, _>>();
        let d = DocThu { tieu_de: vec!["MÃ".into(), "TÊN".into()], goi_y: m(&[("ma", "MÃ"), ("ten", "TÊN")]), ..Default::default() };
        assert_eq!(ghep_sau_khi_doc(&m(&[]), &d), d.goi_y);
        // cột "TÊN" người dùng đã bỏ trống thì không tự ghép lại; cột không còn trên Sheet thì bỏ
        assert_eq!(ghep_sau_khi_doc(&m(&[("ma", "MÃ"), ("loai", "LOẠI")]), &d), m(&[("ma", "MÃ")]));
        assert_eq!(ghep_sau_khi_doc(&m(&[("loai", "LOẠI")]), &d), d.goi_y);
    }
}
