//! Tool hỗ trợ › Chuyển đổi dữ liệu (`/tool/chuyen-doi[?buoc=2|3|4]`, `?xem=lich-su[&lan=…]`): bốn bước và Lịch sử.
//! Phần đã chốt: `docs/giao-dien/tool-ho-tro.md`.

mod dien;
mod huong_dan;
mod khop;
mod lich_su;
mod nguon;
mod so;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

pub(super) use self::huong_dan::TaiKhoanGoogle;
use self::huong_dan::{GioiThieu, HuongDanBuoc};
pub(super) use self::nguon::{loi_view, ChonTab};
use super::super::api::*;
use super::super::kieu::*;
use super::{KHUNG, NUT_CHINH, NUT_LOC, NUT_PHU, TD, TH};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, CHON};

const HREF: &str = "/tool/chuyen-doi";
const HREF_LS: &str = "/tool/chuyen-doi?xem=lich-su";
const BUOC: [&str; 4] = ["Chọn nguồn", "Khớp cột", "So sánh", "Điền và chạy"];
pub(super) const BANG: &str = "w-full border-separate border-spacing-0";
pub(super) const O_NHAP: &str = "h-9 rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] text-ui-ink";
pub(super) const NHAN: &str = "inline-flex items-center whitespace-nowrap rounded-full px-2 py-0.5 text-xs font-semibold";
pub(super) const XANH: &str = "bg-ui-beo-bg text-ui-beo-ink";
pub(super) const VANG: &str = "bg-ui-count-2-bg text-ui-count-2-ink";
pub(super) const DO: &str = "bg-ui-count-3-bg text-ui-count-3-ink";
pub(super) const XAM: &str = "bg-ui-chip text-ui-ink-2";
pub(super) const H2: &str = "m-0 text-base font-semibold";

type KetTai<T> = Resource<Result<Option<T>, ServerFnError>>;

/// Dữ liệu của trang, tạo ở thân trang (máy chủ và trình duyệt khớp nhau khi hydrate).
#[derive(Clone, Copy)]
struct Ctx {
    phien: Resource<Result<Phien, ServerFnError>>,
    /// Mã bản nháp; rỗng khi chưa tải xong
    id: RwSignal<String>,
    /// Bảng dữ liệu đang xem ở bước 2, 3, 4
    phu: RwSignal<String>,
    khop: KetTai<KhopXem>,
    loc: RwSignal<LocSo>,
    so: KetTai<SoXem>,
    /// Bước 4: trang của bảng "chỉ có ở bảng dữ liệu"
    trang_them: RwSignal<usize>,
    them: KetTai<SoXem>,
    /// Bước 4: chỉ hiện ô sẽ đổi; trang
    loc_ke: RwSignal<(bool, usize)>,
    ke: KetTai<KeXem>,
    moi: RwSignal<u32>,
    lam: Action<Lenh, ()>,
}

impl Ctx {
    fn lenh(&self, l: Lenh) {
        self.lam.dispatch(l);
    }
}

/// Tên bảng, kèm loại nguồn.
fn nhan_loai(l: Loai) -> impl IntoView {
    let mau = match l {
        Loai::Sheet => XANH,
        Loai::Excel => VANG,
        Loai::Db => "bg-ui-hall-nora-bg text-ui-hall-nora-ink",
    };
    view! { <span class=format!("{NHAN} {mau}")>{l.ten()}</span> }
}

