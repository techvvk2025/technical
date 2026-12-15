//! Bản vẽ sơ đồ sân khấu.

use leptos::prelude::*;
use crate::event_visual::api::*;
use super::fm;
use super::kich_thuoc::{HDim, VDim};

#[component]
pub(super) fn StageDrawing(
    stage: Option<DimsDto>,
    catwalk: Option<DimsDto>,
    /// Khoảng cách từ cạnh sân khấu tới tường (chỉ khi lệch và đã đọc được từ layout).
    gap: Option<GapDto>,
    skew: Option<String>,
) -> impl IntoView {
    let (sw, sd) = stage.map(|s| (s.width, s.length)).unwrap_or((0.0, 0.0));
    let (cw, cl) = catwalk.map(|c| (c.width, c.length)).unwrap_or((0.0, 0.0));
    let wm = sw.max(cw).max(1.0);
    let hm = (sd + cl).max(1.0);
    // Khoảng ngang tính bằng mét, gốc ở mép trái vùng sân khấu/catwalk: tường nằm ngoài vùng này nên mở rộng khung.
    let gap_m = gap.as_ref().filter(|_| skew.is_some()).map(|g| (g.side == "left", g.meters));
    let (mut lo, mut hi) = (0.0_f64, wm);
    let mut wall_m = None;
    if let Some((is_left, m)) = gap_m {
        let w = if is_left { wm / 2.0 - sw / 2.0 - m } else { wm / 2.0 + sw / 2.0 + m };
        lo = lo.min(w);
        hi = hi.max(w);
        wall_m = Some(w);
    }
    let total_w = hi - lo;
    let s = (720.0 / total_w).min(400.0 / hm).clamp(6.0, 80.0);
    let (ml, mr, mt, mb) = (100.0, 100.0, 90.0, 100.0);
    let vw = total_w * s + ml + mr;
    let vh = hm * s + mt + mb;
    let cx = ml + (wm / 2.0 - lo) * s;
    let left = cx - wm * s / 2.0;
    let right = cx + wm * s / 2.0;
    let bottom = mt + hm * s;

    // Lưới 1 m (2 m nếu sân khấu rất rộng) để người xem cảm nhận tỉ lệ.
    let step = if wm > 24.0 { 2.4 } else { 1.2 };
    let mut grid: Vec<(f64, f64, f64, f64)> = Vec::new();
    let mut gx = 0.0;
    while gx <= wm + 1e-6 {
        grid.push((left + gx * s, mt, left + gx * s, bottom));
        gx += step;
    }
    let mut gy = 0.0;
    while gy <= hm + 1e-6 {
        grid.push((left, mt + gy * s, right, mt + gy * s));
        gy += step;
    }
    let grid = grid
        .into_iter()
        .map(|(x1, y1, x2, y2)| view! { <line x1=x1 y1=y1 x2=x2 y2=y2/> })
        .collect_view();

    let stage_view = stage.map(|d| {
        let (x, w, h) = (cx - d.width * s / 2.0, d.width * s, d.length * s);
        view! {
            <g>
                <rect class="st-stage" x=x y=mt width=w height=h/>
                <text class="st-name" x=cx y=mt + h / 2.0 text-anchor="middle">"SÂN KHẤU"</text>
                <text class="st-size" x=cx y=mt + h / 2.0 + 20.0 text-anchor="middle">
                    {format!("{} × {}", fm(d.width), fm(d.length))}
                </text>
                <HDim x1=x x2=x + w y=mt - 22.0 label=fm(d.width)/>
                <VDim x=left - 24.0 y1=mt y2=mt + h label=fm(d.length)/>
            </g>
        }
    });
    let catwalk_view = catwalk.map(|d| {
        let (x, w, h) = (cx - d.width * s / 2.0, d.width * s, d.length * s);
        let y0 = mt + sd * s;
        // Catwalk hẹp (thường 1,2 m) thì chữ xoay dọc để không tràn ra ngoài khối.
        let narrow = w < 150.0;
        let label = if narrow {
            view! {
                <g transform=format!("rotate(-90 {cx} {})", y0 + h / 2.0)>
                    <text class="st-name" x=cx y=y0 + h / 2.0 - 4.0 text-anchor="middle">"CATWALK"</text>
                    <text class="st-size" x=cx y=y0 + h / 2.0 + 16.0 text-anchor="middle">
                        {format!("{} × {}", fm(d.width), fm(d.length))}
                    </text>
                </g>
            }
                .into_any()
        } else {
            view! {
                <g>
                    <text class="st-name" x=cx y=y0 + h / 2.0 text-anchor="middle">"CATWALK"</text>
                    <text class="st-size" x=cx y=y0 + h / 2.0 + 20.0 text-anchor="middle">
                        {format!("{} × {}", fm(d.width), fm(d.length))}
                    </text>
                </g>
            }
                .into_any()
        };
        view! {
            <g>
                <rect class="st-catwalk" x=x y=y0 width=w height=h/>
                {label}
                <HDim x1=x x2=x + w y=bottom + 28.0 label=fm(d.width)/>
                <VDim x=right + 24.0 y1=y0 y2=y0 + h label=fm(d.length) right=true/>
            </g>
        }
    });

    // Tường và khoảng cách từ cạnh sân khấu tới tường (vẽ đúng tỉ lệ, số đọc từ layout).
    let wall_view = wall_m.zip(gap_m).map(|(w, (is_left, m))| {
        let wx = ml + (w - lo) * s;
        let edge = if is_left { cx - sw * s / 2.0 } else { cx + sw * s / 2.0 };
        let (x1, x2) = if is_left { (wx, edge) } else { (edge, wx) };
        let y = mt + sd * s / 2.0;
        let name = if is_left { "TƯỜNG TRÁI" } else { "TƯỜNG PHẢI" };
        view! {
            <g class="wall">
                <line class="wall-line" x1=wx y1=mt - 10.0 x2=wx y2=bottom + 10.0/>
                <text class="wall-name" x=wx y=bottom + 28.0 text-anchor=if is_left { "start" } else { "end" }>{name}</text>
                <g class="gapdim">
                    <line x1=x1 y1=y x2=x2 y2=y/>
                    <line x1=x1 y1=y - 8.0 x2=x1 y2=y + 8.0/>
                    <line x1=x2 y1=y - 8.0 x2=x2 y2=y + 8.0/>
                    <text x=(x1 + x2) / 2.0 y=y - 12.0 text-anchor="middle">{fm(m)}</text>
                    <text class="sub" x=(x1 + x2) / 2.0 y=y + 22.0 text-anchor="middle">"cạnh sân khấu → tường (đọc từ layout)"</text>
                </g>
            </g>
        }
    });

    view! {
        <svg
            class="stage-svg"
            viewBox=format!("0 0 {vw} {vh}")
            role="img"
            aria-label="Sơ đồ sân khấu và catwalk nhìn từ trên xuống"
        >
            <g class="grid">{grid}</g>
            {stage_view} {catwalk_view} {wall_view}
            <text class="aud" x=cx y=vh - 18.0 text-anchor="middle">
                "▼  KHÁN GIẢ / SẢNH TIỆC  ▼"
            </text>
        </svg>
    }
}
