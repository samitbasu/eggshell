//! Clipping a subtree's paint to its clipping ancestor's rounded padding box,
//! as `overflow: hidden` with `border-radius` does in CSS.
//!
//! egui clips to rectangles only, so the rect clip stays and only the shapes
//! that reach into a rounded corner are changed, after the subtree painted
//! them:
//!
//! - a shape already inside the rounded shape is left alone;
//! - a plain filled rect that covers the whole corner is rounded there
//!   (cut to the padding box, with the corner's radius);
//! - anything else is tessellated, and its mesh is cut along the arc, with a
//!   one-pixel fade across the arc for anti-aliasing, as egui feathers its
//!   own edges.

use egui::epaint::{Mesh, RectShape, Shape, TessellationOptions, Tessellator, Vertex};
use egui::layers::{PaintList, ShapeIdx};
use egui::{CornerRadius, Pos2, Rect, pos2, vec2};

use crate::shadow_corners::{Corner, arc_segments, clip_half_plane};

/// One rounded corner of the clip: an elliptic quarter arc.
struct Arc {
    corner: Corner,
    apex: Pos2,
    /// Directions along the corner's two edges, into the rect.
    sx: f32,
    sy: f32,
    center: Pos2,
    rx: f32,
    ry: f32,
    /// The rect between the apex and the arc's centre, grown by half a pixel.
    zone: Rect,
    /// The arc pulled in and pushed out by half a pixel, as polylines.
    inner: Vec<Pos2>,
    outer: Vec<Pos2>,
}

impl Arc {
    /// The signed distance from `p` to the arc, in points, negative inside;
    /// first order, which is enough within a pixel of the arc.
    fn distance(&self, p: Pos2) -> f32 {
        let (x, y) = (p.x - self.center.x, p.y - self.center.y);
        let (a2, b2) = (self.rx * self.rx, self.ry * self.ry);
        let g = x * x / a2 + y * y / b2 - 1.0;
        let grad = 2.0 * (x * x / (a2 * a2) + y * y / (b2 * b2)).sqrt();
        if grad > 0.0 {
            g / grad
        } else {
            -self.rx.min(self.ry)
        }
    }

    /// Whether `p` is in the wedge the arc rounds off: nearer the apex than the
    /// centre on both axes.
    fn in_wedge(&self, p: Pos2) -> bool {
        (p.x - self.center.x) * self.sx < 0.0 && (p.y - self.center.y) * self.sy < 0.0
    }
}

pub(crate) struct RoundedClip {
    padding: Rect,
    arcs: Vec<Arc>,
    half_pixel: f32,
    pixels_per_point: f32,
}

impl RoundedClip {
    /// The rounded padding box of a node with `radius` on its border box: each
    /// inner radius is the outer one less the border width on that side, as in
    /// CSS, so a corner can be elliptic. `None` if no corner is rounded.
    pub(crate) fn new(
        border: Rect,
        padding: Rect,
        radius: CornerRadius,
        pixels_per_point: f32,
    ) -> Option<Self> {
        if std::env::var_os("EGGSHELL_ROUNDED_CLIP_OFF").is_some() {
            return None;
        }
        let half_pixel = 0.5 / pixels_per_point;
        let max_radius = border.width().min(border.height()) / 2.0;
        let arcs: Vec<Arc> = Corner::ALL
            .into_iter()
            .filter_map(|corner| {
                let r = f32::from(corner.radius(radius)).min(max_radius);
                let (apex, sx, sy) = match corner {
                    Corner::NorthWest => (padding.min, 1.0, 1.0),
                    Corner::NorthEast => (pos2(padding.max.x, padding.min.y), -1.0, 1.0),
                    Corner::SouthWest => (pos2(padding.min.x, padding.max.y), 1.0, -1.0),
                    Corner::SouthEast => (padding.max, -1.0, -1.0),
                };
                let (bx, by) = match corner {
                    Corner::NorthWest => {
                        (padding.min.x - border.min.x, padding.min.y - border.min.y)
                    }
                    Corner::NorthEast => {
                        (border.max.x - padding.max.x, padding.min.y - border.min.y)
                    }
                    Corner::SouthWest => {
                        (padding.min.x - border.min.x, border.max.y - padding.max.y)
                    }
                    Corner::SouthEast => {
                        (border.max.x - padding.max.x, border.max.y - padding.max.y)
                    }
                };
                let (rx, ry) = (r - bx, r - by);
                // Under a pixel of rounding has nothing to cut.
                if rx.min(ry) * pixels_per_point < 1.0 {
                    return None;
                }
                let center = pos2(apex.x + sx * rx, apex.y + sy * ry);
                let segments = arc_segments(rx.max(ry), pixels_per_point);
                let polyline = |grow: f32| -> Vec<Pos2> {
                    let (a, b) = ((rx + grow).max(0.0), (ry + grow).max(0.0));
                    (0..=segments)
                        .map(|i| {
                            let angle = std::f32::consts::FRAC_PI_2 * i as f32 / segments as f32;
                            pos2(
                                center.x - sx * a * angle.cos(),
                                center.y - sy * b * angle.sin(),
                            )
                        })
                        .collect()
                };
                Some(Arc {
                    corner,
                    apex,
                    sx,
                    sy,
                    center,
                    rx,
                    ry,
                    zone: Rect::from_two_pos(apex, center).expand(half_pixel),
                    inner: polyline(-half_pixel),
                    outer: polyline(half_pixel),
                })
            })
            .collect();
        (!arcs.is_empty()).then_some(Self {
            padding,
            arcs,
            half_pixel,
            pixels_per_point,
        })
    }