#[component]
pub fn ChuyenDoiPage() -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let q = use_query_map();
    let lay = move |k: &str| q.with(|m| m.get(k)).unwrap_or_default();
    let o_lich_su = Memo::new(move |_| lay("xem") == "lich-su");
    let buoc = Memo::new(move |_| lay("buoc").parse::<usize>().unwrap_or(1).clamp(1, 4));
    let lan = Memo::new(move |_| lay("lan"));

    let moi = RwSignal::new(0u32);
    let lam_moi = RwSignal::new(false);
    let phien = Resource::new(move || moi.get(), move |_| tool_cd_mo(lam_moi.get_untracked()));
    let (id, phu) = (RwSignal::new(String::new()), RwSignal::new(String::new()));
    Effect::new(move |_| {
        phien.with(|p| {
            if let Some(Ok(p)) = p {
                lam_moi.set(false);
                if id.with_untracked(|i| *i != p.id) {
                    id.set(p.id.clone());
                }
                if !p.phu.iter().any(|x| phu.with_untracked(|c| *c == x.id)) {
                    phu.set(p.phu.first().map(|x| x.id.clone()).unwrap_or_default());
                }
            }
        })
    });
    let o_buoc = move |b: usize| (!o_lich_su.get() && buoc.get() == b && id.with(|i| !i.is_empty()) && phu.with(|p| !p.is_empty())).then(|| (id.get(), phu.get()));
    let khop = Resource::new(
        move || (o_buoc(2), moi.get()),
        |(k, _)| async move { match k { Some((i, p)) => tool_cd_khop(i, p).await, None => Ok(None) } },
    );
    let loc = RwSignal::new(LocSo { nhom: NhomXem::GanGiong, trang: 1, ..Default::default() });
    let so = Resource::new(
        move || (o_buoc(3), loc.get(), moi.get()),
        |(k, l, _)| async move { match k { Some((phien, phu)) => tool_cd_so(LocSo { phien, phu, ..l }).await, None => Ok(None) } },
    );
    let trang_them = RwSignal::new(1usize);
    let them = Resource::new(
        move || (o_buoc(4), trang_them.get(), moi.get()),
        |(k, trang, _)| async move { match k { Some((phien, phu)) => tool_cd_so(LocSo { phien, phu, nhom: NhomXem::ChiPhu, ly_do: String::new(), trang }).await, None => Ok(None) } },
    );
    // Bước 4 mở được cả khi chỉ có bảng cần điền kết quả (đổi một nguồn thành bảng mới hoặc file)
    let o_4 = move || (!o_lich_su.get() && buoc.get() == 4 && id.with(|i| !i.is_empty())).then(|| id.get());
    let loc_ke = RwSignal::new((true, 1usize));
    let ke = Resource::new(
        move || (o_4(), loc_ke.get(), moi.get()),
        |(k, (doi, trang), _)| async move { match k { Some(i) => tool_cd_ke(i, doi, trang).await, None => Ok(None) } },
    );
    let lam = Action::new(move |l: &Lenh| {
        let l = l.clone();
        async move {
            match tool_cd_lam(id.get_untracked(), l).await {
                Ok(k) if k.ok && k.message.is_empty() => {}
                Ok(k) => toasts.push(k.ok, k.message),
                Err(e) => toasts.push(false, err_text(&e)),
            }
            moi.update(|m| *m += 1);
        }
    });
    let ctx = Ctx { phien, id, phu, khop, loc, so, trang_them, them, loc_ke, ke, moi, lam };
    let hoi_lai = RwSignal::new(false);

    // Chỉ có một bảng thì không có gì để so: bước 2, 3 mờ đi
    let bo_qua = move |b: usize| matches!(b, 2 | 3) && buoc.get() != b && phu.with(|p| p.is_empty());
    let the = move |b: usize| {
        let href = if b == 1 { HREF.to_string() } else { format!("{HREF}?buoc={b}") };
        view! {
            <a href=href aria-current=move || (buoc.get() == b).then_some("step")
                class=move || format!("{NUT_LOC} inline-flex items-center no-underline {} {}", if bo_qua(b) { "opacity-45" } else { "" }, if buoc.get() == b { "border-ui-accent-2 bg-ui-accent-2 font-semibold text-ui-surface" } else if buoc.get() > b && !bo_qua(b) { "border-ui-ok bg-ui-beo-bg text-ui-beo-ink" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })>
                {move || if buoc.get() > b && !bo_qua(b) { format!("✓ {}", BUOC[b - 1]) } else { format!("{b} {}", BUOC[b - 1]) }}
            </a>
        }
    };
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:px-0 md:pt-3.5" data-testid="tool-chuyen-doi">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h1 class="m-0 text-2xl font-bold md:text-[1.75rem]">"Chuyển đổi dữ liệu"</h1>
                <div class="flex gap-1.5 max-md:hidden">
                    <Show when=move || o_lich_su.get() fallback=move || view! {
                        <button type="button" class=NUT_PHU on:click=move |_| hoi_lai.set(true)>"Làm lại từ đầu"</button>
                        <a href=HREF_LS class=format!("{NUT_PHU} inline-flex items-center no-underline")>"Lịch sử"</a>
                    }>
                        <a href=HREF class=format!("{NUT_PHU} inline-flex items-center no-underline")>"‹ Quay lại"</a>
                    </Show>
                </div>
            </div>
            <p class="m-0 rounded-xl border border-ui-line bg-ui-surface p-6 text-center text-sm text-ui-muted md:hidden">"Tool hỗ trợ chỉ dùng trên máy tính."</p>
            <div class="flex flex-col gap-3 max-md:hidden">
                <Show when=move || o_lich_su.get() fallback=move || view! {
                    <Show when=move || buoc.get() == 1><GioiThieu /></Show>
                    <nav class="flex flex-wrap items-center gap-1.5" aria-label="Các bước">{(1..=4).map(the).collect_view()}</nav>
                    {move || view! { <HuongDanBuoc buoc=buoc.get() /> }}
                    <Transition fallback=|| view! { <TableSkeleton /> }>
                        {move || { let b = buoc.get(); Suspend::new(async move {
                            match ctx.phien.await {
                                Ok(p) => match b {
                                    1 => view! { <nguon::ChonNguon p=p ctx=ctx /> }.into_any(),
                                    _ if p.chinh.is_empty() => thieu("Chưa chọn bảng cần điền kết quả. Về bước 1, bấm “Chọn làm bảng cần điền kết quả”."),
                                    4 => view! { <dien::Dien p=p ctx=ctx /> }.into_any(),
                                    _ if p.phu.is_empty() => thieu("Cần ít nhất một bảng dữ liệu để so sánh. Về bước 1 thêm nguồn, hoặc sang bước 4 nếu chỉ muốn chuyển bảng này sang Database hoặc file."),
                                    2 => view! { <khop::KhopCot p=p ctx=ctx /> }.into_any(),
                                    _ => view! { <so::SoSanh p=p ctx=ctx /> }.into_any(),
                                },
                                Err(e) => view! { <ErrorNotice title="Không tải được." message=err_text(&e) /> }.into_any(),
                            }
                        }) }}
                    </Transition>
                }>
                    <lich_su::LichSu lan=lan />
                </Show>
            </div>
            {move || hoi_lai.get().then(|| view! {
                <Hoi tieu_de="Làm lại từ đầu?" nut="Làm lại từ đầu" on_close=Callback::new(move |_| hoi_lai.set(false))
                    on_ok=Callback::new(move |_| { hoi_lai.set(false); lam_moi.set(true); moi.update(|m| *m += 1); })>
                    <p class="m-0 text-sm">"Bỏ các nguồn và lựa chọn đang làm. Bảng gốc và lịch sử giữ nguyên."</p>
                </Hoi>
            })}
        </div>
    }
}

