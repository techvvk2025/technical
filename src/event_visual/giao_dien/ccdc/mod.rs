//! GIAO DIỆN trang CHECKS-CC-DC (`/events/checks-cc-dc`), theo bản vẽ `CheckThietBi` (thẻ 1) và `CheckThietBi_CaiDat`
//! (thẻ 2). Từ chung → theo thẻ → theo khung:
//! - `mod.rs`: trang, tiêu đề, 2 nút thẻ; Resource của cả hai thẻ tạo ở đây (hydration: không tạo trong khung con).
//! - `chung.rs`: lớp màu, ô nhập dùng chung, tải file / in PDF trên trình duyệt.
//! - `so_luong.rs`: thẻ 1 "Số lượng thiết bị dùng cho tiệc" (dòng lọc, thông báo thiếu tiêu chuẩn, chọn tiệc, bảng).
//! - `cai_dat/`: thẻ 2 "Cài đặt" (ô 12 nguồn + người được sửa, ô 11 danh mục, ô 14 sảnh, ô 6 thông số tiêu chuẩn).
//! Người dùng chỉ thấy thiết bị, bộ phận, số lượng; ID, kiểu đếm, nhóm chỉ ở máy chủ.

mod cai_dat;
mod chung;
mod so_luong;

use super::khung::{err_text, Protected};
use crate::event_visual::api::ccdc::*;
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

pub const DUONG_DAN: &str = "/events/checks-cc-dc";

/// Bộ lọc thẻ 1 lấy từ đường dẫn: `pv` phạm vi, `d` ngày, `bp` bộ phận, `t` các tiệc đã chọn ("1,2"; "-" = không chọn tiệc nào).
pub(super) fn query_tu_url(q: &leptos_router::params::ParamsMap) -> CcdcQuery {
    let tiec = q.get("t").map(|v| if v == "-" { Vec::new() } else { v.split(',').filter_map(|x| x.parse().ok()).collect() });
    CcdcQuery { pham_vi: q.get("pv").unwrap_or_default(), ngay: q.get("d").unwrap_or_default(), bo_phan: q.get("bp").unwrap_or_default(), tiec }
}

/// Đường dẫn thẻ 1 với bộ lọc `q`.
pub(super) fn url_so_luong(q: &CcdcQuery) -> String {
    let mut parts = vec![format!("pv={}", q.pham_vi), format!("d={}", q.ngay)];
    if !q.bo_phan.is_empty() {
        parts.push(format!("bp={}", q.bo_phan));
    }
    if let Some(t) = &q.tiec {
        parts.push(format!("t={}", if t.is_empty() { "-".to_string() } else { t.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",") }));
    }
    format!("{DUONG_DAN}?{}", parts.join("&"))
}

#[component]
pub fn ChecksCcdcPage() -> impl IntoView {
    let query = use_query_map();
    let cai_dat_mo = Memo::new(move |_| query.get().get("tab").as_deref() == Some("cai-dat"));
    // Cả hai Resource tạo ở trang (cha); thẻ nào đang đóng thì không gọi máy chủ.
    let so_luong = Resource::new(
        move || (!cai_dat_mo.get()).then(|| query_tu_url(&query.get())),
        |q| async move {
            match q {
                Some(q) => ccdc_so_luong(q).await.map(Some),
                None => Ok(None),
            }
        },
    );
    let cai_dat = Resource::new(
        move || cai_dat_mo.get().then(|| query.get().get("bptc").unwrap_or_default()),
        |bp| async move {
            match bp {
                Some(bp) => ccdc_cai_dat(bp).await.map(Some),
                None => Ok(None),
            }
        },
    );
    let tai_lai = Callback::new(move |_: ()| cai_dat.refetch());
    provide_context(cai_dat::MoKhung::moi());
    let tab = move |mo: bool, chu: &'static str, href: &'static str| {
        view! {
            <a
                href=href
                class=move || {
                    if cai_dat_mo.get() == mo {
                        "flex min-h-10 items-center rounded-[10px] border border-ui-accent bg-ui-accent px-4 text-sm font-semibold text-white! no-underline"
                    } else {
                        "flex min-h-10 items-center rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-sm font-semibold text-ui-ink! no-underline hover:bg-ui-chip-soft"
                    }
                }
            >
                {chu}
            </a>
        }
    };
    // Tiêu đề trang: nằm trong khối trên cố định khi cuộn (`dau-co-dinh`), cùng dòng lọc của thẻ 1.
    let dau = move || {
        view! {
            <header class="flex flex-wrap items-center justify-between gap-2">
                <h1 class="m-0 text-[1.75rem] font-bold tracking-wide max-md:text-xl">"CHECKS-CC-DC"</h1>
                <nav class="flex gap-2" aria-label="Thẻ CHECKS-CC-DC">
                    {tab(false, "Số lượng thiết bị dùng cho tiệc", DUONG_DAN)}
                    {tab(true, "Cài đặt", "/events/checks-cc-dc?tab=cai-dat")}
                </nav>
            </header>
        }
    };
    let loi = |e: ServerFnError| view! { <p class="m-0 rounded-lg bg-ui-late-bg p-3 text-sm text-ui-late-ink">{err_text(&e)}</p> };
    view! {
        <Protected>
            <div class="ccdc flex flex-col gap-3 text-ui-ink">
                <Transition fallback=move || view! { <div class="dau-co-dinh">{dau()}</div> }>
                    {move || Suspend::new(async move {
                        if cai_dat_mo.get() {
                            let than = match cai_dat.await {
                                Ok(Some(s)) => view! { <cai_dat::TheCaiDat s tai_lai/> }.into_any(),
                                Ok(None) => ().into_any(),
                                Err(e) => loi(e).into_any(),
                            };
                            view! { <div class="dau-co-dinh">{dau()}</div>{than} }.into_any()
                        } else {
                            match so_luong.await {
                                Ok(Some(v)) => view! { <so_luong::TheSoLuong v>{dau()}</so_luong::TheSoLuong> }.into_any(),
                                Ok(None) => view! { <div class="dau-co-dinh">{dau()}</div> }.into_any(),
                                Err(e) => view! { <div class="dau-co-dinh">{dau()}</div>{loi(e)} }.into_any(),
                            }
                        }
                    })}
                </Transition>
            </div>
        </Protected>
    }
}