    /// Clips the shapes of `list` from `first` on.
    pub(crate) fn apply(
        &self,
        list: &mut PaintList,
        first: ShapeIdx,
        options: TessellationOptions,
        font_image_size: [usize; 2],
    ) {
        let mut tessellator =
            Tessellator::new(self.pixels_per_point, options, font_image_size, Vec::new());
        let end = list.next_idx().0;
        for at in first.0..end {
            list.mutate_shape(ShapeIdx(at), |clipped| {
                if let Some(shape) =
                    self.clip_shape(&clipped.shape, clipped.clip_rect, &mut tessellator)
                {
                    clipped.shape = shape;
                }
            });
        }
    }

    /// The clipped shape, or `None` if `shape` is unchanged.
    fn clip_shape(
        &self,
        shape: &Shape,
        clip_rect: Rect,
        tessellator: &mut Tessellator,
    ) -> Option<Shape> {
        match shape {
            Shape::Noop | Shape::Callback(_) => return None,
            Shape::Vec(shapes) => {
                let clipped: Vec<Option<Shape>> = shapes
                    .iter()
                    .map(|shape| self.clip_shape(shape, clip_rect, tessellator))
                    .collect();
                if clipped.iter().all(Option::is_none) {
                    return None;
                }
                return Some(Shape::Vec(
                    clipped
                        .into_iter()
                        .zip(shapes)
                        .map(|(new, old)| new.unwrap_or_else(|| old.clone()))
                        .collect(),
                ));
            }
            _ => {}
        }
        let bounds = shape.visual_bounding_rect().intersect(clip_rect);
        if !bounds.is_positive() {
            return None;
        }
        let touched: Vec<&Arc> = self
            .arcs
            .iter()
            .filter(|arc| arc.zone.intersects(bounds) && !self.clear_of(arc, shape, bounds))
            .collect();
        if touched.is_empty() {
            return None;
        }
        if let Shape::Rect(rect) = shape
            && !force_mesh()
            && let Some(rounded) = self.round_rect(rect, &touched)
        {
            return Some(Shape::Rect(rounded));
        }
        tessellator.set_clip_rect(clip_rect);
        let mut mesh = Mesh::default();
        tessellator.tessellate_shape(shape.clone(), &mut mesh);
        Some(Shape::mesh(self.clip_mesh(&mesh, &touched)))
    }

    /// Whether `shape` stays inside `arc`: its bounds' corner nearest the
    /// apex is inside the arc, or it is a rect rounded inside the arc.
    fn clear_of(&self, arc: &Arc, shape: &Shape, bounds: Rect) -> bool {
        let nearest = pos2(
            if arc.sx > 0.0 {
                bounds.min.x
            } else {
                bounds.max.x
            },
            if arc.sy > 0.0 {
                bounds.min.y
            } else {
                bounds.max.y
            },
        );
        if !arc.in_wedge(nearest) || arc.distance(nearest) <= -self.half_pixel {
            return true;
        }
        let Shape::Rect(rect) = shape else {
            return false;
        };
        // A rect rounded along the arc keeps its own anti-aliased edge: cutting
        // it as well would fade that edge twice.
        let outline = rect.visual_bounding_rect();
        let r = f32::from(arc.corner.radius(rect.corner_radius))
            .min(outline.width().min(outline.height()) / 2.0);
        let apex = pos2(
            if arc.sx > 0.0 {
                outline.min.x
            } else {
                outline.max.x
            },
            if arc.sy > 0.0 {
                outline.min.y
            } else {
                outline.max.y
            },
        );
        let center = apex + vec2(arc.sx * r, arc.sy * r);
        let tolerance = 0.25 / self.pixels_per_point;
        (0..=8).all(|i| {
            let angle = std::f32::consts::FRAC_PI_2 * i as f32 / 8.0;
            let p = pos2(
                center.x - arc.sx * r * angle.cos(),
                center.y - arc.sy * r * angle.sin(),
            );
            !arc.in_wedge(p) || arc.distance(p) <= tolerance
        })
    }

