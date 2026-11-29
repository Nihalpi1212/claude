//! Pigment (PORTS-B B4): setting a composed line. Justification (word spacing, then letter
//! spacing, then glyph scaling, between the Justification dialog's Minimum and Maximum), the
//! Desired spacing of ragged lines, single-word lines, and Roman Hanging Punctuation.
//!
//! The breaker (`compose.rs`) chose where each line ends from estimated widths; the line as placed
//! is measured again here and set exactly, as the JavaScript Pigment's `setLine` set it from
//! `lineInfo`'s exact widths. Paragraphs set here are aligned Left by parley (`Para::alignment`),
//! so parley's own justification never applies to them; ragged lines keep parley's alignment and
//! move by what their Desired spacing and hanging marks change.

use photocraft_doc::text::{Justification, ParagraphStyle, SingleWord, TextAlign};

use super::compose::{fractions, hang_fraction};
use super::lines::LineFrame;
use super::shaping::Para;
use super::{ClusterInfo, RunBrush, TextLayout};

/// What a composed paragraph's lines are set with, found when it is composed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct LineSet {
    /// The paragraph was composed, and is left to right: its lines are set here.
    pub(super) on: bool,
    /// The paragraph's space width (px): letter spacing is a share of it.
    pub(super) space: f32,
}

/// How a line's spacing changes (JS `justify`): px added after each word space, px added between
/// units, and the horizontal glyph scale of the whole line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct LineAdjust {
    pub(super) word_px: f64,
    pub(super) letter_px: f64,
    pub(super) glyph_scale: f64,
}

impl LineAdjust {
    pub(super) const NONE: LineAdjust = LineAdjust { word_px: 0.0, letter_px: 0.0, glyph_scale: 1.0 };

    fn is_none(&self) -> bool {
        self.word_px.abs() < 1e-9 && self.letter_px.abs() < 1e-9 && (self.glyph_scale - 1.0).abs() < 1e-9
    }

    /// The width of a line of natural width `base` with `spaces` word spaces and `gaps` letter gaps
    /// once adjusted (the hyphen excluded).
    fn width(&self, base: f64, spaces: usize, gaps: usize) -> f64 {
        (base + spaces as f64 * self.word_px + gaps as f64 * self.letter_px) * self.glyph_scale
    }
}

/// The Justification dialog's settings as fractions (JS `spacing`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Spacing {
    pub(super) word: [f64; 3],
    pub(super) letter: [f64; 3],
    pub(super) glyph: [f64; 3],
    pub(super) single_word: SingleWord,
}

impl Spacing {
    pub(super) fn of(ps: &ParagraphStyle) -> Self {
        // In range and in order, as the breaker takes them (`compose::fractions`).
        let (j, d) = (&ps.justification, Justification::default());
        Self {
            word: fractions(j.word, d.word, Justification::WORD),
            letter: fractions(j.letter, d.letter, Justification::LETTER),
            glyph: fractions(j.glyph, d.glyph, Justification::GLYPH),
            single_word: j.single_word,
        }
    }
}

/// What a line holds (JS `lineInfo`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct LineFacts {
    /// Natural width of the line's content (px), its trailing spaces and hyphen excluded.
    pub(super) base: f64,
    /// The drawn hyphen's width (px).
    pub(super) hyph: f64,
    /// Word spaces inside the content.
    pub(super) spaces: usize,
    /// Gaps between its units (units − 1).
    pub(super) gaps: usize,
    /// The line's mean space width (px).
    pub(super) sw: f64,
    /// The paragraph's space width (px).
    pub(super) space: f64,
    /// The width the line fills (px): its measure plus the hanging marks.
    pub(super) measure: f64,
}

