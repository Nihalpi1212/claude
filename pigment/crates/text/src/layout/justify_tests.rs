//! Pigment (B4): setting composed lines. `set_line` on fixed numbers (the JavaScript Pigment's
//! `setLine` cases), the breaker's tiers and hanging marks on fixed advances, and the layout of
//! box text (Inter at 72 dpi, so a point is a pixel).

use photocraft_doc::TextLayer;
use photocraft_doc::text::{CharStyle, Justification, ParagraphRun, ParagraphStyle, SingleWord, TextAlign, TextRun, TextShape};

use super::super::compose::{Before, Setting, Unit, UnitKind, compose_units, hang_fraction, set_befores};
use super::{LineAdjust, LineFacts, Spacing, set_line};
use crate::{TextEngine, TextLayout};

fn spacing(word: [f64; 3], letter: [f64; 3], glyph: [f64; 3]) -> Spacing {
    Spacing { word, letter, glyph, single_word: SingleWord::Justify }
}

const DEFAULT_WORD: [f64; 3] = [0.8, 1.0, 1.33];

/// 100 px of content with 4 spaces of 5 px and 20 gaps; a space is 5 px.
fn facts(measure: f64) -> LineFacts {
    LineFacts { base: 100.0, hyph: 0.0, spaces: 4, gaps: 20, sw: 5.0, space: 5.0, measure }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn a_justified_line_stretches_its_word_spaces_first() {
    let (adj, shift) = set_line(&spacing(DEFAULT_WORD, [0.0; 3], [1.0; 3]), &facts(106.0), true);
    assert!(close(adj.word_px, 1.5) && close(adj.letter_px, 0.0) && close(adj.glyph_scale, 1.0) && shift == 0.0, "{adj:?}");
    assert!(close(adj.width(100.0, 4, 20), 106.0));
}

#[test]
fn past_the_word_maximum_letter_spacing_then_glyph_scaling_stretch() {
    // Word spaces give 4 × 5 × 0.33 = 6.6 px; letter spacing up to 10 % of a space gives 10 px.
    let (adj, _) = set_line(&spacing(DEFAULT_WORD, [0.0, 0.0, 0.1], [1.0; 3]), &facts(110.0), true);
    assert!(close(adj.word_px, 5.0 * 0.33) && close(adj.letter_px, 3.4 / 20.0) && close(adj.glyph_scale, 1.0), "{adj:?}");
    // With no letter spacing allowed, glyph scaling takes the rest (up to 105 %).
    let (adj, _) = set_line(&spacing(DEFAULT_WORD, [0.0; 3], [1.0, 1.0, 1.05]), &facts(110.0), true);
    assert!(close(adj.letter_px, 0.0) && adj.glyph_scale > 1.0 && adj.glyph_scale <= 1.05, "{adj:?}");
    assert!(close(adj.width(100.0, 4, 20), 110.0), "{}", adj.width(100.0, 4, 20));
    // Beyond every maximum, word spaces take the remainder.
    let (adj, _) = set_line(&spacing(DEFAULT_WORD, [0.0; 3], [1.0; 3]), &facts(130.0), true);
    assert!(close(adj.width(100.0, 4, 20), 130.0) && close(adj.letter_px, 0.0) && close(adj.glyph_scale, 1.0), "{adj:?}");
}

#[test]
fn a_justified_line_closes_up_to_the_minimums_and_no_further() {
    let (adj, _) = set_line(&spacing(DEFAULT_WORD, [0.0; 3], [1.0; 3]), &facts(96.0), true);
    assert!(close(adj.word_px, -1.0), "{adj:?}");
    // More than the minimum allows: the line overflows at 80 %.
    let (adj, _) = set_line(&spacing(DEFAULT_WORD, [0.0; 3], [1.0; 3]), &facts(90.0), true);
    assert!(close(adj.word_px, -1.0) && close(adj.glyph_scale, 1.0), "{adj:?}");
    // Letter spacing and glyph scaling then shrink too.
    let (adj, _) = set_line(&spacing(DEFAULT_WORD, [-0.05, 0.0, 0.0], [0.97, 1.0, 1.0]), &facts(90.0), true);
    assert!(close(adj.word_px, -1.0) && close(adj.letter_px, -0.25) && adj.glyph_scale < 1.0 && adj.glyph_scale >= 0.97, "{adj:?}");
}

#[test]
fn ragged_lines_take_the_desired_spacing_and_the_identity_changes_nothing() {
    let (adj, shift) = set_line(&spacing([0.8, 1.2, 1.33], [0.0, 0.1, 0.2], [1.0, 1.1, 1.2]), &facts(200.0), false);
    assert!(close(adj.word_px, 1.0) && close(adj.letter_px, 0.5) && close(adj.glyph_scale, 1.1) && shift == 0.0, "{adj:?}");
    let (adj, _) = set_line(&spacing(DEFAULT_WORD, [0.0; 3], [1.0; 3]), &facts(200.0), false);
    assert_eq!(adj, LineAdjust::NONE);
}

#[test]
fn single_word_justification_aligns_or_spreads_a_lone_word() {
    let one = LineFacts { spaces: 0, sw: 5.0, ..facts(120.0) };
    let with = |single_word| set_line(&Spacing { single_word, ..spacing(DEFAULT_WORD, [0.0; 3], [1.0; 3]) }, &one, true);
    assert_eq!(with(SingleWord::Left), (LineAdjust::NONE, 0.0));
    assert_eq!(with(SingleWord::Center), (LineAdjust::NONE, 10.0));
    assert_eq!(with(SingleWord::Right), (LineAdjust::NONE, 20.0));
    // Full Justify: its letters spread to both edges.
    let (adj, shift) = with(SingleWord::Justify);
    assert!(close(adj.width(100.0, 0, 20), 120.0) && shift == 0.0, "{adj:?}");
}

#[test]
fn hang_fractions_are_photoshops() {
    for c in ['.', ',', '\'', '"', '\u{201C}', '\u{201D}', '\u{AB}', '-', '\u{2010}', '\u{AD}'] {
        assert_eq!(hang_fraction(c), 1.0, "{c:?}");
    }
    for c in [':', ';', '\u{2013}', '\u{2014}', '\u{2026}'] {
        assert_eq!(hang_fraction(c), 0.5, "{c:?}");
    }
    assert_eq!(hang_fraction('a'), 0.0);
}

// ---- the breaker (fixed advances: a character 10 px, a space 5 px) ----

fn units(text: &str, width: f64, hanging: bool) -> Vec<Unit> {
    let mut us: Vec<Unit> = text
        .char_indices()
        .map(|(i, ch)| {
            let kind = if ch == ' ' { UnitKind::Space } else { UnitKind::Box };
            let w = if ch == ' ' { 5.0 } else { 10.0 };
            Unit { range: i..i + ch.len_utf8(), width: w, kind, before: Before::None, hang: if hanging { hang_fraction(ch) } else { 0.0 } }
        })
        .collect();
    let opps: Vec<usize> =
        craft::text::segment::line_breaks(text, &craft::text::segment::Options::default()).into_iter().filter(|b| !b.mandatory).map(|b| b.offset).collect();
    set_befores(text, &mut us, &opps, &[], &|_| false, &|_| 10.0, width);
    us
}

fn setting(justified: bool, hanging: bool) -> Setting {
    Setting {
        every_line: true,
        justified,
        hyphen_limit: 0,
        zone: 0.0,
        word: DEFAULT_WORD,
        shrink: justified,
        letter: [0.0; 3],
        glyph: [1.0; 3],
        space: 5.0,
        hanging,
    }
}

fn lines(text: &str, width: f64, s: &Setting) -> Vec<String> {
    let us = units(text, width, s.hanging);
    let breaks = compose_units(&us, s, &|_| width, 0);
    let mut out = Vec::new();
    let mut a = 0;
    for b in breaks {
        let from = us.get(a).map_or(text.len(), |u| u.range.start);
        let to = us.get(b.next).map_or(text.len(), |u| u.range.start);
        out.push(text[from..to].trim_end().to_string());
        a = b.next;
    }
    out
}

#[test]
fn a_hanging_period_lets_a_line_hold_its_word() {
    // "aaaa." is 50 px in a 40 px measure: it fits only with the period in the margin.
    assert_eq!(lines("aaaa. bbb", 40.0, &setting(false, true)), ["aaaa.", "bbb"]);
    assert_ne!(lines("aaaa. bbb", 40.0, &setting(false, false))[0], "aaaa.");
}

#[test]
fn justified_word_spaces_close_up_so_a_line_holds_one_more_word() {
    // 3 × 30 + 2 × 5 = 100 px in 98: the two spaces may give 2 × 1 px.
    assert_eq!(lines("aaa bbb ccc", 98.0, &setting(true, false)), ["aaa bbb ccc"]);
    assert_eq!(lines("aaa bbb ccc", 98.0, &setting(false, false)), ["aaa bbb", "ccc"]);
}

#[test]
fn desired_letter_spacing_widens_the_measured_line() {
    // 10 % of a 5 px space between units: "aaa bbb" (65 px) has 6 gaps, 3 px more (68 px).
    let s = Setting { letter: [0.0, 0.1, 0.1], justified: false, shrink: false, ..setting(false, false) };
    assert_eq!(lines("aaa bbb ccc", 67.0, &s), ["aaa", "bbb", "ccc"]);
    assert_eq!(lines("aaa bbb ccc", 68.5, &s)[0], "aaa bbb");
}

// ---- the layout ----

fn inter(size_pt: f32) -> CharStyle {
    CharStyle { font_family: "Inter".into(), size_pt, ..Default::default() }
}

fn boxed(text: &str, width: f32, ps: ParagraphStyle) -> TextLayer {
    TextLayer {
        text: text.into(),
        font_family: "Inter".into(),
        size_pt: 12.0,
        shape: TextShape::Box { x: 0.0, y: 0.0, width, height: 5000.0 },
        runs: vec![TextRun { len: text.len(), style: inter(12.0) }],
        paragraphs: vec![ParagraphRun { len: text.len(), style: ps }],
        ..Default::default()
    }
}

fn hanging(align: TextAlign) -> ParagraphStyle {
    ParagraphStyle { align, hanging_punctuation: true, ..Default::default() }
}

/// The content clusters of line `i` (its trailing spaces left out), in order.
fn content<'a>(t: &TextLayer, l: &'a TextLayout, i: usize) -> Vec<&'a crate::ClusterInfo> {
    let end = t.text[l.lines[i].range.clone()].trim_end().len() + l.lines[i].range.start;
    l.clusters.iter().filter(|c| c.line == i && c.range.start < end).collect()
}

