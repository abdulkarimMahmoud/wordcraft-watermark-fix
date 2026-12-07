//! The text of a watermark (Design › Watermark, Word's WordArt `v:textpath`), shaped into the
//! glyphs a renderer draws: the right face for every character, in visual order, with the
//! shaper's own offsets kept.
//!
//! Word draws the watermark in its own font, and falls back for the characters that font lacks
//! exactly as it does for body text. Doing less is what made an Arabic (or Persian, Hebrew,
//! Urdu…) watermark draw as empty boxes on both Windows and Linux — the watermark's font is
//! "Aptos" unless the document says otherwise, and the bundled stand-in for it has no Arabic
//! letters — and what drew a right-to-left one jumbled, since glyphs come out of the shaper in
//! text order and a line of them has to be placed right to left.

use wordcraft_doc::Watermark;
use wordcraft_fonts::{FaceRef, FontDb, ShapeContext, ShapedGlyph, shape_run_in};

/// One glyph of a watermark, positioned in ems of its run's face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WatermarkGlyph {
    pub gid: u32,
    /// The byte offset of the glyph's cluster in its run's `text`.
    pub cluster: usize,
    /// Where the pen is when the glyph is drawn: ems from the start of the whole watermark text,
    /// both when laid out and as drawn, so the run's glyphs go left to right.
    pub x: f64,
    /// The glyph's own shift from the pen, in ems: right, and up from the baseline.
    pub x_offset: f64,
    pub y_offset: f64,
}

/// The watermark's glyphs that one face draws, and the text they show.
#[derive(Clone, Debug)]
pub struct WatermarkRun {
    pub face: FaceRef,
    /// The part of the watermark's text this run shows; `WatermarkGlyph::cluster` indexes it.
    pub text: String,
    /// In visual (left-to-right) order.
    pub glyphs: Vec<WatermarkGlyph>,
}

/// A watermark's text, ready to draw: its runs, how wide it is, and how far its em reaches below
/// the baseline.
#[derive(Clone, Debug)]
pub struct WatermarkShape {
    pub runs: Vec<WatermarkRun>,
    /// The text's advance, in ems.
    pub width: f64,
    /// The deepest descent of the faces used, in ems, never above 0.
    pub descent: f64,
}

impl WatermarkShape {
    /// Nothing to draw.
    pub fn is_empty(&self) -> bool {
        self.runs.iter().all(|r| r.glyphs.is_empty())
    }
}

/// The glyphs of `wm`'s text, at most `max_chars` characters of it, in the faces that draw them.
/// `None` when there is no text to draw.
///
/// The face the watermark names draws every character it can, and one face chosen for the
/// characters it lacks draws those, before a per-character fallback splits the run: a word stays
/// in one font wherever a single face covers it, so Arabic letters still join (#4093).
pub fn watermark_shape(wm: &Watermark, max_chars: usize) -> Option<WatermarkShape> {
    let text: String = wm.text.chars().take(max_chars).collect();
    if text.trim().is_empty() {
        return None;
    }
    let db = FontDb::global();
    let primary = wordcraft_fonts::word::resolve(&wm.font, false, false).face;
    let faces = faces_for(&db, primary, &text);
    let pieces = pieces(&text, &faces);
    // Word lays a line out in the direction of its first strong character.
    let base_rtl = text.chars().find_map(direction).unwrap_or(false);
    let order: Vec<usize> = if base_rtl { (0..pieces.len()).rev().collect() } else { (0..pieces.len()).collect() };
    let mut runs: Vec<WatermarkRun> = Vec::new();
    let mut pen = 0.0f64;
    let mut descent = 0.0f64;
    for i in order {
        let Some(p) = pieces.get(i) else { continue };
        let Some(sub) = text.get(p.start..p.end) else { continue };
        let rtl = p.rtl.unwrap_or(base_rtl);
        let around = ShapeContext {
            before: if p.start == 0 { "" } else { &text[..p.start] },
            after: if p.end == text.len() { "" } else { &text[p.end..] },
        };
        let shaped = shape_run_in(&p.face, sub, &[], |c| c, rtl, around);
        let upem = p.face.upem.max(1.0);
        descent = descent.max(wordcraft_fonts::word::line_metrics(&p.face).1 / upem);
        let mut glyphs = Vec::with_capacity(shaped.len());
        for g in visual_order(shaped, rtl) {
            let glyph = WatermarkGlyph {
                gid: g.gid,
                cluster: g.cluster.min(sub.len()),
                x: pen,
                x_offset: g.x_offset as f64 / upem,
                y_offset: g.y_offset as f64 / upem,
            };
            glyphs.push(glyph);
            if g.x_advance > 0 {
                pen += g.x_advance as f64 / upem;
            }
        }
        match runs.last_mut() {
            // Two pieces of one face (a right-to-left word inside a left-to-right line) make one
            // run, so the PDF exporter embeds the face once.
            Some(last) if last.face.id() == p.face.id() && last.text.len() + sub.len() <= MAX_RUN_TEXT => {
                let base = last.text.len();
                for mut g in glyphs {
                    g.cluster = g.cluster.saturating_add(base);
                    last.glyphs.push(g);
                }
                last.text.push_str(sub);
            }
            _ => runs.push(WatermarkRun { face: p.face, text: sub.to_string(), glyphs }),
        }
    }
    let shape = WatermarkShape { runs, width: pen, descent: descent.clamp(0.0, 1.0) };
    (!shape.is_empty() && shape.width > 0.0).then_some(shape)
}

