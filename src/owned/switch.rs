//! The owned switch: a track node that senses clicks and slides a thumb,
//! beside a label node that flips it too.

use std::fmt::Debug;
use std::hash::Hash;

use egui::{Role, Vec2};

use super::two_valued::{Checkable, Control, Settled, Toggle, TwoValued, place};
use super::{BoolValues, Mark, RowForm, choice_hit_outset, choice_row, described};
use crate::transition;
use crate::{Builder, Easing, Progress, tw};

#[derive(Clone, Copy, Debug, Hash)]
enum Node {
    Track,
    Label,
}

/// A switch drawn from the [`Look`](crate::Look), with an optional label. Start one with
/// [`Builder::switch`] and finish it with [`on_change`](super::two_valued::TwoValued::on_change).
///
/// It shows `current` and is on when that is its `on` value: `true` for a
/// `bool`, or the second of [`values`](super::two_valued::TwoValued::values). A click passes the other
/// value to `on_change`.
///
/// The thumb scales with the track's height and travels its width, so
/// [`track`](super::two_valued::TwoValued::track) can resize the track of a size without redrawing
/// anything.
///
/// Its shared options come from [`Configure`](super::options::Configure),
/// [`Interactive`](super::options::Interactive) and
/// [`Respond`](super::options::Respond), in scope through the
/// [`prelude`](crate::prelude). Its classes are the whole row's,
/// and its response is the track's.
pub type Chain<'a, 'f, A, T, V = BoolValues, F = RowForm> =
    TwoValued<Checkable<'a, 'f, A, Track, F>, T, V>;

/// A switch's own option: its track's width and height, if set.
#[derive(Clone, Copy, Debug, Default)]
pub struct Track(Option<Vec2>);

impl<A, T, V, F> Chain<'_, '_, A, T, V, F> {
    /// Overrides the track's width and height, in points.
    pub fn track(mut self, track: Vec2) -> Self {
        self.control.own = Track(Some(track));
        self
    }
}

impl<'a, 'f, A: 'static, F> Control for Checkable<'a, 'f, A, Track, F> {
    type App = A;

    #[track_caller]
    fn finish(self, mark: Mark, on_toggle: Toggle<A>) {
        let Settled {
            mut b,
            slot,
            validity,
            size,
            on_response,
            own: Track(track),
            name,
            tooltip,
            autofocus,
            face,
        } = self.settle();
        let (form, enablement) = (face.form, face.enablement);
        let look = b.look().clone();
        let switch = &look.switch;
        let metrics = *switch.sizes.lookup(b.ctx(), size);
        let size = switch.sizes.key_for(size);
        let default_track = super::field::switch_track(&look.tokens, size);
        let thumb_scale = track.map_or(1.0, |track| track.y / default_track.y);
        let thumb = |b: &mut Builder<'_, '_, A>, mark| {
            let classes =
                b.resolved_part(Part::Thumb, &form.keys(Part::keys(size, mark, enablement)));
            let layout = b.layout_of(&classes).size;
            let width = layout.width.into_raw().value();
            let height = layout.height.into_option().unwrap_or(width);
            let fill = classes
                .paint
                .background
                .unwrap_or(egui::Color32::TRANSPARENT);
            (
                egui::vec2(width, height) * thumb_scale,
                fill,
                classes.paint_at(look.tokens.radius).radius.nw,
            )
        };
        let ((thumb_off, fill_off, radius), (thumb_on, fill_on, _)) =
            (thumb(&mut b, Mark::Off), thumb(&mut b, Mark::On));
        let slide = switch.slide;
        let target = if mark == Mark::On {
            Progress::END
        } else {
            Progress::START
        };
        b.claim(&slot);
        b.scope_with(&slot, |b| {
            let control = b.id_of(Node::Track);
            let tint = transition::animate(
                b.ctx(),
                control.with("slide"),
                target,
                slide,
                Easing::Default,
            );
            let own = match track {
                Some(track) => enablement.senses().w_px(track.x).h_px(track.y),
                None => enablement.senses(),
            };
            let own = match tint == target {
                true => own,
                false => {
                    let [off, on] = [Mark::Off, Mark::On].map(|mark| {
                        let classes = b.resolved_part(
                            Part::Root,
                            &form.keys(Part::keys(size, mark, enablement)),
                        );
                        (classes.paint.background, classes.paint.border_colors.top)
                    });
                    let t = f32::from(tint);
                    let mix = |off: Option<egui::Color32>, on: Option<egui::Color32>| {
                        let clear = egui::Color32::TRANSPARENT;
                        off.unwrap_or(clear).lerp_to_gamma(on.unwrap_or(clear), t)
                    };
                    let (fill, border) = (mix(off.0, on.0), mix(off.1, on.1));
                    own.bg(fill)
                        .border_color(border)
                        .hover(|p| p.bg(fill).border_color(border))
                        .active(|p| p.bg(fill).border_color(border))
                }
            };
            let mut keys = form.keys(Part::keys(size, mark, enablement));
            keys.extend(validity.key(enablement));
            let classes = b.part(Part::Root, &keys, own);
            let row = choice_row(
                b,
                &look.role_sized(&switch.text, metrics.text),
                (enablement, &validity),
                switch.gap.map(f32::from),
            );
            let on_press = on_toggle.clone();
            let outset = choice_hit_outset(&look);
            let build_track = move |b: &mut Builder<'_, '_, A>| {
                b.div_with_key(Node::Track, classes, |b| {
                    b.paint(tw().w_full().h_full(), move |painter, rect, _| {
                        let t = f32::from(transition::animate(
                            painter.ctx(),
                            control.with("slide"),
                            target,
                            slide,
                            Easing::Default,
                        ));
                        let thumb = thumb_off + (thumb_on - thumb_off) * t;
                        let thumb_color = fill_off.lerp_to_gamma(fill_on, t);
                        let stretch = (thumb.x - thumb.y).max(0.0);
                        let inset = (rect.height() + stretch) / 2.0;
                        let center = egui::pos2(
                            egui::lerp(rect.left() + inset..=rect.right() - inset, t),
                            rect.center().y,
                        );
                        // A thumb wider than tall is a pill (Luma's), one
                        // rounded less than half its side a rounded square
                        // (Sera's); a round one stays a circle, whose
                        // tessellation a pill's would not match.
                        if stretch > 0.0 {
                            painter.rect_filled(
                                egui::Rect::from_center_size(center, thumb),
                                thumb.y / 2.0,
                                thumb_color,
                            );
                        } else if f32::from(radius) >= thumb.x / 2.0 {
                            painter.circle_filled(center, thumb.x / 2.0, thumb_color);
                        } else {
                            painter.rect_filled(
                                egui::Rect::from_center_size(center, thumb),
                                radius,
                                thumb_color,
                            );
                        }
                    });
                })
                .hit_outset(outset)
                .open_focus(autofocus.open_focus())
                .draw(move |app, ui| {
                    let response = described(ui, Role::Switch, Some(mark), &name, &tooltip);
                    validity.describe(ui.ctx(), response.id);
                    autofocus.apply(ui.ctx(), &response);
                    if response.clicked() {
                        on_press(app, ui.ctx());
                    }
                    on_response.run(app, &response);
                });
            };
            place(b, Node::Label, face, control, row, on_toggle, build_track);
        });
    }
}

