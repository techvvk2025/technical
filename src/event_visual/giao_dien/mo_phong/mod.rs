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
use crate::components::ui::TheoQuyen;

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
            <Suspense fallback=|| view! { <p class="loading">"Đang dựng mô hình…"</p> }>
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
    // Banner đỏ: "Sân khấu lệch phải · Layout 4766_667 (trái 4 dãy · phải 3 dãy)".
    let skew_banner = v.skew.as_deref().map(|side| {
        let word = if side == "left" { "trái" } else { "phải" };
        let code = v.layout_code.clone().map(|c| format!(" · Layout {c}")).unwrap_or_default();
        let rows = v.layout_rows.map(|(l, r)| format!(" (trái {l} dãy · phải {r} dãy)")).unwrap_or_default();
        format!("Sân khấu lệch {word}{code}{rows}")
    });
    let gap = v.skew.as_ref().and(v.gap.clone());
    let layout_btn = v.has_layout.then(|| {
        view! {
            <TheoQuyen feature="events.beo">
                <A href=format!("/events/{}/xem-layout", v.id) attr:class="btn sim">
                    "Xem file layout ▸"
                </A>
            </TheoQuyen>
        }
    });
    view! {
        <A href=back attr:class="back">"‹ Chi tiết tiệc"</A>
        <div class="mp-dau">
            <h1>{format!("Mô phỏng sân khấu · {}", v.title)}</h1>
            {layout_btn}
        </div>
        {skew_banner.map(|t| view! { <div class="lt-banner-red">{t}</div> })}
        <div class="mp-hai">
            {if found {
                view! {
                    <div class="stage-wrap">
                        <StageDrawing stage=v.stage catwalk=v.catwalk gap=gap skew=v.skew.clone()/>
                    </div>
                }
                    .into_any()
            } else {
                view! {
                    <p class="error">
                        "Không tìm thấy kích thước sân khấu / catwalk trong mục Kỹ thuật của phiếu này."
                    </p>
                }
                    .into_any()
            }}
            <div class="mp-phai">
                {found
                    .then(|| {
                        view! {
                            <ul class="spec">
                                {chip("Sân khấu", v.stage, tiles.stage.clone())}
                                {chip("Catwalk / lối đi", v.catwalk, tiles.catwalk.clone())}
                            </ul>
                        }
                    })}
                {(!v.sources.is_empty())
                    .then(|| {
                        view! {
                            <section class="field">
                                <div class="field-head">
                                    <h3>"Dòng trong phiếu dùng để vẽ"</h3>
                                </div>
                                <div class="val">{v.sources.join("\n")}</div>
                            </section>
                        }
                    })}
            </div>
        </div>
    }
}