fn end_of(t: &TextLayer, l: &TextLayout, i: usize) -> f32 {
    content(t, l, i).last().map_or(0.0, |c| c.x + c.advance)
}

const PUNCTUATED: &str = "One, two, three. Four, five, six. Seven, eight, nine. Ten, eleven, twelve. Thirteen, fourteen, fifteen. \
Sixteen, seventeen, eighteen. Nineteen, twenty, twenty-one. Twenty-two, twenty-three, twenty-four.";

#[test]
fn an_opening_quote_hangs_into_the_left_margin() {
    let mut e = TextEngine::new();
    let text = "\u{201C}Quoted words wrap here and the line goes on to wrap again";
    let l = e.layout(&boxed(text, 150.0, hanging(TextAlign::Left)), 72.0);
    let q = l.clusters[0].clone();
    assert!(q.x < 0.0 && (q.x + q.advance).abs() < 0.05, "the quote ends at the box edge: {q:?}");
    assert!(l.glyphs[0].x < -q.advance * 0.8, "{:?}", l.glyphs[0]);
    // Off, the quote starts at the edge.
    let off = e.layout(&boxed(text, 150.0, ParagraphStyle { align: TextAlign::Left, ..Default::default() }), 72.0);
    assert!(off.clusters[0].x.abs() < 0.05, "{:?}", off.clusters[0]);
    // Right-aligned lines hang their closing marks: point text has no margins.
    let mut point = boxed(text, 150.0, hanging(TextAlign::Left));
    point.shape = TextShape::Point;
    assert!(e.layout(&point, 72.0).clusters[0].x.abs() < 0.05);
}

