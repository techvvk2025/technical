//! Ô "Mã QR" của thiết bị: ảnh mã, tải ảnh, mở mẫu để in tem. Nút hiện theo quyền Tool hỗ trợ.

use leptos::prelude::*;

use crate::api::export::build;
use crate::components::ui::TheoQuyen;
use crate::tool::kieu_qr::QrThietBi;

const NUT: &str = "inline-flex h-8 items-center justify-center whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink no-underline hover:bg-ui-chip-soft";

fn noi_dung(q: QrThietBi) -> impl IntoView {
    let anh = format!("/tool/ma-qr/anh?{}", build(&[("mau", q.mau_id.clone()), ("ma", q.ma), ("loai", "png".into())]));
    let mau = format!("/tool/ma-qr?{}", build(&[("mau", q.mau_id)]));
    view! {
        <div class="mx-auto size-36 [&>svg]:block [&>svg]:size-full" role="img" aria-label="Mã QR" data-testid="anh-ma-qr" inner_html=q.svg></div>
        <p class="m-0 text-center text-xs text-ui-muted">{q.mau}</p>
        <TheoQuyen feature="tool.qr">
            <div class="flex justify-center gap-1.5">
                <a href=anh.clone() download="" rel="external" class=NUT>"Tải ảnh"</a>
                <a href=mau.clone() class=format!("{NUT} max-md:hidden")>"In tem"</a>
            </div>
        </TheoQuyen>
    }
}

#[component]
pub fn MaQr(qr: Result<Option<QrThietBi>, ServerFnError>) -> impl IntoView {
    view! {
        <section class="flex min-w-0 flex-col gap-2 rounded-xl border border-ui-line bg-ui-surface px-3 pb-3 pt-2.5 md:px-[1.125rem] md:pb-4 md:pt-3.5" data-testid="o-ma-qr">
            <h2 class="m-0 text-base font-bold">"Mã QR"</h2>
            {match qr {
                Ok(Some(q)) => noi_dung(q).into_any(),
                Ok(None) => view! {
                    <p class="m-0 text-sm text-ui-muted">"Chưa có mã."</p>
                    <TheoQuyen feature="tool.qr_sua"><a href="/tool/ma-qr" class=format!("{NUT} max-md:hidden")>"Tạo mã QR"</a></TheoQuyen>
                }.into_any(),
                Err(_) => view! { <p class="m-0 text-sm text-ui-muted">"Không tải được mã QR."</p> }.into_any(),
            }}
        </section>
    }
}
