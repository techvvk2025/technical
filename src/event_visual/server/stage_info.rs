//! Từ mục KỸ THUẬT, dòng Layout của phiếu và (nếu có) file layout, dựng thông tin sân khấu của một tiệc: lệch hay không,
//! số đo đang dùng, số tấm, các điểm khác nhau giữa BEO và layout. Hàm `compute` là hàm thuần để kiểm thử;
//! `load` nạp từ cơ sở dữ liệu cho nhiều tiệc cùng lúc (một truy vấn).
//!
//! Quy tắc số đo: bình thường lấy từ mục KỸ THUẬT. Chỉ khi tiệc LỆCH và đã có file layout thì lấy số đo của layout
//! (giữ chiều cao của BEO vì bản vẽ mặt bằng không ghi chiều cao), và ghi lại chỗ nào khác BEO.

use super::{internal, pool};
use crate::event_visual::api::{GapDto, PartTiles, StageTiles, TechNote};
use crate::event_visual::stage_text::{detail_phrase, size_text};
use beo_parser::{parse_stage, tiles, Dims, LayoutCode, Skew};
use leptos::prelude::ServerFnError;
use std::collections::HashMap;

/// Số đo đọc từ file layout đã lưu (mét): (rộng, dài) của sân khấu và lối đi, khoảng cách tới tường.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayoutRow {
    pub stage: Option<(f64, f64)>,
    pub catwalk: Option<(f64, f64)>,
    /// ("left" | "right", mét)
    pub gap: Option<(String, f64)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StageInfo {
    pub skew: Option<Skew>,
    pub layout_code: Option<String>,
    pub has_layout: bool,
    /// Số đo đang dùng để vẽ và tính tấm.
    pub stage: Option<Dims>,
    pub catwalk: Option<Dims>,
    pub from_layout: bool,
    pub gap: Option<GapDto>,
    /// Các dòng "Sân khấu: BEO 7,2 × 3,6 m · Layout 6 × 3,6 m".
    pub diffs: Vec<String>,
    /// Dòng trong mục KỸ THUẬT đã dùng để suy ra số đo.
    pub sources: Vec<String>,
    pub tiles: StageTiles,
    /// Dòng (từ 0) của mục KỸ THUẬT ghi sân khấu / catwalk.
    pub stage_line: Option<usize>,
    pub catwalk_line: Option<usize>,
}

impl StageInfo {
    /// Ghi chú "→ 7 tấm 1,2m x 2,4m, 1 tấm 1,2m x 1,2m" chèn dưới dòng sân khấu và dòng catwalk.
    pub fn tech_notes(&self) -> Vec<TechNote> {
        let mut v = Vec::new();
        for (line, t) in [(self.stage_line, &self.tiles.stage), (self.catwalk_line, &self.tiles.catwalk)] {
            if let (Some(line), Some(t)) = (line, t) {
                v.push(TechNote { line, text: format!("→ {}", detail_phrase(t)) });
            }
        }
        v.sort_by_key(|n| n.line);
        v
    }

    pub fn skew_key(&self) -> Option<String> {
        self.skew.and_then(|s| s.key()).map(String::from)
    }
}

fn part(d: Dims) -> PartTiles {
    let size = size_text(d.width, d.length);
    match tiles(d.width, d.length) {
        Some(t) => PartTiles { large: t.large, small: t.small, divisible: true, size },
        None => PartTiles { large: 0, small: 0, divisible: false, size },
    }
}

fn differs(a: f64, b: f64) -> bool {
    (a - b).abs() > 0.05
}

pub fn compute(technical: &str, layout_code: Option<&str>, layout: Option<&LayoutRow>) -> StageInfo {
    let plan = parse_stage(technical);
    let skew = layout_code.and_then(LayoutCode::from_stored).map(|c| c.skew()).filter(|s| *s != Skew::Standard);
    let layout = layout.filter(|_| skew.is_some());

    let mut stage = plan.stage;
    let mut catwalk = plan.catwalk;
    let mut diffs = Vec::new();
    let mut from_layout = false;
    if let Some(l) = layout {
        let mut pick = |label: &str, beo: &mut Option<Dims>, lay: Option<(f64, f64)>| {
            let Some((w, len)) = lay else { return };
            if let Some(b) = *beo {
                if differs(b.width, w) || differs(b.length, len) {
                    diffs.push(format!("{label}: BEO {} · Layout {}", size_text(b.width, b.length), size_text(w, len)));
                }
            }
            *beo = Some(Dims { width: w, length: len, height: beo.and_then(|b| b.height) });
            from_layout = true;
        };
        pick("Sân khấu", &mut stage, l.stage);
        pick("Lối đi", &mut catwalk, l.catwalk);
    }

    // Dòng đầu tiên ghi sân khấu / catwalk (giống cách `parse_stage` chọn nguồn).
    let (mut stage_line, mut catwalk_line) = (None, None);
    for (i, line) in technical.lines().enumerate() {
        let p = parse_stage(line);
        if stage_line.is_none() && p.stage.is_some() {
            stage_line = Some(i);
        }
        if catwalk_line.is_none() && p.catwalk.is_some() {
            catwalk_line = Some(i);
        }
    }

    StageInfo {
        stage_line,
        catwalk_line,
        skew,
        layout_code: layout_code.map(String::from),
        has_layout: layout.is_some(),
        stage,
        catwalk,
        from_layout,
        gap: layout.and_then(|l| l.gap.clone()).map(|(side, meters)| GapDto { side, meters }),
        diffs,
        sources: plan.sources,
        tiles: StageTiles { stage: stage.map(part), catwalk: catwalk.map(part) },
    }
}