#[test]
fn justified_lines_end_flush_with_a_period_or_comma_hanging_past_the_edge() {
    let mut e = TextEngine::new();
    let t = boxed(PUNCTUATED, 150.0, hanging(TextAlign::JustifyLeft));
    let l = e.layout(&t, 72.0);
    assert!(l.lines.len() > 4);
    let mut hung = 0;
    for i in 0..l.lines.len() - 1 {
        let c = content(&t, &l, i);
        let last = c[c.len() - 1];
        let mark = &t.text[last.range.clone()];
        let f = mark.chars().next().map_or(0.0, hang_fraction) as f32;
        // A period, comma or hyphen is wholly past the edge; the letters before it end flush.
        assert!((last.x + last.advance * (1.0 - f) - 150.0).abs() < 0.1, "line {i} ends at {} ({mark:?})", last.x + last.advance);
        if f == 1.0 {
            hung += 1;
        }
    }
    assert!(hung > 0, "some line ends with a mark: {:?}", l.lines.iter().map(|li| &t.text[li.range.clone()]).collect::<Vec<_>>());
}

#[test]
fn an_em_dash_hangs_by_half() {
    let mut e = TextEngine::new();
    let text =
        "alpha\u{2014} beta\u{2014} gamma\u{2014} delta\u{2014} epsilon\u{2014} zeta\u{2014} eta\u{2014} theta\u{2014} iota\u{2014} kappa\u{2014} lambda";
    let t = boxed(text, 120.0, hanging(TextAlign::JustifyLeft));
    let l = e.layout(&t, 72.0);
    let mut seen = 0;
    for i in 0..l.lines.len() - 1 {
        let c = content(&t, &l, i);
        let last = c[c.len() - 1];
        if &t.text[last.range.clone()] == "\u{2014}" {
            seen += 1;
            assert!((last.x + last.advance / 2.0 - 120.0).abs() < 0.1, "line {i}: {last:?}");
        }
    }
    assert!(seen > 0);
}

