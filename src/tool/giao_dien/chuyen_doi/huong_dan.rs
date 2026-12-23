//! Lời giới thiệu, hướng dẫn từng bước và cách lấy khóa Google (người dùng yêu cầu 23/12/2026: "phải thêm ghi chú rõ ràng").

use leptos::prelude::*;

use super::super::super::api::tool_cd_email;
use super::NUT_PHU;
use crate::browser::copy_text;
use crate::components::toast::Toasts;
use crate::components::ui::NutAnHien;

const O_GHI: &str = "rounded-[10px] border border-ui-line border-l-4 border-l-[#1d5fa3] bg-[#edf4fb] py-2.5 pl-4 pr-4 text-[0.8125rem] leading-relaxed text-ui-ink";
const B: &str = "font-semibold";

const BUOC: [&[&str]; 4] = [
    &[
        "Bấm nút “+” để thêm nguồn. So sánh cần ít nhất 2 nguồn; chỉ đổi một bảng sang Database hoặc file thì 1 nguồn là đủ.",
        "Xem tên cột và vài dòng mẫu. Tên cột sai thì chọn lại dòng tiêu đề.",
        "Bấm “Chọn làm bảng cần điền kết quả” ở bảng muốn giữ và bổ sung. Các bảng còn lại là bảng dữ liệu.",
    ],
    &[
        "Mỗi dòng là hai cột có cùng nội dung ở hai bảng. App đã tìm sẵn, sai thì chọn lại.",
        "“Nhận dạng” là cột dùng để biết hai dòng là một món, ví dụ tên, mã, quy cách. Số lượng để “Chỉ báo lệch”.",
        "Cột chỉ có ở bảng dữ liệu (ví dụ Ngày bảo trì): bảng cần điền kết quả có cột nhận thì ghép vào ở đây; không có thì tích “Lấy thêm” ở bước 4.",
        "Dòng cuối phải màu xanh mới đi tiếp được.",
    ],
    &[
        "Xem nhóm Gần giống trước: chỗ tô vàng là chỗ khác nhau.",
        "Bấm “Cùng món” nếu là một, “Khác món” nếu là hai, hoặc chọn món khác trong danh sách.",
        "Dòng chưa bấm thì không được điền. Ở bước này chưa có bảng nào thay đổi.",
    ],
    &[
        "Chọn nơi ghi kết quả, rồi chọn cách điền cho từng cột. Tool chỉ ghi các cột đã ghép, không ghi toàn bộ.",
        "Tạo bảng mới hoặc file mới thì tích được thêm cột của bảng dữ liệu. Ghi vào Google Sheet thì không thêm cột.",
        "Sửa ở ô “Sẽ thành” nếu muốn nội dung khác.",
        "Bảng dữ liệu để “Có” thì được sửa theo bảng cần điền kết quả, để “Không” thì giữ nguyên.",
        "Chỉ khi bấm “Đồng ý mẫu và chạy” dữ liệu mới thay đổi.",
    ],
];

#[component]
pub(super) fn GioiThieu() -> impl IntoView {
    let mo = RwSignal::new(true);
    view! {
        <section class="flex flex-col gap-1.5" data-testid="gioi-thieu">
            <div class="flex items-center gap-2"><b class="text-sm">"Tool này để làm gì"</b><NutAnHien mo=mo /></div>
            <Show when=move || mo.get()>
                <div class=O_GHI>
                    <p class="m-0">"Ghép và so sánh cùng một danh sách đang nằm ở nhiều nơi: Google Sheet, file Excel, Database."</p>
                    <ul class="m-0 mt-1 list-disc pl-5">
                        <li>"Chọn một bảng làm "<b class=B>"bảng cần điền kết quả"</b>", các bảng còn lại là "<b class=B>"bảng dữ liệu"</b>"."</li>
                        <li>"Tool tìm món giống nhau, gần giống, chỉ có ở một bên, kể cả khi bảng không có mã ID."</li>
                        <li>"Duyệt xong thì điền vào bảng cần điền kết quả, tạo bảng mới trên Database, hoặc chỉ xuất file."</li>
                        <li>"Chưa bấm “Đồng ý mẫu và chạy” thì chưa bảng nào bị đổi. Chạy rồi vẫn xem lại được trong Lịch sử và có nút “Trả lại như cũ”."</li>
                    </ul>
                </div>
            </Show>
        </section>
    }
}

#[component]
fn DanhSo(ds: &'static [&'static str]) -> impl IntoView {
    view! { <ol class=format!("{O_GHI} m-0 list-decimal pl-8")>{ds.iter().map(|x| view! { <li>{*x}</li> }).collect_view()}</ol> }
}

#[component]
pub(super) fn HuongDanBuoc(buoc: usize) -> impl IntoView {
    let mo = RwSignal::new(true);
    view! {
        <section class="flex flex-col gap-1.5" data-testid="huong-dan-buoc">
            <div class="flex items-center gap-2"><b class="text-sm">"Hướng dẫn bước này"</b><NutAnHien mo=mo /></div>
            <Show when=move || mo.get()><DanhSo ds=BUOC[buoc - 1] /></Show>
        </section>
    }
}