/// Most bytes of text one run holds: a hostile file full of characters one face after another
/// can't make a run unbounded (each character still gets its own run past this, its clusters
/// staying relative to it).
const MAX_RUN_TEXT: usize = 4096;

/// A stretch of the text drawn in one face, in the text's own (logical) order.
struct Piece {
    start: usize,
    end: usize,
    face: FaceRef,
    /// The direction of the piece's first strong character; `None` when it has none (spaces,
    /// digits), which leaves it to the line's direction.
    rtl: Option<bool>,
}

/// Which face draws each character of `text`.
fn faces_for(db: &FontDb, primary: FaceRef, text: &str) -> Vec<FaceRef> {
    let chars: Vec<char> = text.chars().collect();
    let all = |face: &FaceRef| chars.iter().all(|c| face.covers(*c) || !crate::para::draws_something(*c));
    if all(&primary) {
        return vec![primary; chars.len()];
    }
    // One face for the whole text when a substitute has every character of it: the font Word
    // would switch the run to, and the only way an Arabic word keeps its joins.
    if let Some(f) = db.fallback_for_run(&chars, primary.id(), false, false) {
        let face = FaceRef::of(&f);
        if all(&face) {
            return vec![face; chars.len()];
        }
    }
    // Otherwise the named face keeps what it covers and each other character takes the face the
    // fallback chain gives it.
    chars
        .iter()
        .map(|c| {
            if primary.covers(*c) {
                return primary;
            }
            match db.fallback_for(*c, primary.id()) {
                Some(f) => FaceRef::of(&f),
                None => primary,
            }
        })
        .collect()
}

/// The text split where its face or its direction changes: neutrals join the piece before them.
fn pieces(text: &str, faces: &[FaceRef]) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    for (n, (i, c)) in text.char_indices().enumerate() {
        let Some(face) = faces.get(n).copied() else { continue };
        let dir = direction(c);
        let end = i + c.len_utf8();
        match pieces.last_mut() {
            Some(p) if p.face.id() == face.id() && (dir.is_none() || p.rtl.is_none() || p.rtl == dir) => {
                p.end = end;
                if p.rtl.is_none() {
                    p.rtl = dir;
                }
            }
            _ => pieces.push(Piece { start: i, end, face, rtl: dir }),
        }
    }
    pieces
}

/// The direction of `c` when it is a strong character: right to left, or left to right.
fn direction(c: char) -> Option<bool> {
    if wordcraft_fonts::is_rtl(c) {
        Some(true)
    } else if unicode_bidi::bidi_class(c) == unicode_bidi::BidiClass::L {
        Some(false)
    } else {
        None
    }
}