#[test]
fn a_hyphen_at_a_hyphenated_break_hangs_wholly() {
    let mut e = TextEngine::new();
    // Letter spacing may stretch too, so the hyphenated lines can be set.
    let j = Justification { letter: [0.0, 0.0, 20.0], ..Default::default() };
    let ps = ParagraphStyle { hyphenate: true, justification: j, ..hanging(TextAlign::JustifyLeft) };
    let t = boxed(LONG, 150.0, ps);
    let l = e.layout(&t, 72.0);
    let mut seen = 0;
    for i in 0..l.lines.len() - 1 {
        let Some((hy, _)) = l.glyphs.iter().zip(&l.glyph_ranges).find(|(g, r)| r.is_empty() && (g.y - l.lines[i].baseline).abs() < 1e-3) else { continue };
        seen += 1;
        let end = end_of(&t, &l, i);
        assert!((end - 150.0).abs() < 0.1 && (hy.x - end).abs() < 1e-3, "line {i}: letters flush ({end}), the hyphen past the edge ({})", hy.x);
    }
    assert!(seen > 0, "some line is hyphenated");
}

/// The natural advance of a space in Inter 12 pt.
fn natural_space(e: &mut TextEngine) -> f32 {
    let mut t = boxed("a b", 1000.0, ParagraphStyle::default());
    t.shape = TextShape::Point;
    let l = e.layout(&t, 72.0);
    l.clusters.iter().find(|c| &t.text[c.range.clone()] == " ").map_or(0.0, |c| c.advance)
}

const SHORT_WORDS: &str = "a an at as be by do go he if in is it me my no of on or so to up we us am ox ax";

const LONG: &str = "Typography is the art and technique of arranging type to make written language legible, readable and appealing when displayed. \
The arrangement of type involves selecting typefaces, point sizes, line lengths, line spacing and letter spacing, and adjusting the space between pairs of letters. \
Characteristically, internationalization and standardization demand extraordinarily comprehensive considerations.";

