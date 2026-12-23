//! Ô Lịch tiệc: nguồn Google Sheet loại banquet (`OLichTiec`) + quét mail + ghép BEO (`KhungMail`) (bố cục chi tiết: TASK-146/147).

use leptos::prelude::*;
use crate::api::sheet_sources::SheetSourceItem;
use crate::event_visual::ui::{MailScanPanel, MatchPanel};
use super::admin_goc::LinkCaiDat;
use super::chung::{ShareInfo, ROW_GRID};
use super::form_nguon::FormTarget;
use super::nhom_nguon::NhomNguon;

#[component]
pub(super) fn OLichTiec(
    items: Vec<SheetSourceItem>,
    share: Option<ShareInfo>,
    keys_failed: bool,
    form_open: RwSignal<Option<FormTarget>>,
    delete_target: RwSignal<Option<SheetSourceItem>>,
    sync_target: RwSignal<Option<SheetSourceItem>>,
    on_changed: Callback<()>,
) -> impl IntoView {
    view! {
        <div class="overflow-x-auto" data-testid="o-lich-tiec">
            <div class="min-w-[61.25rem]">
                <div class=format!("{ROW_GRID} mb-3 border-b border-white/10 pb-2 text-xs font-semibold uppercase tracking-wide text-slate-400")>
                    <span>"Nguồn"</span>
                    <span>"Trạng thái"</span>
                    <span>"Tự đồng bộ"</span>
                    <span>"Lần gần nhất"</span>
                    <span></span>
                </div>
                <NhomNguon
                    kind="banquet"
                    title="Lịch tiệc (Google Sheet)"
                    items=items
                    share=share
                    keys_failed=keys_failed
                    form_open=form_open
                    delete_target=delete_target
                    sync_target=sync_target
                    on_changed=on_changed
                />
            </div>
        </div>
    }
}

/// Phần Mail của ô Lịch tiệc. Hai panel có Resource riêng nên trang đặt component này thẳng trong closure
/// (không sau `.await`), tách khỏi `OLichTiec`.
#[component]
pub(super) fn KhungMail() -> impl IntoView {
    view! {
        <section class="mt-2">
            <h3 class="mb-1 text-sm font-semibold text-white">"Mail"</h3>
            // Mail settings live in the Cài đặt tab, section E (TASK-218)
            <p class="mb-2 mt-0">
                <span class="text-xs text-slate-300">
                    <LinkCaiDat
                        href="/settings?tab=sources&o=cai-dat&muc=e"
                        label="Cấu hình mail ở tab Cài đặt → E. Cài đặt server ↗"
                        other="Cấu hình mail: báo admin gốc sửa ở tab Cài đặt → E. Cài đặt server"
                        class="text-xs text-cyan-300 underline transition hover:text-cyan-200"
                        testid="link-cau-hinh-mail"
                    />
                </span>
            </p>
            <MailScanPanel />
            <MatchPanel />
        </section>
    }
}
