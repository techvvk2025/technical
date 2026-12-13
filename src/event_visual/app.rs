use crate::components::app_header::AppHeader;
use crate::event_visual::api::*;
use crate::event_visual::stage_text::stage_caption;
use leptos::prelude::*;
use leptos_router::components::{Redirect, A};
use leptos_router::hooks::{use_params_map, use_query_map};

pub(super) fn err_text(e: &ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(m) => m.clone(),
        other => other.to_string(),
    }
}

#[component]
fn NotFound() -> impl IntoView {
    view! {
        <div class="center-wrap">
            <div class="panel">
                <h1 class="glitch" data-text="404">"404"</h1>
                <p>"Tín hiệu bị mất. Trang này không tồn tại."</p>
                <A href="/events">"« Về lịch tiệc"</A>
            </div>
        </div>
    }
}

/// Trang chỉ cho người đã đăng nhập (và tùy chọn: chỉ admin).
#[component]
pub(super) fn Protected(#[prop(optional)] admin: bool, children: ChildrenFn) -> impl IntoView {
    let user = Resource::new(|| (), |_| current_user());
    // Sau `await` trong Suspend, ngữ cảnh Leptos (pool DB...) không còn; phải vào lại đúng Owner
    // trước khi dựng view con, nếu không các Resource bên trong sẽ không truy cập được ngữ cảnh.
    let owner = Owner::current().expect("Protected phải nằm trong một Owner");
    view! {
        <Suspense fallback=|| view! { <p class="loading">"ĐANG KẾT NỐI…"</p> }>
            {move || {
                let children = children.clone();
                let owner = owner.clone();
                Suspend::new(async move {
                    match user.await {
                        Ok(Some(u)) if admin && !u.is_admin => {
                            owner
                                .with(|| {
                                    view! {
                                        <div class="flex min-h-screen flex-col">
                                            <AppHeader/>
                                            <div class="event-visual">
                                                <div class="page">
                                                    <p class="error">"Bạn không có quyền truy cập trang này."</p>
                                                </div>
                                            </div>
                                        </div>
                                    }
                                        .into_any()
                                })
                        }
                        Ok(Some(u)) => {
                            owner
                                .with(|| {
                                    // Các trang con đọc quyền admin qua use_context::<UserInfo>().
                                    provide_context(u.clone());
                                    view! {
                                        <div class="flex min-h-screen flex-col">
                                            <AppHeader/>
                                            <div class="event-visual">
                                                <div class="page">{children()}</div>
                                            </div>
                                        </div>
                                    }
                                        .into_any()
                                })
                        }
                        Ok(None) => view! { <Redirect path="/login"/> }.into_any(),
                        Err(e) => {
                            view! { <p class="error">{err_text(&e)}</p> }.into_any()
                        }
                    }
                })
            }}
        </Suspense>
    }
}

// ---------------------------------------------------------------- Đăng nhập

// ---------------------------------------------------------------- Dùng chung

fn slot_label(slot: i32) -> &'static str {
    if slot <= 11 { "SÁNG" } else { "CHIỀU" }
}

// ---------------------------------------------------------------- Chi tiết tiệc

