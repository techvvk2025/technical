//! Màn mô phỏng sân khấu (`/events/:id/stage`): trang, phần thân; bản vẽ và kích thước ở file con.

mod kich_thuoc;
mod so_do;

use leptos::prelude::*;
use crate::event_visual::api::*;
use crate::event_visual::stage_text::stage_caption;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use super::khung::{Protected, err_text};
use self::so_do::StageDrawing;

// ---------------------------------------------------------------- Mô phỏng sân khấu

/// 7.2 -> "7,2 m"; 6.0 -> "6 m"; 0.15 -> "0,15 m"
fn fm(v: f64) -> String {
    let s = format!("{v:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    format!("{} m", s.replace('.', ","))
}

#[component]
pub fn StageScreen() -> impl IntoView {
    let params = use_params_map();
    let data = Resource::new(
        move || params.read().get("id").and_then(|s| s.parse::<i64>().ok()),
        |id| async move {
            match id {
                Some(id) => get_stage(id).await,
                None => Err(ServerFnError::new("Mã tiệc không hợp lệ.")),
            }
        },
    );
    view! {
        <Protected>
            <Suspense fallback=|| view! { <p class="loading">"ĐANG DỰNG MÔ HÌNH…"</p> }>
                {move || Suspend::new(async move {
                    match data.await {
                        Ok(v) => view! { <StageBody v/> }.into_any(),
                        Err(e) => {
                            view! {
                                <p class="error">{err_text(&e)}</p>
                                <A href="/events">"« Về lịch tiệc"</A>
                            }
                                .into_any()
                        }
                    }
                })}
            </Suspense>
        </Protected>
    }
}

#[component]
fn StageBody(v: StageView) -> impl IntoView {
    let back = format!("/events/{}", v.id);
    let found = v.stage.is_some() || v.catwalk.is_some();
    let tiles = v.tiles.clone();
    let chip = |name: &'static str, d: Option<DimsDto>, t: Option<PartTiles>| {
        d.map(|d| {
            let h = d.height.map(|h| format!(" · cao {}", fm(h))).unwrap_or_default();
            let cap = t.map(|t| stage_caption(&t));
            view! {
                <li>
                    <b>{name}</b>
                    {format!(": {} × {}{}", fm(d.width), fm(d.length), h)}
                    {cap
                        .map(|(a, b)| {
                            view! {
                                <span class="lt-tilecap">
                                    {format!(" → {a}")} <i>{if b.is_empty() { String::new() } else { format!(" {b}") }}</i>
                                </span>
                            }
                        })}
                </li>
            }
        })
    };
    // Banner đỏ: "SÂN KHẤU LỆCH PHẢI · Layout 4766_667 (trái 4 dãy · phải 3 dãy)".
    let skew_banner = v.skew.as_deref().map(|side| {
        let word = if side == "left" { "TRÁI" } else { "PHẢI" };
        let code = v.layout_code.clone().map(|c| format!(" · Layout {c}")).unwrap_or_default();
        let rows = v.layout_rows.map(|(l, r)| format!(" (trái {l} dãy · phải {r} dãy)")).unwrap_or_default();
        format!("SÂN KHẤU LỆCH {word}{code}{rows}")
    });
    let skewed = v.skew.is_some();
    let no_layout = skewed && !v.has_layout;
    let gap = if skewed { v.gap.clone() } else { None };
    let from_layout = v.from_layout;
    let layout_btn = v.has_layout.then(|| {
        view! {
            <A href=format!("/events/{}/xem-layout", v.id) attr:class="btn sim">
                "XEM FILE LAYOUT ▸"
            </A>
        }
    });
    view! {
        <A href=back attr:class="back">"« QUAY LẠI CHI TIẾT TIỆC"</A>
        <div class="detail-head">
            <p class="eyebrow">
                {format!("MÔ PHỎNG SÂN KHẤU · {} · {}", v.date, v.location)}
            </p>
            <h1 class="glitch" data-text=v.title.clone()>{v.title.clone()}</h1>
        </div>
        {skew_banner.map(|t| view! { <div class="lt-banner-red">{t}</div> })}
        {if found {
            view! {
                <div class="stage-wrap">
                    <StageDrawing stage=v.stage catwalk=v.catwalk gap=gap skew=v.skew.clone()/>
                </div>
                <p class="meta lt-swipe">"Điện thoại: vuốt ngang khung hình để xem đủ."</p>
                <ul class="spec">
                    {chip("Sân khấu", v.stage, tiles.stage.clone())}
                    {chip("Catwalk / lối đi", v.catwalk, tiles.catwalk.clone())}
                </ul>
                {from_layout
                    .then(|| view! { <p class="meta">"Số đo sân khấu và catwalk lấy từ file layout (chiều cao lấy từ phiếu BEO)."</p> })}
                {no_layout
                    .then(|| {
                        view! {
                            <p class="meta">
                                "Phiếu ghi sân khấu lệch nhưng chưa có file layout nên chưa biết khoảng cách tới tường; hình vẽ theo số đo trong BEO."
                            </p>
                        }
                    })}
                <div class="head-actions">{layout_btn}</div>
            }
                .into_any()
        } else {
            view! {
                <p class="error">
                    "Không tìm thấy kích thước sân khấu / catwalk trong mục Kỹ thuật của phiếu này."
                </p>
                <div class="head-actions">{layout_btn}</div>
            }
                .into_any()
        }}
        {(!v.sources.is_empty())
            .then(|| {
                view! {
                    <section class="field block">
                        <div class="field-head">
                            <h3>"DÒNG TRONG PHIẾU DÙNG ĐỂ VẼ"</h3>
                        </div>
                        <div class="val">{v.sources.join("\n")}</div>
                    </section>
                }
            })}
        <p class="meta">
            "Sơ đồ nhìn từ trên xuống, vẽ theo tỉ lệ từ số liệu đọc tự động trong phiếu; "
            "sân khấu rộng = cạnh dài, catwalk đặt giữa trục sân khấu. Không phải bản vẽ thi công."
        </p>
    }
}
