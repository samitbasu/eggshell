//! Where a galley's glyphs put ink, read from the font atlas egui
//! rasterised them into, so an underline can skip it as a browser's
//! `text-decoration-skip-ink: auto` does.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use egui::emath::GuiRounding as _;
use egui::epaint::FontColorTransferFunction;
use egui::epaint::text::{Glyph, TextOptions};
use egui::{ColorImage, Context, Galley, Id, Pos2, Rangef};

/// A glyph's coverage, one value per texel: the share of the texel its
/// outline covers, out of 255.
#[derive(Debug)]
struct Coverage {
    width: usize,
    alpha: Vec<u8>,
}

impl Coverage {
    /// Read from the atlas, whose alphas are the coverage put through
    /// `transfer`, which this undoes.
    fn of(atlas: &ColorImage, glyph: &Glyph, transfer: FontColorTransferFunction) -> Self {
        let [x0, y0] = glyph.uv_rect.min.map(usize::from);
        let [x1, y1] = glyph.uv_rect.max.map(usize::from);
        let alpha = (y0..y1)
            .flat_map(|y| (x0..x1).map(move |x| (x, y)))
            .map(|(x, y)| atlas.pixels.get(y * atlas.size[0] + x).map_or(0, |p| p.a()))
            .map(|alpha| untransfer(alpha, transfer))
            .collect();
        Self {
            width: x1 - x0,
            alpha,
        }
    }

    fn rows(&self) -> impl ExactSizeIterator<Item = &[u8]> {
        self.alpha.chunks_exact(self.width.max(1))
    }
}

/// The coverage an atlas alpha stands for under `transfer`.
fn untransfer(alpha: u8, transfer: FontColorTransferFunction) -> u8 {
    let a = f32::from(alpha) / 255.0;
    let coverage = match transfer {
        FontColorTransferFunction::Off => a,
        FontColorTransferFunction::Gamma(gamma) if gamma > 0.0 => a.powf(gamma.recip()),
        FontColorTransferFunction::Gamma(_) => a,
        FontColorTransferFunction::TwoCoverageMinusCoverageSq => 1.0 - (1.0 - a).max(0.0).sqrt(),
    };
    match alpha {
        0 => 0,
        _ => crate::finite::clamp((coverage * 255.0).round(), 1.0, 255.0) as u8,
    }
}

/// A glyph in the atlas: its rect there and where it draws from, which
/// together tell glyphs apart within one atlas and across rebuilt ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Key {
    min: [u16; 2],
    max: [u16; 2],
    offset: [u32; 2],
    chr: char,
}

impl Key {
    fn of(glyph: &Glyph) -> Option<Self> {
        let uv = glyph.uv_rect;
        (!uv.is_nothing() && !glyph.is_color).then_some(Self {
            min: uv.min,
            max: uv.max,
            offset: [uv.offset.x.to_bits(), uv.offset.y.to_bits()],
            chr: glyph.chr,
        })
    }
}

/// Coverages already read, for the atlas as it stood at `fill`,
/// `pixels_per_point` and `options`. The atlas only grows until egui
/// rebuilds it, so a fill below the last one seen means the rects now hold
/// other glyphs; new options (a theme's coverage curve) rebuild it too.
#[derive(Clone, Default)]
struct Cache {
    pixels_per_point: f32,
    options: Option<TextOptions>,
    fill: f32,
    glyphs: HashMap<Key, Arc<Coverage>>,
}

/// The ink of one galley's glyphs, by row and glyph.
#[derive(Default)]
pub(crate) struct Ink {
    rows: Vec<Vec<Option<Arc<Coverage>>>>,
}