    /// `rect` cut to the padding box and rounded at the corners it covers, if
    /// that is the same as clipping it: a plain fill, covering each touched
    /// corner's whole zone, with a circular inner radius.
    fn round_rect(&self, rect: &RectShape, touched: &[&Arc]) -> Option<RectShape> {
        if !rect.stroke.is_empty() || rect.blur_width > 0.0 || rect.brush.is_some() {
            return None;
        }
        let cut = rect.rect.intersect(self.padding);
        let mut radius = rect.corner_radius;
        for arc in touched {
            let covers = rect.rect.contains(arc.apex) && rect.rect.contains(arc.center);
            let r = arc.rx.round();
            if !covers || arc.rx != arc.ry || arc.rx != r || r > 255.0 {
                return None;
            }
            let at = match arc.corner {
                Corner::NorthWest => &mut radius.nw,
                Corner::NorthEast => &mut radius.ne,
                Corner::SouthWest => &mut radius.sw,
                Corner::SouthEast => &mut radius.se,
            };
            *at = r as u8;
        }
        let mut rounded = rect.clone();
        rounded.rect = cut;
        rounded.corner_radius = radius;
        Some(rounded)
    }

    /// The part of `mesh` inside the arcs: whole inside the inner polylines,
    /// faded between the inner and outer ones.
    fn clip_mesh(&self, mesh: &Mesh, arcs: &[&Arc]) -> Mesh {
        let mut out = Mesh::with_texture(mesh.texture_id);
        let emit = |out: &mut Mesh, polygon: &[Vertex]| {
            if polygon.len() < 3 {
                return;
            }
            let base = out.vertices.len() as u32;
            out.vertices.extend_from_slice(polygon);
            for i in 1..polygon.len() as u32 - 1 {
                out.indices.extend([base, base + i, base + i + 1]);
            }
        };
        for corners in mesh.indices.as_chunks::<3>().0 {
            let [Some(a), Some(b), Some(c)] =
                corners.map(|index| mesh.vertices.get(index as usize).copied())
            else {
                continue;
            };
            let triangle = [a, b, c];
            let tri_bounds = Rect::from_points(&triangle.map(|v| v.pos));
            let near: Vec<&&Arc> = arcs
                .iter()
                .filter(|arc| arc.zone.intersects(tri_bounds))
                .collect();
            if near.is_empty() {
                emit(&mut out, &triangle);
                continue;
            }
            let mut solid = triangle.to_vec();
            for arc in &near {
                for (&from, &to) in pairs(&arc.inner) {
                    solid = keep_side(&solid, from, to, arc.center);
                }
            }
            emit(&mut out, &solid);
            for arc in &near {
                for ((&i0, &i1), (&o0, &o1)) in pairs(&arc.inner).zip(pairs(&arc.outer)) {
                    let quad = [i0, i1, o1, o0];
                    if !Rect::from_points(&quad).intersects(tri_bounds) {
                        continue;
                    }
                    let inside = pos2(
                        quad.iter().map(|p| p.x).sum::<f32>() / 4.0,
                        quad.iter().map(|p| p.y).sum::<f32>() / 4.0,
                    );
                    let mut band = triangle.to_vec();
                    for (&from, &to) in quad.iter().zip(quad.iter().cycle().skip(1)) {
                        band = keep_side(&band, from, to, inside);
                    }
                    for vertex in &mut band {
                        let coverage = crate::finite::clamp(
                            0.5 - arc.distance(vertex.pos) * self.pixels_per_point,
                            0.0,
                            1.0,
                        );
                        vertex.color = vertex.color.gamma_multiply(coverage);
                    }
                    emit(&mut out, &band);
                }
            }
        }
        out
    }
}

fn pairs(points: &[Pos2]) -> impl Iterator<Item = (&Pos2, &Pos2)> {
    points.iter().zip(points.iter().skip(1))
}

/// The part of `polygon` on the side of the line through `from` and `to`
/// that `inside` is on.
fn keep_side(polygon: &[Vertex], from: Pos2, to: Pos2, inside: Pos2) -> Vec<Vertex> {
    if polygon.len() < 3 || from.distance(to) < 1e-6 {
        return polygon.to_vec();
    }
    let cross = |p: Pos2| (to.x - from.x) * (p.y - from.y) - (to.y - from.y) * (p.x - from.x);
    let side = cross(inside).signum();
    clip_half_plane(polygon, |p| side * cross(p))
}

// SPIKE(#427): lets the spike render the mesh path where the rect path would
// apply, to compare the two; `EGGSHELL_ROUNDED_CLIP_OFF` renders main's look.
fn force_mesh() -> bool {
    static FORCE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FORCE.get_or_init(|| std::env::var_os("EGGSHELL_ROUNDED_CLIP_MESH").is_some())
}
