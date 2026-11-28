//! Pigment (PORTS-B B5, row 14): list markers in the layout (Inter, 72 dpi, so a point is a pixel).

use photocraft_doc::TextLayer;
use photocraft_doc::text::{CharStyle, ListKind, ListStyle, ParagraphRun, ParagraphStyle, TextDirection, TextRun, TextShape};

use crate::{TextEngine, TextLayout};

fn inter(size_pt: f32) -> CharStyle {
    CharStyle { font_family: "Inter".into(), size_pt, ..Default::default() }
}

/// Box text whose paragraphs (`\n`-separated) take `styles` in order.
fn boxed(text: &str, styles: &[ParagraphStyle]) -> TextLayer {
    let mut paragraphs = Vec::new();
    let pieces: Vec<&str> = text.split_inclusive('\n').collect();
    for (piece, st) in pieces.iter().zip(styles) {
        paragraphs.push(ParagraphRun { len: piece.len(), style: st.clone() });
    }
    TextLayer {
        text: text.into(),
        font_family: "Inter".into(),
        size_pt: 12.0,
        shape: TextShape::Box { x: 10.0, y: 0.0, width: 200.0, height: 500.0 },
        runs: vec![TextRun { len: text.len(), style: inter(12.0) }],
        paragraphs,
        ..Default::default()
    }
}

fn listed(kind: ListKind, indent: f32) -> ParagraphStyle {
    ParagraphStyle { start_indent_pt: indent, list: Some(ListStyle::new(kind)), ..Default::default() }
}

/// The glyphs that stand for no text (markers and drawn hyphens), with the offset they sit at.
fn textless(l: &TextLayout) -> Vec<(f32, f32, usize)> {
    l.glyphs.iter().zip(&l.glyph_ranges).filter(|(_, r)| r.is_empty()).map(|(g, r)| (g.x, g.y, r.start)).collect()
}

#[test]
fn a_bullet_sits_left_of_the_first_line_inside_the_indent() {
    let mut e = TextEngine::new();
    let t = boxed("Apples and pears and plums and cherries and more fruit than fits one line", &[listed(ListKind::Bullet, 18.0)]);
    let l = e.layout(&t, 72.0);
    assert!(l.lines.len() >= 2);
    let marks = textless(&l);
    assert_eq!(marks.len(), 1, "one bullet glyph, on the first line only: {marks:?}");
    let (x, y, at) = marks[0];
    assert_eq!(at, 0);
    assert_eq!(y, l.lines[0].baseline);
    // Inside the indent: right of the box's left edge, its end 0.25 em (3 px) before the text.
    assert!(x >= 10.0 && x < l.lines[0].x0 - 3.0, "x {x}, line {:?}", l.lines[0]);
    assert!((l.lines[0].x0 - 28.0).abs() < 0.01);
    // The bullet's advance ends 3 px before the line.
    let face = &l.faces[l.glyphs.iter().zip(&l.glyph_ranges).find(|(_, r)| r.is_empty()).map(|(g, _)| g.face as usize).unwrap_or(0)];
    assert!(face.size_px > 11.9 && face.size_px < 12.1);
}

#[test]
fn markers_change_no_caret_cluster_or_hit_test() {
    let mut e = TextEngine::new();
    let text = "First item\nSecond item\nThird item";
    let plain = ParagraphStyle { start_indent_pt: 24.0, ..Default::default() };
    let a = e.layout(&boxed(text, &[plain.clone(), plain.clone(), plain]), 72.0);
    let numbered = listed(ListKind::Number, 24.0);
    let b = e.layout(&boxed(text, &[numbered.clone(), numbered.clone(), numbered]), 72.0);
    assert_eq!(a.clusters, b.clusters);
    assert_eq!(a.lines, b.lines);
    for (x, y) in [(12.0, 8.0), (20.0, 22.0), (14.0, 36.0), (60.0, 22.0)] {
        assert_eq!(a.hit_test(x, y), b.hit_test(x, y), "at {x},{y}");
        // Clicking on a marker puts the caret at its paragraph's start, as on the empty indent.
    }
    // "1." "2." "3.": two glyphs each, at each paragraph's start, on its first baseline.
    let marks = textless(&b);
    assert_eq!(marks.len(), 6, "{marks:?}");
    let starts = [0usize, 11, 23];
    for (i, pair) in marks.chunks(2).enumerate() {
        assert!(pair.iter().all(|m| m.2 == starts[i] && m.1 == b.lines[i].baseline && m.0 < b.lines[i].x0), "{pair:?}");
    }
    assert_eq!(b.glyphs.len(), a.glyphs.len() + 6);
}

#[test]
fn a_right_to_left_paragraph_takes_its_marker_on_the_right() {
    let mut e = TextEngine::new();
    let st = ParagraphStyle { end_indent_pt: 24.0, direction: TextDirection::Rtl, list: Some(ListStyle::new(ListKind::Bullet)), ..Default::default() };
    let plain = ParagraphStyle { list: None, ..st.clone() };
    let l = e.layout(&boxed("abc def", &[st]), 72.0);
    let before = e.layout(&boxed("abc def", &[plain]), 72.0);
    // The bullet is the one glyph more (the direction mark is a text-less glyph too).
    assert_eq!(l.glyphs.len(), before.glyphs.len() + 1);
    let bullet = l.glyphs.last().map(|g| g.x).unwrap_or_default();
    assert!(bullet > l.lines[0].x1 && bullet < 210.0, "{bullet} {:?}", l.lines[0]);
}

#[test]
fn fractional_widths_off_puts_the_marker_on_whole_pixels() {
    let mut e = TextEngine::new();
    let mut t = boxed("Item", &[listed(ListKind::Number, 17.3)]);
    t.fractional_widths = false;
    let l = e.layout(&t, 72.0);
    let marks = textless(&l);
    assert_eq!(marks.len(), 2);
    assert!(marks.iter().all(|m| m.0 == m.0.round()), "{marks:?}");
}

#[test]
fn paragraphs_without_lists_lay_out_as_before() {
    let mut e = TextEngine::new();
    let l = e.layout(&boxed("One\nTwo", &[ParagraphStyle::default(), ParagraphStyle::default()]), 72.0);
    assert!(textless(&l).is_empty());
}