#[component]
pub(super) fn HuongDanLichSu() -> impl IntoView {
    let mo = RwSignal::new(true);
    view! {
        <section class="flex flex-col gap-1.5">
            <div class="flex items-center gap-2"><b class="text-sm">"Hướng dẫn"</b><NutAnHien mo=mo /></div>
            <Show when=move || mo.get()><DanhSo ds=&[
                "Mỗi dòng là một lần đã bấm chạy, mới nhất ở trên. Admin thấy mọi lần, người khác chỉ thấy lần của mình.",
                "Bấm “Xem” để biết từng ô đã đổi từ gì thành gì, ở bảng nào.",
                "“Trả lại như cũ” đưa các ô của lần đó về nội dung trước khi chạy. Ô nào đã có người sửa sau đó thì giữ nguyên và báo ra.",
            ] /></Show>
        </section>
    }
}

/// Email phải được chia sẻ Sheet, và các bước lấy khóa khi app chưa có khóa.
#[component]
pub(super) fn TaiKhoanGoogle() -> impl IntoView {
    let email = LocalResource::new(tool_cd_email);
    let toasts = expect_context::<Toasts>();
    view! {
        <Suspense fallback=|| view! { <p class="m-0 text-[0.8125rem] text-ui-muted">"Đang xem khóa Google…"</p> }>
            {move || Suspend::new(async move {
                let email = email.await.ok().flatten();
                let co = email.is_some();
                let mo = RwSignal::new(!co);
                let dau = match email {
                    Some(e) => {
                        let chep = e.clone();
                        view! {
                            <div class="flex flex-wrap items-center gap-2">
                                <span>"Tài khoản cần chia sẻ Sheet:"</span>
                                <span class="break-all rounded-md border border-ui-line-strong bg-ui-surface px-2 py-1 font-mono text-xs" data-testid="email-khoa">{e}</span>
                                <button type="button" class=NUT_PHU on:click=move |_| copy_text(&chep, move |ok| toasts.push(ok, if ok { "Đã chép email" } else { "Không chép được. Hãy chọn email rồi chép bằng tay." }))>"Chép email"</button>
                            </div>
                        }.into_any()
                    }
                    None => view! { <p class="m-0 font-semibold text-ui-late-ink" data-testid="chua-co-khoa">"App chưa có khóa Google nên chưa đọc được Google Sheet. Nhờ Admin làm theo các bước dưới đây."</p> }.into_any(),
                };
                view! {
                    <div class=format!("{O_GHI} flex flex-col gap-2") data-testid="tai-khoan-google">
                        {dau}
                        <ul class="m-0 list-disc pl-5">
                            <li>"Mở Google Sheet, bấm "<b class=B>"Chia sẻ"</b>", dán email trên vào."</li>
                            <li>"Chỉ đọc, so sánh, xuất file: chọn "<b class=B>"Người xem"</b>"."</li>
                            <li>"Muốn tool điền vào Sheet đó: chọn "<b class=B>"Người chỉnh sửa"</b>"."</li>
                        </ul>
                        <div class="flex items-center gap-2"><b class=B>"Cách lấy khóa JSON và thêm vào app"</b><NutAnHien mo=mo /></div>
                        <Show when=move || mo.get()>
                            <ol class="m-0 flex list-decimal flex-col gap-1 pl-5" data-testid="cach-lay-khoa">
                                <li><b class=B>"Tạo dự án: "</b>"mở console.cloud.google.com, đăng nhập Google, bấm chọn dự án ở trên cùng → Dự án mới → Tạo."</li>
                                <li><b class=B>"Bật API: "</b>"API và dịch vụ → Thư viện → tìm “Google Sheets API” → Bật."</li>
                                <li><b class=B>"Tạo tài khoản dịch vụ: "</b>"IAM và quản trị → Tài khoản dịch vụ → Tạo tài khoản dịch vụ → đặt tên → Xong."</li>
                                <li><b class=B>"Tải khóa: "</b>"bấm vào tài khoản vừa tạo → Khóa → Thêm khóa → Tạo khóa mới → JSON → Tạo. Máy tải về một file .json."</li>
                                <li><b class=B>"Thêm vào app: "</b><a class="text-ui-accent underline" href="/settings?tab=sources&o=cai-dat&muc=a">"Quản trị › Nguồn dữ liệu › Cài đặt › A. Khóa Google"</a>" → Thêm khóa → chọn file .json → Lưu và kiểm tra."</li>
                                <li><b class=B>"Chọn khóa: "</b>"ở mục B. Cài đặt ứng dụng dùng khóa, dòng “Dữ liệu chung” chọn khóa vừa thêm. Tool này dùng chung khóa đó."</li>
                                <li><b class=B>"Chia sẻ Sheet: "</b>"quay lại đây chép email rồi chia sẻ Sheet như trên."</li>
                            </ol>
                        </Show>
                        <p class="m-0 text-ui-late-ink">"File .json là mật khẩu: không gửi cho ai, không đăng lên mạng."</p>
                    </div>
                }
            })}
        </Suspense>
    }
}
