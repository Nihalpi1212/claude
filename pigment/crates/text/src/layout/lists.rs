//! Pigment (PORTS-B B5, row 14): bulleted and numbered lists. A list paragraph's marker ("•",
//! "3.", "iv." …) is drawn in its left indent, on its first line's baseline, in the paragraph's
//! first character's style. The numbering and the default bullets are the JavaScript Pigment's
//! (`lib/type/paragraph.js` `listNumber`, `listFormatter`, `toRoman`, `toAlpha`), kept as its
//! users had them; craft-text's `lists::markers` numbers differently (letters after "z" and a
//! deeper bulleted item inside a numbered list).
//!
//! The marker glyphs are appended to [`TextLayout::glyphs`] with an empty text range at the
//! paragraph's start and no cluster, so carets, selection and hit testing never land on them.

use parley::{LayoutContext, PositionedLayoutItem};
use photocraft_doc::TextLayer;
use photocraft_doc::text::{LIST_NUMBER_STYLES, ListKind, ListStyle, ParagraphStyle, TextDirection};

use super::shaping::{Para, running_starts};
use super::style::{style_props, synthetic_bold};
use super::{GlyphFace, GlyphOrient, PlacedGlyph, RunBrush, TextLayout, run_index_at, split_paragraphs};
use crate::fonts::FontDb;

/// The default bullets, by level (JS `BULLETS`).
const BULLETS: [&str; 3] = ["\u{2022}", "\u{25E6}", "\u{25AA}"];

/// How far the marker's end sits before the line's start, in ems of its size (JS: 0.25 em).
const MARKER_GAP_EM: f32 = 0.25;