fn thieu(m: &'static str) -> AnyView {
    view! { <p class="m-0 rounded-xl border border-ui-line bg-ui-warn-bg px-4 py-3 text-sm text-ui-warn-ink" data-testid="thieu">{m}</p> }.into_any()
}

/// Hộp hỏi lại trước một việc.
#[component]
pub(super) fn Hoi(tieu_de: &'static str, nut: &'static str, on_close: Callback<()>, on_ok: Callback<()>, #[prop(optional, into)] ban: Signal<bool>, children: Children) -> impl IntoView {
    use crate::components::ui::{Dialog, DialogActions};
    view! {
        <Dialog title=tieu_de on_close=on_close>
            <div class="flex flex-col gap-3 px-5 pb-5 pt-4 text-ui-ink">
                {children()}
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| on_close.run(())>"Đóng"</button>
                    <button type="button" class=NUT_CHINH data-testid="nut-dong-y" disabled=move || ban.get() on:click=move |_| on_ok.run(())>{nut}</button>
                </DialogActions>
            </div>
        </Dialog>
    }
}

/// Chọn bảng dữ liệu đang xem (khi có từ hai bảng dữ liệu).
#[component]
fn ChonPhu(p: Phien, ctx: Ctx) -> impl IntoView {
    let ten = move |id: &str| p.nguon.iter().find(|n| n.id == id).map(|n| n.ten.clone()).unwrap_or_default();
    (p.phu.len() > 1).then(|| view! {
        <div class="flex flex-wrap items-center gap-1.5" role="group" aria-label="Bảng dữ liệu">
            <span class="text-[0.8125rem] text-ui-muted">"Bảng dữ liệu"</span>
            {p.phu.iter().map(|x| {
                let (id, id2, id3) = (x.id.clone(), x.id.clone(), x.id.clone());
                view! {
                    <button type="button" aria-pressed=move || ctx.phu.with(|c| *c == id).to_string()
                        class=move || format!("{NUT_LOC} {}", if ctx.phu.with(|c| *c == id2) { "border-ui-accent-2 bg-ui-accent-2 text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })
                        on:click=move |_| { ctx.loc.update(|l| { l.trang = 1; l.ly_do.clear(); }); ctx.trang_them.set(1); ctx.phu.set(id3.clone()); }>
                        {ten(&x.id)}
                    </button>
                }
            }).collect_view()}
        </div>
    })
}

/// Nút sang bước sau.
fn tiep(b: usize) -> impl IntoView {
    view! {
        <div class="flex justify-end gap-2">
            {(b > 2).then(|| view! { <a href=format!("{HREF}?buoc={}", b - 2) class=format!("{NUT_PHU} inline-flex h-9! items-center no-underline")>"‹ Bước trước"</a> })}
            <a href=format!("{HREF}?buoc={b}") class=format!("{NUT_CHINH} inline-flex items-center no-underline") data-testid="nut-tiep">{format!("Tiếp: {}", BUOC[b - 1])}</a>
        </div>
    }
}

pub(super) fn dau_bang(cot: Vec<String>) -> impl IntoView {
    view! { <thead><tr>{cot.into_iter().map(|c| view! { <th class=TH>{c}</th> }).collect_view()}</tr></thead> }
}

/// Ô trống ghi rõ "trống".
fn o_chu(s: &str) -> AnyView {
    if s.is_empty() { view! { <span class="text-ui-muted">"trống"</span> }.into_any() } else { s.to_string().into_any() }
}