/// TODO(prose): the anatomy of a switch: shadcn's `switch`.
///
/// TODO(prose): the keys its rules see: the size (shadcn's `data-size`),
/// `aria-checked` (shadcn's `data-checked`) and `aria-disabled`. The thumb is
/// painted, sliding between its two places: its rules give the size and fill
/// it is painted at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Part {
    /// TODO(prose): the track.
    Root,
    /// TODO(prose): the thumb.
    Thumb,
}

impl crate::sheet::Part for Part {
    const SOURCE: &'static str = "switch.tsx";

    fn slot(self) -> &'static str {
        match self {
            Self::Root => "switch",
            Self::Thumb => "switch-thumb",
        }
    }
}

impl Part {
    /// TODO(prose): the keys of a switch of `size` and its thumb, on if `mark` is, for [`Builder::part`](crate::Builder::part).
    ///
    /// ```
    /// use eggshell_ui::contract::Size;
    /// use eggshell_ui::owned::{Enablement, Mark, switch::Part};
    ///
    /// let keys = Part::keys(Size::DEFAULT, Mark::Off, Enablement::Enabled);
    /// assert_eq!(keys.len(), 1);
    /// ```
    pub fn keys(
        size: crate::contract::Size,
        mark: super::Mark,
        enablement: super::Enablement,
    ) -> Vec<crate::sheet::Key> {
        super::field::choice_keys(size, mark, enablement)
    }
}

impl<'b, 'f, A: 'static> crate::Builder<'b, 'f, A> {
    /// A switch labelled `label` that shows `current`: a `bool`, or with
    /// [`values`](super::two_valued::TwoValued::values) any two-valued type. Assistive
    /// technology sees a `Role::Switch`.
    pub fn switch<K: crate::Key, T: Copy + PartialEq + 'static>(
        &mut self,
        key: K,
        label: impl Into<String>,
        current: T,
    ) -> Chain<'_, 'f, A, T> {
        TwoValued::new(
            Checkable::new(self.reborrow(), key, Some(label.into()), Track::default()),
            current,
        )
    }

    /// A switch without a label.
    pub fn switch_unlabeled<K: crate::Key, T: Copy + PartialEq + 'static>(
        &mut self,
        key: K,
        current: T,
    ) -> Chain<'_, 'f, A, T> {
        TwoValued::new(
            Checkable::new(self.reborrow(), key, None, Track::default()),
            current,
        )
    }
}
