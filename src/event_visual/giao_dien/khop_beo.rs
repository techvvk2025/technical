//! Cửa sổ Khớp BEO (điểm khớp, xác nhận, đổi phiếu) — chỉ Admin.

use leptos::prelude::*;
use crate::event_visual::api::*;
use super::khung::err_text;
use super::chung::hall_class;

// ---------------------------------------------------------------- Admin: điểm khớp, xác nhận, đổi phiếu

#[derive(Clone, Copy)]
enum Op {
    Confirm,
    Clear,
    Set(i64),
}

#[component]
pub(super) fn MatchSheet(key: String, sheet: RwSignal<Option<String>>, refetch: Callback<()>) -> impl IntoView {
    let choose = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let detail = {
        let key = key.clone();
        Resource::new(|| (), move |_| match_detail(key.clone()))
    };
    let run = Callback::new(move |op: Op| {
        busy.set(true);
        error.set(None);
        let key = key.clone();
        leptos::task::spawn_local(async move {
            let r = match op {
                Op::Confirm => confirm_party_match(key).await,
                Op::Clear => clear_party_match(key).await,
                Op::Set(id) => set_party_match(key, id).await,
            };
            match r {
                Ok(()) => {
                    sheet.set(None);
                    refetch.run(());
                }
                Err(e) => {
                    error.set(Some(err_text(&e)));
                    busy.set(false);
                }
            }
        });
    });
    view! {
        <div class="lt-ov" on:click=move |_| sheet.set(None)></div>
        <div class="lt-sh">
            <Suspense fallback=|| view! { <p class="loading">"ĐANG TẢI…"</p> }>
                {move || Suspend::new(async move {
                    match detail.await {
                        Ok(d) => view! { <MatchBody d choose busy run sheet/> }.into_any(),
                        Err(e) => view! { <p class="lt-err">{err_text(&e)}</p> }.into_any(),
                    }
                })}
            </Suspense>
            {move || error.get().map(|e| view! { <p class="lt-err">{e}</p> })}
        </div>
    }
}

#[component]
fn MatchBody(
    d: PartyMatchInfo,
    choose: RwSignal<bool>,
    busy: RwSignal<bool>,
    run: Callback<Op>,
    sheet: RwSignal<Option<String>>,
) -> impl IntoView {
    let picked = RwSignal::new(d.current.as_ref().map(|c| c.id));
    let current = d.current.clone();
    let planned = d.planned_name.clone();
    let candidates = d.candidates.clone();

    let summary = move || {
        let Some(c) = current.clone() else {
            return view! { <p class="lt-empty">"Tiệc này chưa ghép được phiếu BEO."</p> }.into_any();
        };
        let ok = c.total > 80;
        let rows = c
            .rows
            .iter()
            .map(|r| {
                let cls = if r.full { "p g" } else { "p" };
                view! {
                    <tr>
                        <td>{r.label.clone()}</td>
                        <td>{r.banquet.clone()}</td>
                        <td>{r.beo.clone()}</td>
                        <td class=cls>{r.points.clone()}</td>
                    </tr>
                }
            })
            .collect_view();
        let manual = c.manual;
        view! {
            <h4>{format!("KHỚP {}%", c.total)}<span class="lt-ad">"ADMIN"</span></h4>
            <div class="lt-sub">{format!("Tiệc Banquet ↔ phiếu BEO: {}", c.title)}</div>
            <table>
                <tr><th>"TIÊU CHÍ"</th><th>"BANQUET"</th><th>"PHIẾU BEO"</th><th></th></tr>
                {rows}
            </table>
            <div class="lt-tot">
                <span>"TỔNG"</span>
                <span>{format!("{} / 100 · {}", c.total, if ok { "trên 80%" } else { "chưa đạt 80%" })}</span>
            </div>
            <div class="lt-md">
                <button
                    type="button"
                    class=if manual { "" } else { "on" }
                    disabled=move || busy.get()
                    on:click=move |_| if manual { run.run(Op::Clear) }
                >
                    {if manual { "○ TỰ ĐỘNG" } else { "● TỰ ĐỘNG (mặc định)" }}
                </button>
                <button
                    type="button"
                    class=if manual { "on" } else { "" }
                    disabled=move || busy.get()
                    on:click=move |_| if !manual { run.run(Op::Confirm) }
                >
                    {if manual { "● THỦ CÔNG" } else { "○ THỦ CÔNG" }}
                </button>
            </div>
            {(!manual)
                .then(|| {
                    view! {
                        <button type="button" class="lt-b1" disabled=move || busy.get() on:click=move |_| run.run(Op::Confirm)>
                            "XÁC NHẬN PHIẾU NÀY"
                        </button>
                    }
                })}
            <button type="button" class="lt-b2" on:click=move |_| choose.set(true)>"ĐỔI PHIẾU KHÁC ›"</button>
        }
        .into_any()
    };

    let list = move || {
        let items = candidates
            .iter()
            .cloned()
            .map(|c| {
                let id = c.id;
                let note = if c.current {
                    " · đang chọn".to_string()
                } else if let Some(t) = &c.taken_by {
                    format!(" · đã ghép với tiệc khác ({t})")
                } else {
                    String::new()
                };
                view! {
                    <button
                        type="button"
                        class=move || if picked.get() == Some(id) { "lt-cd cur" } else { "lt-cd" }
                        on:click=move |_| picked.set(Some(id))
                    >
                        <input type="radio" name="lt-pick" prop:checked=move || picked.get() == Some(id)/>
                        <span class="body">
                            <span class="pc">{format!("{}%  ", c.score)}</span>
                            <b>{c.title.clone()}</b>
                            <br/>
                            <span class=hall_class(&c.hall_label)>{c.hall_label.clone()}</span>
                            {format!("{}{note}", c.time)}
                        </span>
                    </button>
                }
            })
            .collect_view();
        view! {
            <h4>"CHỌN PHIẾU CHO TIỆC NÀY"<span class="lt-ad">"ADMIN"</span></h4>
            <div class="lt-sub">{format!("{planned} · các phiếu BEO cùng ngày, xếp theo điểm khớp")}</div>
            {items}
            <button
                type="button"
                class="lt-b1"
                disabled=move || busy.get() || picked.get().is_none()
                on:click=move |_| {
                    if let Some(id) = picked.get_untracked() {
                        run.run(Op::Set(id));
                    }
                }
            >
                "CHỌN PHIẾU ĐÃ TÍCH · ĐẶT THỦ CÔNG"
            </button>
            <button type="button" class="lt-b2" disabled=move || busy.get() on:click=move |_| run.run(Op::Clear)>
                "BỎ GHÉP · VỀ TỰ ĐỘNG"
            </button>
            <button type="button" class="lt-b2" on:click=move |_| choose.set(false)>"« QUAY LẠI"</button>
        }
    };

    view! {
        {move || if choose.get() { list().into_any() } else { summary() }}
        <button type="button" class="lt-b2" on:click=move |_| sheet.set(None)>"ĐÓNG"</button>
    }
}
