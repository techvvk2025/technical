//! Trang mở ra khi quét mã QR (`/q/<mẫu>?m=<mã>`): danh sách form người quét được dùng. Không có thanh ứng dụng dưới cùng.
//! Chưa đăng nhập thì `require_login` đưa sang trang đăng nhập, xong quay lại đúng trang này.

use leptos::prelude::*;
use leptos_router::hooks::{use_params_map, use_query_map};

use crate::api::quet_qr::quet_qr;
use crate::components::auth_shell::AuthShell;
use crate::components::ui::err_text;

const NUT: &str = "nut-chinh flex min-h-12 w-full items-center justify-center rounded-[10px] px-4 text-base font-semibold text-ui-surface no-underline";

#[component]
pub fn QuetQrPage() -> impl IntoView {
    let (p, q) = (use_params_map(), use_query_map());
    let khoa = move || (p.with(|p| p.get("mau")).unwrap_or_default(), q.with(|q| q.get("m")).unwrap_or_default());
    // Chỉ gọi một lần: máy chủ dựng trang xong thì trình duyệt dùng lại kết quả
    let kq = Resource::new_blocking(khoa, |(mau, ma)| quet_qr(mau, ma));
    let bao = |m: String| view! { <p class="m-0 rounded-lg bg-ui-late-bg px-3 py-2.5 text-sm text-ui-late-ink" role="alert" data-testid="loi-quet">{m}</p> };
    view! {
        <AuthShell title="Chọn việc" subtitle="">
            <div class="flex flex-col gap-3" data-testid="quet-qr">
                <Suspense fallback=|| view! { <p class="m-0 text-sm text-ui-muted">"Đang tìm mã…"</p> }>
                    {move || Suspend::new(async move {
                        let k = match kq.await {
                            Ok(k) => k,
                            Err(e) => return bao(err_text(&e)).into_any(),
                        };
                        let trong = k.form.is_empty() && k.loi.is_empty();
                        view! {
                            <div class="rounded-xl border border-ui-line bg-ui-bg px-4 py-3">
                                <p class="m-0 break-all text-lg font-bold" data-testid="ma-quet">{k.ma}</p>
                                {(!k.ten.is_empty()).then(|| view! { <p class="m-0 mt-0.5 break-words text-sm">{k.ten}</p> })}
                                {(!k.mau.is_empty()).then(|| view! { <p class="m-0 mt-1 text-xs text-ui-muted">{k.mau}</p> })}
                            </div>
                            {(!k.loi.is_empty()).then(|| bao(k.loi))}
                            {trong.then(|| bao("Tài khoản này chưa có quyền dùng form nào của mã.".into()))}
                            {k.form.into_iter().map(|(ten, href)| view! { <a class=NUT href=href rel="external">{ten}</a> }).collect_view()}
                            <a class="text-center text-sm text-ui-ink-3" href="/" rel="external">"Về trang chủ"</a>
                        }.into_any()
                    })}
                </Suspense>
            </div>
        </AuthShell>
    }
}