/// `n` in lowercase Roman numerals; `n` itself when it is 0.
pub(crate) fn to_roman(mut n: u64) -> String {
    const ROMAN: [(u64, &str); 13] =
        [(1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")];
    if n == 0 {
        return n.to_string();
    }
    let mut out = String::new();
    for (v, r) in ROMAN {
        while n >= v {
            out.push_str(r);
            n -= v;
        }
    }
    out
}

/// `n` in lowercase letters: a … z, aa, ab … (JS `toAlpha`); `n` itself when it is 0.
pub(crate) fn to_alpha(n: u64) -> String {
    if n == 0 {
        return n.to_string();
    }
    let mut s = Vec::new();
    let mut k = n;
    while k > 0 {
        s.push(b'a' + ((k - 1) % 26) as u8);
        k = (k - 1) / 26;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

/// The label of number `n` in a numbering style (`"decimal"` 3 → "3", `"upperRoman"` 4 → "IV").
fn number_label(n: u64, style: &str) -> String {
    match style {
        "lowerAlpha" => to_alpha(n),
        "upperAlpha" => to_alpha(n).to_uppercase(),
        "lowerRoman" => to_roman(n),
        "upperRoman" => to_roman(n).to_uppercase(),
        _ => n.to_string(),
    }
}

/// The number of numbered paragraph `i`: counted over the numbered paragraphs before it at its
/// level; a paragraph that is not a numbered list item, or one at a shallower level, ends the count
/// (a nested list restarts after each item of its parent). The first item's `start` is the first
/// number (JS `listNumber`).
fn list_number(paras: &[ParagraphStyle], i: usize) -> Option<u64> {
    let list = paras.get(i)?.list.as_ref().filter(|l| l.kind == ListKind::Number)?;
    let mut count = 0u64;
    let mut first = list;
    for p in paras[..=i].iter().rev() {
        let Some(l) = p.list.as_ref().filter(|l| l.kind == ListKind::Number) else {
            break;
        };
        if l.level < list.level {
            break;
        }
        if l.level == list.level {
            count += 1;
            first = l;
        }
    }
    // A file can hold any start (the commands keep it to 0..=9999): a huge one would make a
    // Roman numeral of millions of letters.
    Some(u64::from(first.start.min(ListStyle::MAX_START)) + count - 1)
}

/// The marker text of paragraph `i` of `paras`, or `None` when it is no list item. Bullets: the
/// paragraph's own marker, else •, ◦, ▪ by level (a chosen marker stays at every level);
/// numbers: "1." in the paragraph's numbering style (JS `listFormatter`).
pub(crate) fn marker_text(paras: &[ParagraphStyle], i: usize) -> Option<String> {
    let list = paras.get(i)?.list.as_ref()?;
    match list.kind {
        ListKind::Bullet => {
            let m = list.marker.as_str();
            let chosen = !m.is_empty() && m != BULLETS[0] && m.chars().count() <= 2 && !LIST_NUMBER_STYLES.contains(&m);
            Some(if chosen { m.to_string() } else { BULLETS[usize::from(list.level) % BULLETS.len()].to_string() })
        }
        ListKind::Number => {
            let style = if LIST_NUMBER_STYLES.contains(&list.marker.as_str()) { list.marker.as_str() } else { "decimal" };
            Some(format!("{}.", number_label(list_number(paras, i)?, style)))
        }
    }
}

/// The marker of each paragraph of `t` (by paragraph index), or an empty list when no paragraph is
/// a list item.
pub(super) fn markers(t: &TextLayer) -> Vec<Option<String>> {
    let runs = t.paragraph_runs();
    if runs.iter().all(|r| r.style.list.is_none()) {
        return Vec::new();
    }
    let starts = running_starts(runs.iter().map(|r| r.len));
    let paras: Vec<ParagraphStyle> = split_paragraphs(&t.text).iter().map(|p| runs[run_index_at(&starts, p.start)].style.clone()).collect();
    (0..paras.len()).map(|i| marker_text(&paras, i)).collect()
}

impl Para<'_> {
    /// Draws the paragraph's list marker, if it has one, before its first line (`out`'s last line):
    /// shaped in the paragraph's first character's style, its end 0.25 em before the line's start
    /// (after it, for right-to-left paragraphs), on the line's baseline. Vertical type draws none.
    pub(super) fn place_marker(&self, lcx: &mut LayoutContext<RunBrush>, fonts: &mut FontDb, out: &mut TextLayout) {
        let env = self.env;
        let Some(marker) = env.list_markers.get(self.index).and_then(Option::as_deref) else {
            return;
        };
        let Some(line) = out.lines.last().cloned() else { return };
        if env.vertical || line.paragraph != self.index {
            return;
        }
        let si = env.style_at(self.start);
        let st = &env.styles[si];
        let hs = if st.horizontal_scale > 0.0 { st.horizontal_scale } else { 1.0 };
        let fallback: Vec<String> = fonts.fallback_stack().map(str::to_string).collect();
        let mut b = lcx.ranged_builder(&mut fonts.fcx, marker, 1.0, false);
        for p in style_props(st, env.k, &fallback, si as u32, env.small_caps[si]) {
            b.push_default(p);
        }
        let mut layout = b.build(marker);
        layout.break_all_lines(None);
        // The marker's glyphs at a pen from 0, and their faces.
        let mut glyphs: Vec<PlacedGlyph> = Vec::new();
        let mut pen = 0.0f32;
        for l in layout.lines() {
            for item in l.items() {
                let PositionedLayoutItem::GlyphRun(gr) = item else { continue };
                let run = gr.run();
                let synth = run.synthesis();
                let face = out.faces.len() as u32;
                out.faces.push(GlyphFace {
                    font: run.font().clone(),
                    coords: run.normalized_coords().to_vec(),
                    size_px: run.font_size(),
                    embolden: synthetic_bold(synth.embolden(), st.weight, run.font_attrs().weight.value()),
                    skew_deg: synth.skew().unwrap_or(0.0),
                    x_scale: 1.0,
                });
                for g in gr.glyphs() {
                    glyphs.push(PlacedGlyph {
                        face,
                        id: g.id,
                        x: pen + g.x * hs,
                        y: line.baseline + g.y,
                        style: si as u32,
                        orient: GlyphOrient::Horizontal,
                        line_center: None,
                    });
                    pen += g.advance * hs;
                }
            }
        }
        let gap = MARKER_GAP_EM * st.size_pt * env.k;
        // Right to left: set so, or (Auto) the line's first character in logical order is.
        let first = out.clusters.iter().rev().take_while(|c| c.line + 1 == out.lines.len()).min_by_key(|c| c.range.start);
        let rtl = match self.ps.direction {
            TextDirection::Rtl => true,
            TextDirection::Ltr => false,
            TextDirection::Auto => first.is_some_and(|c| c.rtl),
        };
        let mut x0 = if rtl { line.x1 + gap } else { line.x0 - gap - pen };
        if env.whole_px.advances {
            x0 = x0.round();
        }
        for mut g in glyphs {
            g.x += x0;
            if env.whole_px.advances {
                g.x = g.x.round();
            }
            out.glyphs.push(g);
            out.glyph_ranges.push(self.start..self.start);
        }
    }
}

#[cfg(test)]
mod tests {
    use photocraft_doc::text::{ListKind, ListStyle, ParagraphStyle};

    use super::{marker_text, to_alpha, to_roman};

    fn item(kind: ListKind, marker: &str, level: u8) -> ParagraphStyle {
        ParagraphStyle { list: Some(ListStyle { marker: marker.into(), level, ..ListStyle::new(kind) }), ..Default::default() }
    }

    fn markers(paras: &[ParagraphStyle]) -> Vec<Option<String>> {
        (0..paras.len()).map(|i| marker_text(paras, i)).collect()
    }

    fn some(v: &[&str]) -> Vec<Option<String>> {
        v.iter().map(|s| if s.is_empty() { None } else { Some(s.to_string()) }).collect()
    }

    #[test]
    fn numbers_count_per_level_and_a_shallower_item_restarts_the_deeper_count() {
        let n = |level| item(ListKind::Number, "decimal", level);
        let a = |level| item(ListKind::Number, "lowerAlpha", level);
        // 1, 2, (level 1: a, b), 3, (level 1: a again)
        let paras = [n(0), n(0), a(1), a(1), n(0), a(1)];
        assert_eq!(markers(&paras), some(&["1.", "2.", "a.", "b.", "3.", "a."]));
        // A paragraph that is not a numbered item ends the list: the next one starts again.
        let paras = [n(0), n(0), ParagraphStyle::default(), n(0), item(ListKind::Bullet, "\u{2022}", 0), n(0)];
        assert_eq!(markers(&paras), some(&["1.", "2.", "", "1.", "\u{2022}", "1."]));
    }

    #[test]
    fn the_first_items_start_sets_the_numbers() {
        let mut first = item(ListKind::Number, "decimal", 0);
        if let Some(l) = first.list.as_mut() {
            l.start = 5;
        }
        // A later item's start does not renumber the list (only the first one's counts).
        let mut later = item(ListKind::Number, "decimal", 0);
        if let Some(l) = later.list.as_mut() {
            l.start = 40;
        }
        assert_eq!(markers(&[first, item(ListKind::Number, "decimal", 0), later]), some(&["5.", "6.", "7."]));
    }

    #[test]
    fn roman_and_alpha_labels() {
        assert_eq!(to_roman(4), "iv");
        assert_eq!(to_roman(1994), "mcmxciv");
        assert_eq!(to_roman(0), "0");
        assert_eq!(to_alpha(1), "a");
        assert_eq!(to_alpha(26), "z");
        assert_eq!(to_alpha(27), "aa", "JS toAlpha, not craft-text's \"AA\"");
        assert_eq!(to_alpha(703), "aaa");
        let roman = |style: &str| {
            let mut p = item(ListKind::Number, style, 0);
            if let Some(l) = p.list.as_mut() {
                l.start = 4;
            }
            marker_text(&[p], 0)
        };
        assert_eq!(roman("lowerRoman").as_deref(), Some("iv."));
        assert_eq!(roman("upperRoman").as_deref(), Some("IV."));
        assert_eq!(roman("upperAlpha").as_deref(), Some("D."));
        assert_eq!(roman("decimal").as_deref(), Some("4."));
        assert_eq!(roman("bogus").as_deref(), Some("4."), "an unknown style numbers in decimal");
    }

    #[test]
    fn default_bullets_follow_the_level_and_a_chosen_bullet_stays() {
        let b = |marker: &str, level| item(ListKind::Bullet, marker, level);
        assert_eq!(markers(&[b("\u{2022}", 0), b("\u{2022}", 1), b("\u{2022}", 2), b("\u{2022}", 3)]), some(&["\u{2022}", "\u{25E6}", "\u{25AA}", "\u{2022}"]));
        assert_eq!(markers(&[b("\u{2605}", 0), b("\u{2605}", 2)]), some(&["\u{2605}", "\u{2605}"]));
        // Empty, too long or a numbering style: the level's bullet.
        assert_eq!(markers(&[b("", 1), b("abc", 0), b("decimal", 2)]), some(&["\u{25E6}", "\u{2022}", "\u{25AA}"]));
    }

    /// Review BT: a start a file holds past the commands' 9999 (a hand-edited or damaged
    /// document) numbers from 9999, not from billions (a Roman numeral of millions of letters).
    #[test]
    fn a_start_out_of_range_numbers_from_the_largest_start() {
        let mut p = item(ListKind::Number, "upperRoman", 0);
        if let Some(l) = p.list.as_mut() {
            l.start = u32::MAX;
        }
        let m = marker_text(&[p.clone(), item(ListKind::Number, "upperRoman", 0)], 1).unwrap_or_default();
        assert_eq!(m, format!("{}.", to_roman(10_000).to_uppercase()));
        assert!(m.len() < 20, "{m}");
    }

    #[test]
    fn a_bulleted_item_between_numbered_ones_ends_the_count() {
        // JS listNumber stops at any paragraph that is not a numbered item, even a deeper bullet.
        let n = || item(ListKind::Number, "decimal", 0);
        assert_eq!(markers(&[n(), item(ListKind::Bullet, "\u{2022}", 1), n()]), some(&["1.", "\u{25E6}", "1."]));
    }
}

#[cfg(test)]
#[path = "lists_tests.rs"]
mod layout_tests;