/// The JavaScript Pigment's `setLine`: a justified line filled to its measure by word spacing up
/// to its maximum, then letter spacing, then glyph scaling, then word spacing past its maximum
/// (letter spacing when the line has no space), or closed up by word, letter and glyph minimums
/// (beyond them the line overflows); a ragged line at the Desired spacing; a justified line with
/// one word and Single Word Justification Left, Center or Right not stretched. Returns the
/// adjustment and how far a single-word line moves from the line start.
pub(super) fn set_line(sp: &Spacing, f: &LineFacts, justified: bool) -> (LineAdjust, f64) {
    let [w_min, w_des, w_max] = sp.word;
    let [l_min, l_des, l_max] = sp.letter;
    let [g_min, g_des, g_max] = sp.glyph;
    let (s, gaps) = (f.spaces as f64, f.gaps as f64);
    let (sw, space, base) = (f.sw, f.space, f.base);
    let (mut w, mut l, mut g) = (w_des, l_des, g_des);
    let mut shift = 0.0;
    if justified {
        let target = f.measure - f.hyph;
        let width = |w: f64, l: f64, g: f64| (base + s * sw * (w - 1.0) + gaps * space * l) * g;
        if f.spaces == 0 && sp.single_word != SingleWord::Justify {
            let slack = target - width(w, l, g);
            if slack > 0.0 {
                shift = match sp.single_word {
                    SingleWord::Center => slack / 2.0,
                    SingleWord::Right => slack,
                    SingleWord::Left | SingleWord::Justify => 0.0,
                };
            }
        } else {
            let need = target - width(w, l, g);
            if need > 0.0 {
                let mut need = need;
                if f.spaces > 0 && sw > 0.0 {
                    let dw = need.min(s * sw * (w_max - w).max(0.0) * g);
                    w += dw / (s * sw * g);
                    need -= dw;
                }
                if need > 1e-9 && f.gaps > 0 && space > 0.0 {
                    let dl = need.min(gaps * space * (l_max - l).max(0.0) * g);
                    l += dl / (gaps * space * g);
                    need -= dl;
                }
                if need > 1e-9 {
                    let inner = base + s * sw * (w - 1.0) + gaps * space * l;
                    if inner > 0.0 {
                        let g2 = g_max.min(target / inner);
                        if g2 > g {
                            need -= (g2 - g) * inner;
                            g = g2;
                        }
                    }
                }
                if need > 1e-9 {
                    if f.spaces > 0 && sw > 0.0 {
                        w += need / (s * sw * g);
                    } else if f.gaps > 0 && space > 0.0 {
                        l += need / (gaps * space * g);
                    }
                }
            } else if need < 0.0 {
                let mut over = -need;
                if f.spaces > 0 && sw > 0.0 {
                    let dw = over.min(s * sw * (w - w_min).max(0.0) * g);
                    w -= dw / (s * sw * g);
                    over -= dw;
                }
                if over > 1e-9 && f.gaps > 0 && space > 0.0 {
                    let dl = over.min(gaps * space * (l - l_min).max(0.0) * g);
                    l -= dl / (gaps * space * g);
                    over -= dl;
                }
                if over > 1e-9 {
                    let inner = base + s * sw * (w - 1.0) + gaps * space * l;
                    if inner > 0.0 {
                        let g2 = g_min.max(target / inner);
                        if g2 < g {
                            g = g2;
                        }
                    }
                }
            }
        }
    }
    let word_px = if f.spaces > 0 { sw * (w - 1.0) } else { 0.0 };
    let adj = LineAdjust { word_px, letter_px: space * l, glyph_scale: g };
    let finite = adj.word_px.is_finite() && adj.letter_px.is_finite() && adj.glyph_scale.is_finite() && adj.glyph_scale > 0.0;
    if finite { (adj, if shift.is_finite() { shift } else { 0.0 }) } else { (LineAdjust::NONE, 0.0) }
}

/// Where one line's output starts: its first cluster, glyph and decoration.
#[derive(Clone, Copy, Debug)]
pub(super) struct LineStart {
    pub(super) c0: usize,
    pub(super) g0: usize,
    pub(super) d0: usize,
}