/// `glyphs` (text order, each cluster's glyphs in the shaper's own order) as a renderer draws
/// them: a right-to-left piece's clusters come out last first, and a cluster's glyphs stay as the
/// shaper put them (the mark before its letter's base, as a viewer reads it).
fn visual_order(glyphs: Vec<ShapedGlyph>, rtl: bool) -> Vec<ShapedGlyph> {
    if !rtl {
        return glyphs;
    }
    let mut groups: Vec<Vec<ShapedGlyph>> = Vec::new();
    for g in glyphs {
        match groups.last_mut() {
            Some(last) if last.first().is_some_and(|f| f.cluster == g.cluster) => last.push(g),
            _ => groups.push(vec![g]),
        }
    }
    groups.reverse();
    groups.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wm(text: &str, font: &str) -> Watermark {
        Watermark { text: text.into(), font: font.into(), ..Default::default() }
    }

    /// A watermark, shaped against the fixed test fonts (no system fonts: an Arabic letter is
    /// glyph id 0 here, but its place in the line is still the one it is drawn in).
    fn shape(text: &str, font: &str) -> WatermarkShape {
        crate::test_fonts();
        watermark_shape(&wm(text, font), usize::MAX).expect("a watermark with text")
    }

    fn gids(shape: &WatermarkShape) -> Vec<u32> {
        shape.runs.iter().flat_map(|r| r.glyphs.iter().map(|g| g.gid)).collect()
    }

    #[test]
    fn a_latin_watermark_runs_left_to_right_in_its_font() {
        let s = shape("DRAFT", "Source Sans 3");
        assert_eq!(s.runs.len(), 1);
        assert_eq!(gids(&s).len(), 5, "one glyph per letter");
        let xs: Vec<f64> = s.runs[0].glyphs.iter().map(|g| g.x).collect();
        assert!(xs.windows(2).all(|w| w[0] < w[1]), "the pen only moves right: {xs:?}");
        let clusters: Vec<usize> = s.runs[0].glyphs.iter().map(|g| g.cluster).collect();
        assert!(clusters.windows(2).all(|w| w[0] < w[1]), "left to right, in text order: {clusters:?}");
        assert!(s.width > 0.0 && s.width < 5.0, "five letters, a few ems wide: {}", s.width);
    }

    /// The bug this module was written for: `shape` gives glyphs in text order, so a
    /// right-to-left watermark drawn in that order came out backwards, its letters unjoined.
    #[test]
    fn a_right_to_left_watermark_is_laid_out_visually() {
        let s = shape("مسودة", "Source Sans 3");
        assert_eq!(s.runs.len(), 1, "one face, one run");
        let glyphs = &s.runs[0].glyphs;
        assert_eq!(glyphs.len(), 5);
        let xs: Vec<f64> = glyphs.iter().map(|g| g.x).collect();
        assert!(xs.windows(2).all(|w| w[0] < w[1]), "the pen still only moves right: {xs:?}");
        let clusters: Vec<usize> = glyphs.iter().map(|g| g.cluster).collect();
        assert!(
            clusters.windows(2).all(|w| w[0] > w[1]),
            "the last letter is drawn first (leftmost): {clusters:?}"
        );
        assert_eq!(clusters[0], "مسود".len(), "the first glyph drawn is the last letter");
    }

    /// A left-to-right line with a right-to-left word in it: the Latin stays in order and the
    /// Arabic inside it is reversed, and both keep their places in the line.
    #[test]
    fn a_mixed_watermark_keeps_each_script_in_its_own_order() {
        let s = shape("AB مسودة", "Source Sans 3");
        assert_eq!(s.runs.len(), 1, "one face: one run");
        let glyphs = &s.runs[0].glyphs;
        assert_eq!(glyphs.len(), 8, "A, B, a space and five Arabic letters");
        // A, B, the space, then the Arabic letters last to first.
        let clusters: Vec<usize> = glyphs.iter().map(|g| g.cluster).collect();
        assert_eq!(clusters.iter().take_while(|c| **c < "AB ".len()).count(), 3, "A, B and the space first: {clusters:?}");
        assert!(clusters[3..].windows(2).all(|w| w[0] > w[1]), "the Arabic word runs right to left: {clusters:?}");
        let xs: Vec<f64> = glyphs.iter().map(|g| g.x).collect();
        assert!(xs.windows(2).all(|w| w[0] < w[1]), "the pen only moves right: {xs:?}");
    }

    /// The watermark's own font when it has the letters, and no text at all when there is none.
    #[test]
    fn empty_text_draws_nothing() {
        crate::test_fonts();
        assert!(watermark_shape(&wm("   ", "Source Sans 3"), usize::MAX).is_none());
        assert!(watermark_shape(&wm("", "Source Sans 3"), usize::MAX).is_none());
    }

    #[test]
    fn the_text_is_cut_at_the_character_limit() {
        let s = shape("ABCDEFGHIJ", "Source Sans 3");
        let cut = watermark_shape(&wm("ABCDEFGHIJ", "Source Sans 3"), 4).expect("text");
        assert_eq!(gids(&cut).len(), 4);
        assert!(cut.width < s.width);
    }
}