impl Ink {
    pub(crate) fn of(ctx: &Context, galley: &Galley) -> Self {
        let id = Id::NULL.with("eggshell-ink");
        let pixels_per_point = ctx.pixels_per_point();
        let (fill, options) = ctx.fonts(|fonts| (fonts.font_atlas_fill_ratio(), *fonts.options()));
        let mut cache =
            ctx.data_mut(|data| std::mem::take(data.get_temp_mut_or_default::<Cache>(id)));
        if cache.pixels_per_point != pixels_per_point
            || cache.options != Some(options)
            || fill < cache.fill
        {
            cache = Cache {
                pixels_per_point,
                options: Some(options),
                ..Cache::default()
            };
        }
        cache.fill = fill;
        let glyphs = || galley.rows.iter().flat_map(|placed| &placed.row.glyphs);
        let missing = glyphs()
            .filter_map(Key::of)
            .any(|key| !cache.glyphs.contains_key(&key));
        if missing {
            let atlas = ctx.fonts(|fonts| fonts.image());
            for glyph in glyphs() {
                if let Some(key) = Key::of(glyph) {
                    cache.glyphs.entry(key).or_insert_with(|| {
                        Arc::new(Coverage::of(&atlas, glyph, options.color_transfer_function))
                    });
                }
            }
        }
        let rows = galley
            .rows
            .iter()
            .map(|placed| {
                placed
                    .row
                    .glyphs
                    .iter()
                    .map(|glyph| cache.glyphs.get(&Key::of(glyph)?).cloned())
                    .collect()
            })
            .collect();
        ctx.data_mut(|data| data.insert_temp(id, cache));
        Self { rows }
    }

    /// Where the glyphs `glyphs` of `galley`'s row `row`, painted at
    /// `anchor`, put ink within `band`: the x stretches an underline across
    /// `band` would cross ink in.
    pub(crate) fn intercepts(
        &self,
        (galley, anchor, pixels_per_point): (&Galley, Pos2, f32),
        (row, glyphs): (usize, Range<usize>),
        band: Rangef,
    ) -> Vec<Rangef> {
        let (Some(placed), Some(inks)) = (galley.rows.get(row), self.rows.get(row)) else {
            return Vec::new();
        };
        let mesh = &placed.row.visuals.mesh;
        // egui paints a galley's glyphs from its anchor snapped to the pixel grid.
        let drawn_at = anchor.round_to_pixels(pixels_per_point);
        let mut intercepts = Vec::new();
        for (glyph, ink) in placed
            .row
            .glyphs
            .get(glyphs.clone())
            .into_iter()
            .flatten()
            .zip(inks.get(glyphs).into_iter().flatten())
        {
            let Some(ink) = ink else { continue };
            let first = glyph.first_vertex as usize;
            let Some([top_left, top_right, bottom_left, bottom_right]) =
                mesh.vertices.get(first..first + 4)
            else {
                continue;
            };
            let quad = Quad {
                origin: drawn_at + placed.pos.to_vec2(),
                top: [top_left.pos, top_right.pos],
                bottom: [bottom_left.pos, bottom_right.pos],
            };
            intercepts.extend(quad.intercepts(ink, band));
        }
        intercepts
    }
}

/// Where a glyph's texels land: its quad's corners, which an italic's
/// slant makes a parallelogram, within a row placed at `origin`.
struct Quad {
    origin: Pos2,
    top: [Pos2; 2],
    bottom: [Pos2; 2],
}

impl Quad {
    /// Each texel row crossing `band` contributes the stretch from its
    /// first inked texel to its last of each inked run, narrowed by how
    /// little of the edge texels is covered, as an edge's position within
    /// its pixel shows in its coverage.
    fn intercepts(&self, ink: &Coverage, band: Rangef) -> Vec<Rangef> {
        let rows = ink.rows();
        let height = rows.len() as f32;
        let texel_x = (self.top[1].x - self.top[0].x) / ink.width.max(1) as f32;
        let mut intercepts = Vec::new();
        for (y, alphas) in rows.enumerate() {
            let (above, below) = (y as f32 / height, (y + 1) as f32 / height);
            let texel = Rangef::new(
                self.origin.y + egui::lerp(self.top[0].y..=self.bottom[0].y, above),
                self.origin.y + egui::lerp(self.top[0].y..=self.bottom[0].y, below),
            );
            let overlap = texel.max.min(band.max) - texel.min.max(band.min);
            if overlap < texel.span() / 2.0 {
                continue;
            }
            let mid = (above + below) / 2.0;
            let left = self.origin.x + egui::lerp(self.top[0].x..=self.bottom[0].x, mid);
            let covered = |alpha: u8| f32::from(alpha) / 255.0;
            let mut x = 0.0;
            for texels in alphas.chunk_by(|a, b| (*a > 0) == (*b > 0)) {
                let width = texels.len() as f32;
                if let (Some(&first), Some(&last)) = (texels.first(), texels.last())
                    && first > 0
                {
                    intercepts.push(Rangef::new(
                        left + (x + 1.0 - covered(first)) * texel_x,
                        left + (x + width - 1.0 + covered(last)) * texel_x,
                    ));
                }
                x += width;
            }
        }
        intercepts
    }
}