/// Sets the line from `at` (its `content` first clusters are its content, `spaces[i]` whether
/// content cluster `i` is a word space; a drawn hyphen `hyph` px wide is its last glyph) with
/// `adj`, about the line start `x_s`, then moves it by `shift`. Clusters, glyphs, decorations and
/// the faces of its glyphs (glyph scaling) follow; the hyphen keeps its width. Returns how far the
/// line's start and its end (hyphen included) moved.
pub(super) fn apply_justification(out: &mut TextLayout, at: LineStart, spaces: &[bool], x_s: f32, adj: &LineAdjust, shift: f64, hyph: f32) -> (f32, f32) {
    let LineStart { c0, g0, d0 } = at;
    let (c0, g0, d0) = (c0.min(out.clusters.len()), g0.min(out.glyphs.len()), d0.min(out.decorations.len()));
    let content = spaces.len().min(out.clusters.len() - c0);
    let g = adj.glyph_scale;
    let xs = f64::from(x_s);
    let map = |x: f32, add: f64| (xs + g * (f64::from(x) - xs + add) + shift) as f32;
    // What is added before and inside each cluster of the line.
    let orig: Vec<(f32, f32)> = out.clusters[c0..].iter().map(|c| (c.x, c.advance)).collect();
    let mut before = Vec::with_capacity(orig.len());
    let mut inside = Vec::with_capacity(orig.len());
    let mut acc = 0.0;
    for i in 0..orig.len() {
        before.push(acc);
        let word = if i < content && spaces.get(i).copied().unwrap_or(false) { adj.word_px } else { 0.0 };
        let letter = if i + 1 < content { adj.letter_px } else { 0.0 };
        let add = word + letter;
        inside.push(add);
        acc += add;
    }
    let content_end = orig[..content].last().map_or(x_s, |&(x, a)| x + a);
    for (i, c) in out.clusters[c0..].iter_mut().enumerate() {
        c.x = map(orig[i].0, before[i]);
        c.advance = (g * (f64::from(orig[i].1) + inside[i])) as f32;
    }
    let cluster_of = |x: f32| orig.iter().rposition(|&(cx, _)| cx <= x + 1e-3);
    // Each glyph moves with its cluster (found by its text, else by its position).
    let ranges: Vec<std::ops::Range<usize>> = out.clusters[c0..].iter().map(|c| c.range.clone()).collect();
    let hyphen_at = (hyph > 0.0 && out.glyphs.len() > g0).then(|| out.glyphs.len() - 1);
    let mut faces: Vec<u32> = Vec::new();
    for gi in g0..out.glyphs.len() {
        let x = out.glyphs[gi].x;
        if Some(gi) == hyphen_at {
            out.glyphs[gi].x = map(content_end, acc) + (x - content_end);
            continue;
        }
        let r = out.glyph_ranges.get(gi).cloned().unwrap_or_default();
        let i = ranges.iter().position(|cr| !r.is_empty() && cr.start <= r.start && r.start < cr.end).or_else(|| cluster_of(x));
        out.glyphs[gi].x = map(x, i.map_or(0.0, |i| before[i]));
        let f = out.glyphs[gi].face;
        if !faces.contains(&f) {
            faces.push(f);
        }
    }
    if (g - 1.0).abs() > 1e-9 {
        for f in faces {
            if let Some(face) = out.faces.get_mut(f as usize) {
                face.x_scale = g as f32;
            }
        }
        // The hyphen keeps its width (JS: the hyphen is unscaled): its own face.
        if let Some(h) = hyphen_at
            && let Some(face) = out.faces.get(out.glyphs[h].face as usize).cloned()
        {
            out.faces.push(super::GlyphFace { x_scale: 1.0, ..face });
            out.glyphs[h].face = (out.faces.len() - 1) as u32;
        }
    }
    // Decorations: their ends move with the clusters they start and end in.
    let new: Vec<(f32, f32)> = out.clusters[c0..].iter().map(|c| (c.x, c.advance)).collect();
    let map_pos = |x: f32| match cluster_of(x) {
        None => map(x, 0.0),
        Some(i) => {
            let (cx, ca) = orig[i];
            if x >= cx + ca - 1e-3 { new[i].0 + new[i].1 + (x - cx - ca) * g as f32 } else { map(x, before[i]) }
        }
    };
    for d in &mut out.decorations[d0..] {
        d.x0 = map_pos(d.x0);
        d.x1 = map_pos(d.x1);
    }
    let old_end = content_end + hyph;
    let new_end = map(content_end, acc) + hyph;
    (shift as f32, new_end - old_end)
}