type Row = (i64, String, Option<String>, bool, Option<f64>, Option<f64>, Option<f64>, Option<f64>, Option<String>, Option<f64>);

fn info_of(r: Row) -> (i64, StageInfo) {
    let (id, technical, code, has, sw, sl, cw, cl, gs, gm) = r;
    let layout = has.then(|| LayoutRow {
        stage: sw.zip(sl),
        catwalk: cw.zip(cl),
        gap: gs.zip(gm),
    });
    let mut info = compute(&technical, code.as_deref(), layout.as_ref());
    // `has_layout` phải phản ánh file đã lưu kể cả khi tiệc (đã đổi phiếu) không còn lệch; để giao diện biết còn file.
    info.has_layout = info.has_layout || (has && info.skew.is_some());
    (id, info)
}

const SQL: &str = "SELECT e.id, e.technical, e.layout_code, (l.event_id IS NOT NULL), \
                   l.stage_w, l.stage_l, l.catwalk_w, l.catwalk_l, l.gap_side, l.gap_m \
                   FROM events e LEFT JOIN event_layouts l ON l.event_id = e.id WHERE e.id = ANY($1)";

/// Thông tin sân khấu của nhiều tiệc trong một truy vấn.
pub async fn load(ids: &[i64]) -> Result<HashMap<i64, StageInfo>, ServerFnError> {
    load_with(&pool(), ids).await.map_err(internal)
}

pub async fn load_with(pool: &sqlx::PgPool, ids: &[i64]) -> Result<HashMap<i64, StageInfo>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<Row> = sqlx::query_as(SQL).bind(ids).fetch_all(pool).await?;
    Ok(rows.into_iter().map(info_of).collect())
}

pub async fn load_one(id: i64) -> Result<StageInfo, ServerFnError> {
    Ok(load(&[id]).await?.remove(&id).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TECH: &str = "Hệ thống âm thanh\n- Sân khấu: 6m x 3m6 x 0.6m\n- Catwalk: 1m2 x 4m8 x 0.4m";

    fn lay(stage: (f64, f64), catwalk: (f64, f64)) -> LayoutRow {
        LayoutRow { stage: Some(stage), catwalk: Some(catwalk), gap: Some(("right".into(), 7.6)) }
    }

    #[test]
    fn standard_code_is_not_skewed_and_ignores_layout() {
        let i = compute(TECH, Some("6665_5665"), Some(&lay((9.0, 3.0), (1.2, 2.4))));
        assert_eq!(i.skew, None);
        assert!(!i.has_layout && !i.from_layout && i.diffs.is_empty() && i.gap.is_none());
        // vẫn tính số tấm theo BEO
        assert_eq!(i.tiles.stage.as_ref().map(|t| (t.large, t.small)), Some((7, 1)));
    }

    #[test]
    fn skewed_without_layout_uses_beo_dimensions() {
        let i = compute(TECH, Some("4766_667"), None);
        assert_eq!(i.skew, Some(Skew::Right));
        assert_eq!(i.skew_key().as_deref(), Some("right"));
        assert!(!i.has_layout && i.gap.is_none() && i.diffs.is_empty());
        assert_eq!(i.tiles.catwalk.as_ref().map(|t| (t.large, t.small)), Some((2, 0)));
    }

    #[test]
    fn skewed_with_same_layout_has_no_diff_but_has_gap() {
        let i = compute(TECH, Some("4766_667"), Some(&lay((6.0, 3.6), (1.2, 4.8))));
        assert!(i.has_layout && i.from_layout && i.diffs.is_empty());
        assert_eq!(i.gap, Some(GapDto { side: "right".into(), meters: 7.6 }));
        // chiều cao vẫn lấy từ BEO
        assert_eq!(i.stage.unwrap().height, Some(0.6));
    }

    #[test]
    fn skewed_with_different_layout_lists_both_sides_and_uses_layout() {
        let i = compute(TECH, Some("4766_667"), Some(&lay((7.2, 3.6), (1.2, 4.8))));
        assert_eq!(i.diffs, vec!["Sân khấu: BEO 6 × 3,6 m · Layout 7,2 × 3,6 m".to_string()]);
        assert_eq!(i.tiles.stage.as_ref().map(|t| (t.large, t.small)), Some((9, 0)));
    }

    #[test]
    fn not_divisible_sizes_are_flagged_not_rounded() {
        let i = compute("- Sân khấu: 5m x 3m", None, None);
        let t = i.tiles.stage.unwrap();
        assert!(!t.divisible);
        assert_eq!((t.large, t.small), (0, 0));
        assert_eq!(t.size, "5 × 3 m");
    }

    #[test]
    fn notes_go_under_the_stage_and_catwalk_lines() {
        let i = compute(TECH, None, None);
        let n = i.tech_notes();
        assert_eq!(
            n,
            vec![
                TechNote { line: 1, text: "→ 7 tấm 1,2m x 2,4m, 1 tấm 1,2m x 1,2m".into() },
                TechNote { line: 2, text: "→ 2 tấm 1,2m x 2,4m".into() },
            ]
        );
    }

    #[test]
    fn no_stage_in_technical_means_no_tiles() {
        let i = compute("Hệ thống âm thanh", None, None);
        assert_eq!(i.tiles, StageTiles::default());
    }
}
