//! Màu theo mức và hiệu ứng nổi của biểu đồ ở trang Tổng quan (yêu cầu người dùng 23/12/2026): thanh có khối, lê chuột vào
//! dòng / ô / cột nào thì phần đó nổi lên. CSS: `.thanh-3d`, `.noi-3d` ở `style/tailwind.css`.

use leptos::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Muc {
    Thap,
    Vua,
    Cao,
}

impl Muc {
    /// So với mức trung bình của kỳ: từ 1,5 lần là Cao, từ trung bình trở lên là Vừa.
    pub fn theo_trung_binh(so: f64, trung_binh: f64) -> Self {
        if trung_binh > 0.0 && so >= 1.5 * trung_binh {
            Muc::Cao
        } else if trung_binh > 0.0 && so >= trung_binh {
            Muc::Vua
        } else {
            Muc::Thap
        }
    }

    /// Màu thanh và ô chú thích.
    pub fn mau_thanh(self) -> &'static str {
        match self {
            Muc::Thap => "bg-ui-bar-done",
            Muc::Vua => "bg-ui-bar-due",
            Muc::Cao => "bg-ui-bar-late",
        }
    }

    /// Lớp màu của một ô (dùng với `--app`, `--app-bg`).
    pub fn sac(self) -> &'static str {
        match self {
            Muc::Thap => "sac-xanh-la",
            Muc::Vua => "sac-vang",
            Muc::Cao => "sac-do",
        }
    }
}

/// Dòng chú thích màu: tên của từng mức, thấp đến cao.
pub fn chu_thich_muc(ten: [&'static str; 3]) -> impl IntoView {
    let o = [Muc::Thap, Muc::Vua, Muc::Cao]
        .into_iter()
        .zip(ten)
        .map(|(m, ten)| view! { <span class="flex items-center gap-1.5"><span class=format!("thanh-3d inline-block size-2.5 rounded-[2px] {}", m.mau_thanh())></span>{ten}</span> })
        .collect_view();
    view! { <div class="mb-2.5 flex flex-wrap gap-x-4 gap-y-1 text-xs text-ui-ink-3">{o}</div> }
}

#[cfg(test)]
mod tests {
    use super::Muc;

    #[test]
    fn chia_ba_muc_theo_trung_binh() {
        let m = |so| Muc::theo_trung_binh(so, 100.0);
        assert_eq!([99.9, 100.0, 149.9, 150.0].map(m), [Muc::Thap, Muc::Vua, Muc::Vua, Muc::Cao]);
        assert_eq!(Muc::theo_trung_binh(0.0, 0.0), Muc::Thap);
    }
}
