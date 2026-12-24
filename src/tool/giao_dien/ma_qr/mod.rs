//! Tool hỗ trợ › Tạo mã QR code (`/tool/ma-qr`) và Lịch sử mã đã tạo (`/tool/lich-su-ma-qr`).
//! Phần đã chốt: `docs/giao-dien/tool-ho-tro.md`.
//!
//! `/tool/ma-qr`: danh sách mẫu · `?tao=1[&tu=<mẫu>&ban=<n>]` tạo mẫu, có sẵn cài đặt khi tạo bản sao ·
//! `?sua=<mẫu>[&ban=<n>]` sửa, có sẵn cài đặt của bản cũ khi khôi phục · `?mau=<mẫu>` danh sách mã · `?mau=<mẫu>&xuat=in|pdf|anh` in tem.

mod danh_sach;
mod in_tem;
mod lich_su;
mod mau;
mod tao_mau;

use std::collections::BTreeSet;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

pub use self::lich_su::LichSuMaQrPage;
use super::super::api::*;
use super::super::kieu_qr::*;
use super::chuyen_doi::{dau_bang, BANG, H2, NHAN, O_NHAP, XAM, XANH};
use super::{KHUNG, NUT_CHINH, NUT_LOC, NUT_PHU, TD};
use crate::api::export::build;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, TheoQuyen, CHON};

const HREF: &str = "/tool/ma-qr";
const HREF_LS: &str = "/tool/lich-su-ma-qr";
/// Quyền tạo, sửa, xóa mẫu.
const SUA: &str = "tool.qr_sua";
const NUT_LINK: &str = "inline-flex items-center justify-center no-underline";

fn href(p: &[(&str, &str)]) -> String {
    format!("{HREF}?{}", build(&p.iter().map(|(k, v)| (*k, v.to_string())).collect::<Vec<_>>()))
}

#[derive(Clone, PartialEq)]
enum Xem {
    Mau,
    /// (mẫu đang sửa, mẫu lấy cài đặt, bản)
    Sua(String, String, Option<i32>),
    Ma(String),
    Xuat(String, Cach),
}

fn khung(tieu_de: impl Fn() -> &'static str + Send + Sync + 'static, nut: AnyView, than: AnyView) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:px-0 md:pt-3.5" data-testid="tool-ma-qr">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h1 class="m-0 text-2xl font-bold md:text-[1.75rem]">{tieu_de}</h1>
                <div class="flex gap-1.5 max-md:hidden">{nut}</div>
            </div>
            <p class="m-0 rounded-xl border border-ui-line bg-ui-surface p-6 text-center text-sm text-ui-muted md:hidden">"Tool hỗ trợ chỉ dùng trên máy tính."</p>
            <div class="flex flex-col gap-3 max-md:hidden">{than}</div>
        </div>
    }
}

fn quay_lai(href: String) -> impl IntoView {
    view! { <a href=href class=format!("{NUT_PHU} {NUT_LINK}")>"‹ Quay lại"</a> }
}

fn khong_co() -> AnyView {
    view! { <p class="m-0 rounded-xl border border-ui-line bg-ui-surface p-6 text-center text-sm text-ui-muted" data-testid="khong-co-mau">"Không tìm thấy mẫu này."</p> }.into_any()
}