const PROSE: &str = "The quick brown fox jumps over the lazy dog while a small bird sings in the tall tree and \
the farmer walks his old horse down the long dusty road toward the quiet village at the end of the day.";

#[test]
fn justified_word_spaces_stay_between_the_minimum_and_maximum() {
    let mut e = TextEngine::new();
    let sp = natural_space(&mut e);
    assert!(sp > 0.0);
    // Short words in a wide box: every line has enough spaces to be set within the limits.
    let words: Vec<&str> = SHORT_WORDS.split(' ').collect();
    let text = (0..140).map(|i| words[i % words.len()]).collect::<Vec<_>>().join(" ");
    let t = boxed(&text, 400.0, ParagraphStyle { align: TextAlign::JustifyLeft, ..Default::default() });
    let l = e.layout(&t, 72.0);
    assert!(l.lines.len() >= 3);
    let mut ratios = Vec::new();
    for i in 0..l.lines.len() - 1 {
        assert!((end_of(&t, &l, i) - 400.0).abs() < 0.1, "line {i} flush");
        for c in content(&t, &l, i).iter().filter(|c| &t.text[c.range.clone()] == " ") {
            ratios.push(c.advance / sp);
        }
    }
    assert!(ratios.iter().all(|&r| (0.8 - 1e-3..=1.33 + 1e-3).contains(&r)), "{ratios:?}");
    assert!(ratios.iter().any(|&r| (r - 1.0).abs() > 0.01), "some line is spaced off its natural width");
    // The last line keeps natural spaces.
    let last = l.lines.len() - 1;
    assert!(content(&t, &l, last).iter().filter(|c| &t.text[c.range.clone()] == " ").all(|c| (c.advance - sp).abs() < 1e-3));
}

#[test]
fn default_letter_and_glyph_settings_leave_letters_unchanged() {
    let mut e = TextEngine::new();
    let just = boxed(PROSE, 160.0, ParagraphStyle { align: TextAlign::JustifyLeft, ..Default::default() });
    let rag = boxed(PROSE, 160.0, ParagraphStyle::default());
    let (lj, lr) = (e.layout(&just, 72.0), e.layout(&rag, 72.0));
    assert!(lj.faces.iter().all(|f| f.x_scale == 1.0), "Glyph Scaling 100/100/100: no scaling");
    for c in lj.clusters.iter().filter(|c| &just.text[c.range.clone()] != " ") {
        let r = lr.clusters.iter().find(|r| r.range == c.range).expect("same cluster");
        assert!((c.advance - r.advance).abs() < 1e-3, "Letter Spacing 0/0/0: {c:?} {r:?}");
    }
}