#[component]
pub fn EventPage() -> impl IntoView {
    let params = use_params_map();
    let ev = Resource::new(
        move || params.read().get("id").and_then(|s| s.parse::<i64>().ok()),
        |id| async move {
            match id {
                Some(id) => get_event(id).await,
                None => Err(ServerFnError::new("Mã tiệc không hợp lệ.")),
            }
        },
    );
    view! {
        <Protected>
            <Suspense fallback=|| view! { <p class="loading">"ĐANG TẢI…"</p> }>
                {move || Suspend::new(async move {
                    match ev.await {
                        Ok(e) => view! { <EventView e/> }.into_any(),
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
fn Field(
    label: &'static str,
    value: String,
    #[prop(optional)] block: bool,
    /// Nút ở góc phải tiêu đề: (đường dẫn, chữ trên nút).
    #[prop(optional)]
    action: Option<(String, String)>,
) -> impl IntoView {
    let empty = value.trim().is_empty();
    view! {
        <section class=if block { "field block" } else { "field" }>
            <div class="field-head">
                <h3>{label}</h3>
                {action
                    .map(|(href, text)| {
                        view! {
                            <A href=href attr:class="btn sim">
                                {text}
                            </A>
                        }
                    })}
            </div>
            <div class="val">
                {if empty { "—".to_string() } else { value }}
            </div>
        </section>
    }
}

#[component]
fn EventView(e: EventDetail) -> impl IntoView {
    // Quay lại đúng thẻ đã bấm vào: từ Lịch Tháng về Lịch Tháng (đúng tháng, ngày), từ Lịch Tuần về Lịch Tuần (đúng tuần).
    // Không có thông tin nơi đi (mở thẳng đường dẫn) thì về Lịch Tuần của tuần chứa tiệc.
    let query = use_query_map();
    let (ey, ew) = e.week;
    let back = move || {
        let q = query.get();
        let num = |k: &str| q.get(k).and_then(|v| v.parse::<u32>().ok());
        match (q.get("from").as_deref(), num("y"), num("m"), num("d"), num("w")) {
            (Some("month"), Some(y), Some(m), d, _) => {
                let d = d.map(|d| format!("&d={d}")).unwrap_or_default();
                (format!("/events?y={y}&m={m}{d}"), "« QUAY LẠI LỊCH THÁNG")
            }
            (Some("week"), Some(y), _, _, Some(w)) => (format!("/events/week?y={y}&w={w}"), "« QUAY LẠI LỊCH TUẦN"),
            _ => (format!("/events/week?y={ey}&w={ew}"), "« QUAY LẠI LỊCH TUẦN"),
        }
    };
    // Trang xem BEO/layout nhớ nơi người dùng đi từ đâu, để nút quay lại cuối cùng vẫn về đúng lịch.
    let carry = carry_query(&query.get_untracked());
    let title = if e.event_name.is_empty() {
        e.event_type.clone()
    } else {
        format!("{} · {}", e.event_type, e.event_name)
    };
    view! {
        <A href=move || back().0 attr:class="back">{move || back().1}</A>
        <div class="detail-head">
            <p class="eyebrow">{format!("{} · {} · {}", e.weekday, e.date, slot_label(e.slot))}</p>
            <h1 class="glitch" data-text=title.clone()>{title.clone()}</h1>
            <div class="head-actions">
                {if e.has_pdf {
                    view! {
                        <A href=format!("/events/{}/xem-beo{}", e.id, carry) attr:class="btn sim">
                            "CHI TIẾT BEO ▸"
                        </A>
                    }
                        .into_any()
                } else {
                    view! {
                        <p class="meta">
                            "Chưa có PDF cho tiệc này. Admin quét lại từ ngày cần xem (trang Quản trị) để lưu PDF."
                        </p>
                    }
                        .into_any()
                }}
                {e.has_layout
                    .then(|| {
                        view! {
                            <A href=format!("/events/{}/xem-layout{}", e.id, carry) attr:class="btn sim">
                                "XEM LAYOUT ▸"
                            </A>
                        }
                    })}
            </div>
        </div>
        <div class="grid">
            <Field label="NGÀY" value=format!("{}, {}", e.weekday, e.date)/>
            <Field label="LOẠI HÌNH SỰ KIỆN" value=e.event_type.clone()/>
            <Field label="TÊN" value=e.event_name.clone()/>
            <Field label="VỊ TRÍ" value=e.location.clone()/>
            <Field label="GIỜ SET UP" value=e.setup_time.clone()/>
            <Field label="GIỜ SỰ KIỆN" value=e.event_time.clone()/>
            <Field label="THÔNG TIN HƯỚNG DẪN" value=e.guide_info.clone() block=true/>
            <TechnicalField e=e.clone()/>
        </div>
        <p class="meta">
            {format!(
                "Hợp đồng {} · Phiếu đặt tiệc lần {} · Cập nhật {}",
                if e.contract_no.is_empty() { "—" } else { &e.contract_no },
                e.revision,
                e.updated_at,
            )}
        </p>
    }
}


/// Giữ lại các tham số nơi đi (`from`, `y`, `m`, `d`, `w`) khi sang trang xem BEO/layout: "?from=week&y=2026&w=50".
fn carry_query(q: &leptos_router::params::ParamsMap) -> String {
    let mut parts = Vec::new();
    for k in ["from", "y", "m", "d", "w"] {
        if let Some(v) = q.get(k) {
            if v.chars().all(|c| c.is_ascii_alphanumeric()) && !v.is_empty() {
                parts.push(format!("{k}={v}"));
            }
        }
    }
    if parts.is_empty() { String::new() } else { format!("?{}", parts.join("&")) }
}

/// Mục KỸ THUẬT: nguyên văn từ phiếu, kèm dòng số tấm xanh dưới dòng sân khấu và catwalk, các ghi chú đỏ về sân khấu lệch
/// và (dưới cùng) mục BIỂU NGỮ & PHÔNG MÀN nếu phiếu có.
#[component]
fn TechnicalField(e: EventDetail) -> impl IntoView {
    let lines: Vec<&str> = e.technical.lines().collect();
    let mut chunks: Vec<AnyView> = Vec::new();
    let mut buf: Vec<&str> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        buf.push(line);
        for n in e.tech_notes.iter().filter(|n| n.line == i) {
            let text = buf.join("\n");
            chunks.push(view! { <span>{text}</span> }.into_any());
            buf.clear();
            let note = n.text.clone();
            chunks.push(view! { <div class="lt-tnote">{note}</div> }.into_any());
        }
    }
    if !buf.is_empty() {
        let text = buf.join("\n");
        chunks.push(view! { <span>{text}</span> }.into_any());
    }
    let empty = e.technical.trim().is_empty();
    let skewed = e.skew.is_some();
    let diffs = e.layout_diffs.clone();
    let banner = e.banner.clone();
    view! {
        <section class="field block">
            <div class="field-head">
                <h3>"KỸ THUẬT"</h3>
                <A href=format!("/events/{}/stage", e.id) attr:class="btn sim">
                    "MÔ PHỎNG SÂN KHẤU ▸"
                </A>
            </div>
            <div class="val">{if empty { view! { <span>"—"</span> }.into_any() } else { chunks.into_any() }}</div>
            {skewed.then(|| view! { <p class="lt-redbox">"Sân khấu lệch, xem kỹ layout sân khấu."</p> })}
            {(!diffs.is_empty())
                .then(|| {
                    view! {
                        <div class="lt-redbox">
                            <div>"Kích thước trong BEO khác layout:"</div>
                            {diffs.into_iter().map(|d| view! { <div>{d}</div> }).collect_view()}
                        </div>
                    }
                })}
            {(!banner.trim().is_empty())
                .then(|| {
                    view! {
                        <div class="lt-banner">
                            <h4>"BIỂU NGỮ & PHÔNG MÀN"</h4>
                            <div class="val">{banner}</div>
                        </div>
                    }
                })}
        </section>
    }
}

// ---------------------------------------------------------------- Xem file BEO / layout trong app

#[derive(Clone, Copy, PartialEq)]
enum PdfKindView {
    Beo,
    Layout,
}

#[component]
pub fn BeoViewerPage() -> impl IntoView {
    view! { <PdfViewer kind=PdfKindView::Beo/> }
}

#[component]
pub fn LayoutViewerPage() -> impl IntoView {
    view! { <PdfViewer kind=PdfKindView::Layout/> }
}

/// Trang xem PDF NGAY TRONG app (có menu và thanh quay lại luôn hiện), thay cho việc mở PDF trần không có nút thoát.
/// Đường dẫn PDF cũ `/events/{id}/pdf` vẫn dùng được (nút MỞ TOÀN MÀN HÌNH).
#[component]
fn PdfViewer(kind: PdfKindView) -> impl IntoView {
    let params = use_params_map();
    let query = use_query_map();
    let ev = Resource::new(
        move || params.read().get("id").and_then(|s| s.parse::<i64>().ok()),
        |id| async move {
            match id {
                Some(id) => get_event(id).await,
                None => Err(ServerFnError::new("Mã tiệc không hợp lệ.")),
            }
        },
    );
    view! {
        <Protected>
            <Suspense fallback=|| view! { <p class="loading">"ĐANG TẢI…"</p> }>
                {move || Suspend::new(async move {
                    match ev.await {
                        Ok(e) => {
                            let carry = carry_query(&query.get_untracked());
                            let (src, label, available) = match kind {
                                PdfKindView::Beo => (format!("/events/{}/pdf", e.id), "PHIẾU BEO", e.has_pdf),
                                PdfKindView::Layout => (format!("/events/{}/layout-pdf", e.id), "LAYOUT SÂN KHẤU", e.has_layout),
                            };
                            let title = if e.event_name.is_empty() {
                                e.event_type.clone()
                            } else {
                                format!("{} · {}", e.event_type, e.event_name)
                            };
                            let back = format!("/events/{}{}", e.id, carry);
                            view! {
                                <div class="pdf-bar">
                                    <A href=back.clone() attr:class="btn sim">"« QUAY LẠI CHI TIẾT TIỆC"</A>
                                    {available
                                        .then(|| {
                                            view! {
                                                <a class="btn" href=src.clone() target="_blank" rel="noopener">
                                                    "MỞ TOÀN MÀN HÌNH ↗"
                                                </a>
                                                <a class="btn" href=src.clone() download="">
                                                    "TẢI PDF ⬇"
                                                </a>
                                            }
                                        })}
                                    <span class="pdf-title">{format!("{label} · {title} · {}", e.date)}</span>
                                </div>
                                {if available {
                                    view! {
                                        <iframe class="pdf-frame" src=src title=label></iframe>
                                        <p class="meta">
                                            "Nếu khung trên trống (một số điện thoại không hiện PDF trong trang), bấm MỞ TOÀN MÀN HÌNH hoặc TẢI PDF. "
                                            "Thanh phía trên luôn có nút quay lại."
                                        </p>
                                    }
                                        .into_any()
                                } else {
                                    view! { <p class="error">"Chưa có file này cho tiệc này."</p> }.into_any()
                                }}
                            }
                                .into_any()
                        }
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

#[component]
fn HDim(x1: f64, x2: f64, y: f64, label: String) -> impl IntoView {
    let mid = (x1 + x2) / 2.0;
    view! {
        <g class="dim">
            <line x1=x1 y1=y x2=x2 y2=y/>
            <line x1=x1 y1=y - 6.0 x2=x1 y2=y + 6.0/>
            <line x1=x2 y1=y - 6.0 x2=x2 y2=y + 6.0/>
            <text x=mid y=y - 9.0 text-anchor="middle">{label}</text>
        </g>
    }
}

#[component]
fn VDim(x: f64, y1: f64, y2: f64, label: String, #[prop(optional)] right: bool) -> impl IntoView {
    let mid = (y1 + y2) / 2.0;
    let (tx, anchor) = if right { (x + 10.0, "start") } else { (x - 10.0, "end") };
    view! {
        <g class="dim">
            <line x1=x y1=y1 x2=x y2=y2/>
            <line x1=x - 6.0 y1=y1 x2=x + 6.0 y2=y1/>
            <line x1=x - 6.0 y1=y2 x2=x + 6.0 y2=y2/>
            <text x=tx y=mid + 4.0 text-anchor=anchor>{label}</text>
        </g>
    }
}

#[component]
fn StageDrawing(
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