impl Para<'_> {
    /// Whether this paragraph's composed lines are set here (B4), so parley aligns them Left and
    /// does not justify them.
    pub(super) fn sets_lines(&self) -> bool {
        self.line_set.get().on && self.composes()
    }

    /// Sets a composed line placed from `at` (B4): its justification or Desired spacing, a
    /// single-word line's alignment and its hanging marks. `x_s` is where parley started it and
    /// `hyph` the width of its drawn hyphen. `None` for a paragraph not set here; else how far the
    /// line's start and end moved.
    pub(super) fn justify_composed(
        &self,
        out: &mut TextLayout,
        line: &parley::Line<'_, RunBrush>,
        f: &LineFrame,
        x_s: f32,
        at: LineStart,
        hyph: f32,
    ) -> Option<(f32, f32)> {
        if !self.sets_lines() {
            return None;
        }
        let env = self.env;
        let set = self.line_set.get();
        // The content ends before the line's trailing spaces and forced break.
        let lr = line.text_range();
        let text = self.para_text();
        let mut e = lr.end.min(text.len());
        while e > lr.start {
            match text.get(..e).and_then(|t| t.chars().next_back()) {
                Some(c) if c.is_whitespace() || c.is_control() => e -= c.len_utf8(),
                _ => break,
            }
        }
        let end_off = self.map_offset(e);
        let c0 = at.c0.min(out.clusters.len());
        let content: &[ClusterInfo] = {
            let n = out.clusters[c0..].iter().take_while(|c| c.range.start < end_off && e > self.prefix.len()).count();
            &out.clusters[c0..c0 + n]
        };
        let n = content.len();
        if n == 0 {
            return Some((0.0, 0.0));
        }
        let chars = |c: &ClusterInfo| env.text.get(c.range.clone()).unwrap_or("");
        let spaces: Vec<bool> = content.iter().map(|c| matches!(chars(c), " " | "\u{A0}")).collect();
        let nsp = spaces.iter().filter(|&&s| s).count();
        let space = f64::from(set.space.max(0.0));
        let sw = if nsp > 0 { content.iter().zip(&spaces).filter(|(_, s)| **s).map(|(c, _)| f64::from(c.advance)).sum::<f64>() / nsp as f64 } else { space };
        let content_end = content[n - 1].x + content[n - 1].advance;
        let base = f64::from(content_end - x_s);
        // Roman Hanging Punctuation: a mark at the line's start or end (a drawn hyphen wholly).
        let (mut hang_start, mut hang_end) = (0.0, 0.0);
        if self.ps.hanging_punctuation {
            let first = chars(&content[0]).chars().next().map_or(0.0, hang_fraction);
            hang_start = first * f64::from(content[0].advance);
            hang_end = if hyph > 0.0 {
                f64::from(hyph)
            } else if n > 1 {
                chars(&content[n - 1]).chars().next_back().map_or(0.0, hang_fraction) * f64::from(content[n - 1].advance)
            } else {
                0.0
            };
        }
        let indent = if f.index == 0 { self.first_indent } else { 0.0 };
        let avail = f64::from(f.slot.map(|s| s.width).or(self.avail)? - indent);
        let align = self.ps.align;
        let justify_align = !matches!(align, TextAlign::Left | TextAlign::Center | TextAlign::Right);
        let justified = justify_align && (!f.last || align == TextAlign::JustifyAll);
        let facts = LineFacts { base, hyph: f64::from(hyph), spaces: nsp, gaps: n - 1, sw, space, measure: avail + hang_start + hang_end };
        let (adj, single) = set_line(&Spacing::of(&self.ps), &facts, justified);
        // A ragged line keeps parley's alignment: it moves by what its spacing and marks change.
        let delta = adj.width(base, nsp, n - 1) - base;
        let shift = if justified {
            single - hang_start
        } else {
            match align {
                TextAlign::Center | TextAlign::JustifyCenter => -delta / 2.0 + (hang_end - hang_start) / 2.0,
                TextAlign::Right | TextAlign::JustifyRight => -delta + hang_end,
                _ => -hang_start,
            }
        };
        if adj.is_none() && shift.abs() < 1e-9 {
            return Some((0.0, 0.0));
        }
        Some(apply_justification(out, at, &spaces, x_s, &adj, shift, hyph))
    }
}

#[cfg(test)]
#[path = "justify_tests.rs"]
mod tests;