#[test]
fn glyph_scaling_scales_outlines_and_keeps_lines_flush() {
    let mut e = TextEngine::new();
    let j = Justification { word: [100.0, 100.0, 100.0], glyph: [90.0, 100.0, 120.0], ..Default::default() };
    let t = boxed(PROSE, 160.0, ParagraphStyle { align: TextAlign::JustifyLeft, justification: j, ..Default::default() });
    let l = e.layout(&t, 72.0);
    let scaled: Vec<f32> = l.faces.iter().map(|f| f.x_scale).filter(|&s| s != 1.0).collect();
    assert!(!scaled.is_empty() && scaled.iter().all(|s| (0.9 - 1e-4..=1.2 + 1e-4).contains(s)), "{scaled:?}");
    for i in 0..l.lines.len() - 1 {
        let end = end_of(&t, &l, i);
        // Lines a glyph scale of 90..120 % cannot fill overflow or fall short; the rest end flush.
        if l.faces.iter().any(|f| f.x_scale > 1.0 + 1e-4 && f.x_scale < 1.2 - 1e-4) {
            assert!(end > 100.0, "line {i}: {end}");
        }
    }
    // The outlines are drawn scaled: a glyph on a scaled line is wider than the same glyph at 100 %.
    let plain =
        boxed(PROSE, 160.0, ParagraphStyle { align: TextAlign::JustifyLeft, justification: Justification { glyph: [100.0; 3], ..j }, ..Default::default() });
    let lp = e.layout(&plain, 72.0);
    assert!(lp.faces.iter().all(|f| f.x_scale == 1.0));
    let span = |l: &TextLayout, i: usize| {
        let o = crate::render::glyph_outlines(l, &photocraft_geom::Affine::IDENTITY, None);
        let xs: Vec<f64> = o
            .iter()
            .filter(|g| g.glyph_index == i)
            .flat_map(|g| g.elements.iter())
            .flat_map(|el| match el {
                crate::render::PathEl::MoveTo(p) | crate::render::PathEl::LineTo(p) => vec![p[0]],
                crate::render::PathEl::QuadTo(a, p) => vec![a[0], p[0]],
                crate::render::PathEl::CurveTo(a, b, p) => vec![a[0], b[0], p[0]],
                crate::render::PathEl::Close => vec![],
            })
            .collect();
        xs.iter().copied().fold(f64::MIN, f64::max) - xs.iter().copied().fold(f64::MAX, f64::min)
    };
    let (gi, g) = l
        .glyphs
        .iter()
        .enumerate()
        .find(|(_, g)| (l.faces[g.face as usize].x_scale - 1.0).abs() > 0.01 && g.id == lp.glyphs[0].id)
        .expect("a scaled glyph like the first");
    let s = f64::from(l.faces[g.face as usize].x_scale);
    let ratio = span(&l, gi) / span(&lp, 0);
    assert!((ratio - s).abs() < 1e-3, "outline {ratio} for scale {s}");
}

#[test]
fn a_lone_word_centres_with_single_word_justification_center() {
    let mut e = TextEngine::new();
    let j = Justification { single_word: SingleWord::Center, ..Default::default() };
    let t = boxed("Typography", 150.0, ParagraphStyle { align: TextAlign::JustifyAll, justification: j, ..Default::default() });
    let l = e.layout(&t, 72.0);
    let (x0, x1) = (l.clusters[0].x, end_of(&t, &l, 0));
    assert!(x0 > 10.0 && ((x0 - 0.0) - (150.0 - x1)).abs() < 0.1, "{x0} {x1}");
    // Full Justify spreads its letters to both edges.
    let t = boxed("Typography", 150.0, ParagraphStyle { align: TextAlign::JustifyAll, ..Default::default() });
    let l = e.layout(&t, 72.0);
    assert!(l.clusters[0].x.abs() < 0.05 && (end_of(&t, &l, 0) - 150.0).abs() < 0.1);
}

#[test]
fn ragged_text_takes_the_desired_word_spacing() {
    let mut e = TextEngine::new();
    let sp = natural_space(&mut e);
    let j = Justification { word: [80.0, 120.0, 133.0], ..Default::default() };
    for align in [TextAlign::Left, TextAlign::Center, TextAlign::Right] {
        let t = boxed(PROSE, 160.0, ParagraphStyle { align, justification: j, ..Default::default() });
        let l = e.layout(&t, 72.0);
        for i in 0..l.lines.len() {
            for c in content(&t, &l, i).iter().filter(|c| &t.text[c.range.clone()] == " ") {
                assert!((c.advance - sp * 1.2).abs() < 1e-3, "{align:?}: {c:?}");
            }
            let (x0, x1) = (content(&t, &l, i)[0].x, end_of(&t, &l, i));
            assert!(x0 >= -0.05 && x1 <= 160.05, "{align:?} line {i}: {x0}..{x1}");
            match align {
                TextAlign::Left => assert!(x0.abs() < 0.05),
                TextAlign::Right => assert!((x1 - 160.0).abs() < 0.1, "{x1}"),
                _ => assert!((x0 - (160.0 - x1)).abs() < 0.1, "{x0} {x1}"),
            }
        }
    }
}

