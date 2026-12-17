//! Section E "Cài đặt server" of the Cài đặt tab: the servers the app sends to / receives from. Today only Mail
//! (the POP3 mailbox read by "Quét mail phiếu BEO"); other server kinds are added here later.

mod khoi_mail;
mod sua_cau_hinh_mail;

use leptos::prelude::*;

use self::khoi_mail::KhoiMail;
use self::sua_cau_hinh_mail::SuaCauHinhMail;
use crate::event_visual::api::{mail_settings_get, MailSettingsView};

#[component]
pub(super) fn MayChu() -> impl IntoView {
    // Built together with the section body (synchronously, when E opens), never after an `.await`.
    let rev = RwSignal::new(0u32);
    let mail = Resource::new(move || rev.get(), |_| mail_settings_get());
    let dialog = RwSignal::new(None::<MailSettingsView>);
    view! {
        <p class="m-0 mb-1 text-xs text-ui-muted" data-testid="may-chu-gt">
            "Các máy chủ app dùng để gửi, nhận. Hiện có Mail; sau này thêm loại server khác vào mục này."
        </p>
        <KhoiMail mail=mail rev=rev on_edit=Callback::new(move |v: MailSettingsView| dialog.set(Some(v))) />
        {move || {
            dialog.get().map(|v| view! {
                <SuaCauHinhMail
                    current=v
                    rev=rev
                    on_close=Callback::new(move |_| {
                        dialog.try_set(None);
                    })
                />
            })
        }}
    }
}