/// What is left of `line` once every intercept, widened by `clearance`
/// either side and out to whole pixels of `pixel` points, is cut out of it.
/// A line's end antialiases over the pixel it falls in, which would fill a
/// clearance narrower than a pixel or two.
pub(crate) fn skip(
    line: Rangef,
    intercepts: &[Rangef],
    (clearance, pixel): (f32, f32),
) -> Vec<Rangef> {
    let mut cuts: Vec<Rangef> = intercepts
        .iter()
        .map(|cut| {
            let cut = cut.expand(clearance);
            Rangef::new(
                (cut.min / pixel).floor() * pixel,
                (cut.max / pixel).ceil() * pixel,
            )
        })
        .collect();
    cuts.sort_by(|a, b| a.min.total_cmp(&b.min));
    let mut pieces = Vec::new();
    let mut from = line.min;
    for cut in cuts {
        if cut.min > from {
            pieces.push(Rangef::new(from, cut.min.min(line.max)));
        }
        from = from.max(cut.max);
        if from >= line.max {
            break;
        }
    }
    if from < line.max {
        pieces.push(Rangef::new(from, line.max));
    }
    pieces.retain(|piece| piece.span() > 0.0);
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_cuts_each_widened_intercept_out_of_the_line() {
        let pieces = skip(
            Rangef::new(0.0, 20.0),
            &[Rangef::new(8.0, 9.0), Rangef::new(3.0, 4.0)],
            (1.0, 1.0),
        );
        assert_eq!(
            pieces,
            vec![
                Rangef::new(0.0, 2.0),
                Rangef::new(5.0, 7.0),
                Rangef::new(10.0, 20.0)
            ]
        );
    }

    #[test]
    fn skip_merges_overlapping_cuts_and_clips_to_the_line() {
        let pieces = skip(
            Rangef::new(0.0, 10.0),
            &[
                Rangef::new(-3.0, 1.0),
                Rangef::new(4.0, 6.0),
                Rangef::new(5.0, 7.0),
            ],
            (0.5, 0.5),
        );
        assert_eq!(pieces, vec![Rangef::new(1.5, 3.5), Rangef::new(7.5, 10.0)]);
    }

    #[test]
    fn skip_widens_each_cut_out_to_whole_pixels() {
        let pieces = skip(Rangef::new(0.0, 10.0), &[Rangef::new(4.3, 5.2)], (0.5, 1.0));
        assert_eq!(pieces, vec![Rangef::new(0.0, 3.0), Rangef::new(6.0, 10.0)]);
    }

    #[test]
    fn untransfer_undoes_each_coverage_curve() {
        let half = 0.5_f32;
        let through = |transfer, alpha: f32| untransfer((alpha * 255.0).round() as u8, transfer);
        for (transfer, alpha) in [
            (FontColorTransferFunction::Off, half),
            (FontColorTransferFunction::Gamma(0.7), half.powf(0.7)),
            (FontColorTransferFunction::Gamma(0.85), half.powf(0.85)),
            (
                FontColorTransferFunction::TwoCoverageMinusCoverageSq,
                2.0 * half - half * half,
            ),
        ] {
            let coverage = through(transfer, alpha);
            assert!(coverage.abs_diff(128) <= 1, "{transfer:?}: {coverage}");
        }
        assert_eq!(untransfer(0, FontColorTransferFunction::Gamma(0.7)), 0);
        assert_eq!(
            untransfer(1, FontColorTransferFunction::Gamma(0.5)),
            1,
            "ink stays ink"
        );
    }

    #[test]
    fn a_partly_covered_edge_texel_moves_the_intercept_in() {
        let ink = Coverage {
            width: 4,
            alpha: vec![0, 128, 255, 64],
        };
        let quad = Quad {
            origin: Pos2::ZERO,
            top: [Pos2::new(0.0, 0.0), Pos2::new(4.0, 0.0)],
            bottom: [Pos2::new(0.0, 1.0), Pos2::new(4.0, 1.0)],
        };
        let [cut] = quad.intercepts(&ink, Rangef::new(0.0, 1.0))[..] else {
            panic!("one intercept");
        };
        assert!((cut.min - (2.0 - 128.0 / 255.0)).abs() < 1e-4, "{cut:?}");
        assert!((cut.max - (3.0 + 64.0 / 255.0)).abs() < 1e-4, "{cut:?}");
    }
}