#[test]
fn carets_lines_and_underlines_follow_the_justified_line() {
    let mut e = TextEngine::new();
    let mut t = boxed(PROSE, 160.0, ParagraphStyle { align: TextAlign::JustifyLeft, ..Default::default() });
    t.runs[0].style.underline = true;
    let l = e.layout(&t, 72.0);
    for (i, li) in l.lines.iter().enumerate().take(l.lines.len() - 1) {
        assert!((li.x1 - 160.0).abs() < 0.1, "LineInfo.x1 is the justified extent: {li:?}");
        let under = l.decorations.iter().filter(|d| (d.y0 - li.baseline).abs() < 10.0).map(|d| d.x1).fold(f32::MIN, f32::max);
        assert!(under >= 159.9, "line {i} underline ends at {under}");
        let c = content(&t, &l, i);
        assert!(c.windows(2).all(|w| (w[0].x + w[0].advance - w[1].x).abs() < 1e-3), "clusters abut on line {i}");
    }
}

#[test]
fn a_justified_first_line_keeps_its_indent_and_ends_flush() {
    let mut e = TextEngine::new();
    let ps = ParagraphStyle {
        align: TextAlign::JustifyLeft,
        first_line_indent_pt: 20.0,
        start_indent_pt: 5.0,
        end_indent_pt: 7.0,
        hyphenate: true,
        ..Default::default()
    };
    let t = boxed(LONG, 200.0, ps);
    let l = e.layout(&t, 72.0);
    assert!((content(&t, &l, 0)[0].x - 25.0).abs() < 0.05, "{:?}", content(&t, &l, 0)[0]);
    assert!((content(&t, &l, 1)[0].x - 5.0).abs() < 0.05);
    for i in 0..l.lines.len() - 1 {
        let hyphen = l.glyphs.iter().zip(&l.glyph_ranges).find(|(g, r)| r.is_empty() && (g.y - l.lines[i].baseline).abs() < 1e-3).map(|(g, _)| g.x);
        let end = end_of(&t, &l, i);
        match hyphen {
            Some(x) => assert!((x - end).abs() < 1e-3 && end < 193.0, "line {i}"),
            None => assert!((end - 193.0).abs() < 0.1, "line {i} ends at {end}"),
        }
    }
}

/// Review BT: a document can hold any Justification and Hyphenation numbers (a hand-edited or
/// damaged `.pigment`; the commands and the PSD reader keep them in range). Laying such text out
/// must neither panic nor place anything at a non-finite position.
#[test]
fn settings_out_of_every_range_lay_out_finite() {
    let mut e = TextEngine::new();
    let huge = f32::MAX;
    for (word, letter, glyph) in [
        ([-huge, 0.0, huge], [-huge, 0.0, huge], [0.0, 100.0, huge]),
        ([huge, huge, huge], [huge, -huge, huge], [huge, huge, huge]),
        ([-huge, -huge, -huge], [-huge, -huge, -huge], [-huge, -huge, -huge]),
        ([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
    ] {
        for align in [TextAlign::JustifyLeft, TextAlign::Left, TextAlign::JustifyAll] {
            let mut ps = ParagraphStyle { align, hyphenate: true, hanging_punctuation: true, ..Default::default() };
            ps.justification = Justification { word, letter, glyph, single_word: SingleWord::Center };
            ps.hyphenation.zone_pt = -huge;
            ps.hyphenation.words_longer_than = 0;
            ps.hyphenation.after_first = 0;
            ps.hyphenation.before_last = 0;
            let t = boxed(LONG, 150.0, ps);
            let l = e.layout(&t, 72.0);
            assert!(!l.lines.is_empty());
            assert!(l.glyphs.iter().all(|g| g.x.is_finite() && g.y.is_finite()), "{word:?} {letter:?} {glyph:?} {align:?}");
            assert!(l.clusters.iter().all(|c| c.x.is_finite() && c.advance.is_finite()), "{word:?} {letter:?} {glyph:?} {align:?}");
            assert!(l.faces.iter().all(|f| f.x_scale.is_finite() && f.x_scale > 0.0), "{word:?} {letter:?} {glyph:?} {align:?}");
        }
    }
}