#[component]
pub fn MaQrPage() -> impl IntoView {
    let q = use_query_map();
    let xem = Memo::new(move |_| {
        q.with(|m| {
            let lay = |k: &str| m.get(k).unwrap_or_default();
            let ban = lay("ban").parse().ok();
            if !lay("tao").is_empty() {
                Xem::Sua(String::new(), lay("tu"), ban)
            } else if !lay("sua").is_empty() {
                Xem::Sua(lay("sua"), lay("sua"), ban)
            } else if !lay("mau").is_empty() {
                Cach::tu(&lay("xuat")).map_or_else(|| Xem::Ma(lay("mau")), |c| Xem::Xuat(lay("mau"), c))
            } else {
                Xem::Mau
            }
        })
    });
    let moi = RwSignal::new(0u32);
    let ds = Resource::new(move || (xem.get() == Xem::Mau, moi.get()), |(co, _)| async move { if co { tool_qr_mau().await } else { Ok(Vec::new()) } });
    let mot = Resource::new(
        move || match xem.get() {
            Xem::Sua(_, tu, ban) if !tu.is_empty() => Some((tu, ban)),
            _ => None,
        },
        |k| async move { match k { Some((id, ban)) => tool_qr_mot(id, ban).await, None => Ok(None) } },
    );
    // Bộ lọc và các mã đã tick giữ nguyên khi sang trang In tem rồi quay lại
    let loc = RwSignal::new(LocMa { trang: 1, ..Default::default() });
    let chon = RwSignal::new(BTreeSet::<String>::new());
    Effect::new(move |truoc: Option<String>| {
        let nay = match xem.get() {
            Xem::Ma(m) | Xem::Xuat(m, _) => m,
            _ => String::new(),
        };
        if truoc.is_some_and(|t| t != nay) {
            loc.set(LocMa { trang: 1, ..Default::default() });
            chon.update(|c| c.clear());
        }
        nay
    });
    let ma = Resource::new(
        move || match xem.get() {
            Xem::Ma(m) | Xem::Xuat(m, _) => Some((LocMa { mau: m, ..loc.get() }, moi.get())),
            _ => None,
        },
        |k| async move { match k { Some((l, _)) => tool_qr_ma(l).await, None => Ok(None) } },
    );

    let tieu_de = move || match xem.get() {
        Xem::Sua(id, ..) if id.is_empty() => "Tạo mẫu QR",
        Xem::Sua(..) => "Sửa mẫu QR",
        Xem::Xuat(_, Cach::Anh) => "Tải ảnh QR",
        Xem::Xuat(..) => "In tem QR",
        _ => "Tạo mã QR code",
    };
    let nut = move || match xem.get() {
        Xem::Mau => view! {
            <TheoQuyen feature=SUA><a href=format!("{HREF}?tao=1") class=format!("{NUT_CHINH} {NUT_LINK}") data-testid="tao-mau">"+ Tạo mẫu"</a></TheoQuyen>
        }.into_any(),
        Xem::Xuat(m, _) => quay_lai(href(&[("mau", &m)])).into_any(),
        _ => quay_lai(HREF.into()).into_any(),
    };
    let than = move || match xem.get() {
        Xem::Mau => view! {
            <Transition fallback=|| view! { <TableSkeleton /> }>
                {move || Suspend::new(async move {
                    match ds.await {
                        Ok(d) => view! { <mau::CacMau ds=d moi=moi /> }.into_any(),
                        Err(e) => view! { <ErrorNotice title="Không tải được các mẫu." message=err_text(&e) /> }.into_any(),
                    }
                })}
            </Transition>
        }.into_any(),
        Xem::Sua(id, tu, ban) => view! {
            <Suspense fallback=|| view! { <TableSkeleton /> }>
                {move || {
                    let (id, tu) = (id.clone(), tu.clone());
                    Suspend::new(async move {
                        match mot.await {
                            Ok(None) if !tu.is_empty() => khong_co(),
                            Ok(m) => view! { <tao_mau::TaoMau id=id goc=m.unwrap_or_default() tu_ban=ban /> }.into_any(),
                            Err(e) => view! { <ErrorNotice title="Không tải được mẫu này." message=err_text(&e) /> }.into_any(),
                        }
                    })
                }}
            </Suspense>
        }.into_any(),
        Xem::Ma(_) => view! {
            <Transition fallback=|| view! { <TableSkeleton /> }>
                {move || Suspend::new(async move {
                    match ma.await {
                        Ok(Some(t)) => view! { <danh_sach::DanhSachMa t=t loc=loc chon=chon moi=moi /> }.into_any(),
                        Ok(None) => khong_co(),
                        Err(e) => view! { <ErrorNotice title="Không tải được danh sách mã." message=err_text(&e) /> }.into_any(),
                    }
                })}
            </Transition>
        }.into_any(),
        Xem::Xuat(m, c) => view! { <in_tem::InTem mau=m cach=c chon=chon /> }.into_any(),
    };
    khung(tieu_de, nut.into_any(), than.into_any())
}
