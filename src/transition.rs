//! Time-based transitions with CSS reversal semantics.
//!
//! Egui's own `animate_*_with_time` advances by a per-frame step, which runs
//! slow whenever frames are slower than 60 fps. Here progress is a function
//! of `input.time`, so a transition lasts its duration at any frame rate.

use core::time::Duration;

use std::collections::HashMap;

use crate::kept::Handle;
use crate::nodes::Nodes;
use egui::{Context, Id, Pos2, Rect, Vec2};

use crate::continuity::{Interrupted, Slide, SlideId};
use crate::pipeline::PlacedNode;
use crate::tw::{Easing, Progress};

/// One transition in flight, from where the previous one left the value to
/// `target`.
#[derive(Clone, Copy)]
pub(crate) struct Transition {
    from: Progress,
    target: Progress,
    start: f64,
    duration: Duration,
}

impl Transition {
    pub(crate) fn settled(at: Progress, now: f64) -> Self {
        Self {
            from: at,
            target: at,
            start: now,
            duration: Duration::ZERO,
        }
    }

    fn from_start(now: f64, duration: Duration) -> Self {
        Self {
            from: Progress::START,
            target: Progress::END,
            start: now,
            duration,
        }
    }

    pub(crate) fn elapsed(&self, now: f64) -> Progress {
        let elapsed = (now - self.start).max(0.0) as f32;
        let total = self.duration.as_secs_f32();
        if total > 0.0 {
            Progress::new(elapsed / total)
        } else {
            Progress::END
        }
    }

    pub(crate) fn value(&self, now: f64, easing: Easing) -> Progress {
        Progress::new(
            easing
                .ease(self.elapsed(now))
                .lerp(self.from.into(), self.target.into()),
        )
    }

    /// This transition if it already heads for `target`, else retargeted.
    pub(crate) fn toward(self, target: Progress, now: f64, easing: Easing, full: Duration) -> Self {
        if self.target == target {
            self
        } else {
            self.retarget(target, now, easing, full)
        }
    }

    /// Where the transition started.
    pub(crate) fn from(&self) -> Progress {
        self.from
    }

    pub(crate) fn in_flight(&self, now: f64) -> bool {
        self.elapsed(now) < Progress::END
    }

    /// Retargets from the current value. As in CSS, a transition reversed
    /// mid-flight starts from where the value is and lasts only in proportion
    /// to the distance it has left to travel.
    fn retarget(&self, target: Progress, now: f64, easing: Easing, full: Duration) -> Self {
        let current = self.value(now, easing);
        let distance = (f32::from(target) - f32::from(current)).abs();
        Self {
            from: current,
            target,
            start: now,
            duration: Duration::try_from_secs_f32(full.as_secs_f32() * distance).unwrap_or(full),
        }
    }
}

/// `duration`, or zero where the style asks for no motion: egui's
/// `animation_time` of zero is "reduced motion", the one switch every eggshell
/// animation (state transitions, slides, presence, size) goes through.
pub(crate) fn allowed(ctx: &Context, duration: Duration) -> Duration {
    if ctx.global_style().animation_time == 0.0 {
        Duration::ZERO
    } else {
        duration
    }
}

/// TODO(prose): where a looping animation of `period` is now, as a fraction of
/// the period; `None` under reduced motion or with no period. Asks for the next
/// frame.
#[cfg_attr(
    not(any(feature = "skeleton", feature = "spinner", test)),
    expect(dead_code, reason = "only the skeleton and the spinner loop")
)]
pub(crate) fn cycle(ctx: &Context, period: Duration) -> Option<Progress> {
    let period = allowed(ctx, period);
    if period.is_zero() {
        return None;
    }
    ctx.request_repaint();
    Some(phase_at(ctx.input(|input| input.time), period))
}

/// How far into a repeating `period` it is `time` seconds after the clock
/// started.
#[cfg_attr(
    not(any(feature = "skeleton", feature = "spinner", test)),
    expect(dead_code, reason = "only the skeleton and the spinner loop")
)]
fn phase_at(time: f64, period: Duration) -> Progress {
    let period = period.as_secs_f64();
    if period <= 0.0 {
        return Progress::START;
    }
    Progress::new((time / period).rem_euclid(1.0) as f32)
}

/// The value of the transition keyed by `id` towards `target`
/// ([`Progress::START`] or [`Progress::END`]) over `duration`, eased.
///
/// A transition seen for the first time is already at its target. Repaints
/// are requested while it is in flight and not after it settles.
pub(crate) fn animate(
    ctx: &Context,
    id: Id,
    target: Progress,
    duration: Duration,
    easing: Easing,
) -> Progress {
    let duration = allowed(ctx, duration);
    if duration.is_zero() {
        return target;
    }
    let now = ctx.input(|input| input.time);
    let previous = ctx
        .data(|data| data.get_temp::<Transition>(id))
        .unwrap_or(Transition::settled(target, now));
    let transition = previous.toward(target, now, easing, duration);
    ctx.data_mut(|data| data.insert_temp(id, transition));
    if transition.in_flight(now) {
        ctx.request_repaint();
    }
    transition.value(now, easing)
}

/// How far a node whose layout position moved is still painted from it.
#[derive(Clone, Copy)]
struct Tracked {
    /// The node's position within its parent in the previous frame's layout.
    relative: Vec2,
    /// Where the node was painted, relative to its layout, when it last moved.
    start: Vec2,
    progress: Transition,
    /// The slide this one interrupted, where the retarget found it.
    interrupted: Option<Interrupted>,
    /// Its place among the animated children of its parent.
    rank: usize,
}

impl Tracked {
    fn offset(&self, now: f64, easing: Easing) -> Vec2 {
        self.start * (1.0 - f32::from(self.progress.value(now, easing)))
    }
}

/// The place of each animated node among the animated children of its
/// parent.
fn ranks(nodes: &Nodes) -> HashMap<Id, usize> {
    let mut ranks = HashMap::new();
    let mut parents: Vec<(usize, usize)> = Vec::new();
    for (index, node) in nodes.iter().enumerate() {
        while parents.last().is_some_and(|&(end, _)| end <= index) {
            parents.pop();
        }
        if let (Some(_), Some(id)) = (node.interaction.variants.animate_layout(), node.id())
            && let Some((_, children)) = parents.last_mut()
        {
            ranks.insert(id, *children);
            *children += 1;
        }
        parents.push((node.end, 0));
    }
    ranks
}

/// The animated nodes of the last frame drawn into one `Ui`, and the area
/// they were laid out in.
#[derive(Clone)]
pub(crate) struct Tracking {
    area: Rect,
    time: f64,
    nodes: HashMap<Id, Tracked>,
}

impl Default for Tracking {
    fn default() -> Self {
        Self {
            area: Rect::NOTHING,
            time: 0.0,
            nodes: HashMap::new(),
        }
    }
}

/// Moves the painting of nodes with an `animate_layout` from where the
/// previous frame laid them out to where this one does.
///
/// A node's position is taken within its parent's rect, so a parent that
/// moves carries its children along and they animate only for their own
/// moves. Nodes not seen this frame are forgotten when it ends.
pub(crate) struct LayoutAnimation {
    ctx: Context,
    kept: Handle,
    now: f64,
    previous: HashMap<Id, Tracked>,
    current: HashMap<Id, Tracked>,
    ranks: HashMap<Id, usize>,
    area: Rect,
    reach: f32,
    /// Whether a layout move starts a slide.
    starts_slides: bool,
}

impl LayoutAnimation {
    /// Starts a frame laid out in the area of `nodes`. When that is not the
    /// previous frame's size, the window was resized (an area that only moves,
    /// as a scrolled one does, is not a resize): a move starts a slide only for
    /// a node whose place among its siblings changed, and the slides in flight
    /// in the previous frame go on, retargeted from where they are painted like
    /// any interrupted move.
    pub(crate) fn begin(ctx: &Context, kept: &Handle, nodes: &Nodes) -> Self {
        let area = nodes.get(0).map_or(Rect::NOTHING, PlacedNode::rect);
        let ranks = ranks(nodes);
        let before = kept.with(|kept| kept.animation.clone());
        let now = ctx.input(|input| input.time);
        let mut previous = before.nodes;
        if before.area.size() != area.size() {
            previous.retain(|id, tracked| {
                tracked.progress.elapsed(before.time) < Progress::END
                    || ranks.get(id).is_some_and(|&rank| rank != tracked.rank)
            });
        }
        Self {
            ctx: ctx.clone(),
            kept: kept.clone(),
            now,
            previous,
            current: HashMap::new(),
            ranks,
            area,
            reach: 0.0,
            starts_slides: true,
        }
    }

    /// Sets whether a node whose layout moved this frame slides from where it
    /// was. A frame with a size animation in flight moves nodes by layout
    /// itself, smoothly, so they follow it: a slide on top would lag the
    /// motion and start anew every frame.
    pub(crate) fn starts_slides(mut self, starts_slides: bool) -> Self {
        self.starts_slides = starts_slides;
        self
    }

    /// Notes how far from its layout this frame leaves each animated node of
    /// `nodes` painted: from where the previous frame painted it. A node
    /// whose layout is outside a clip by more than the farthest of them
    /// cannot be painted inside it.
    pub(crate) fn anticipate(&mut self, nodes: &Nodes) {
        let mut parents: Vec<(usize, Pos2)> = Vec::new();
        let mut reach: f32 = 0.0;
        for (index, node) in nodes.iter().enumerate() {
            while parents.last().is_some_and(|&(end, _)| end <= index) {
                parents.pop();
            }
            let min = node.rect().min;
            let variants = &node.interaction.variants;
            if let (Some(_), Some(id)) = (variants.animate_layout(), node.id())
                && let Some(previous) = self.previous.get(&id)
            {
                let relative = min - parents.last().map_or(min, |&(_, parent)| parent);
                let painted = previous.relative + previous.offset(self.now, variants.easing());
                reach = reach.max((painted - relative).length());
            }
            parents.push((node.end, min));
        }
        self.reach = reach;
    }

    /// The farthest [`anticipate`](Self::anticipate) found.
    pub(crate) fn slide_reach(&self) -> f32 {
        self.reach
    }

    /// How far to paint the node `id` from its layout, at `relative` to its
    /// parent's rect, for `duration` along `easing`.
    pub(crate) fn offset(
        &mut self,
        id: Id,
        relative: Vec2,
        duration: Duration,
        easing: Easing,
    ) -> Vec2 {
        let now = self.now;
        let duration = allowed(&self.ctx, duration);
        let rank = self.ranks.get(&id).copied().unwrap_or_default();
        let tracked = match self.previous.get(&id) {
            Some(previous) if previous.relative == relative || !self.starts_slides => Tracked {
                relative,
                rank,
                ..*previous
            },
            Some(previous) => Tracked {
                relative,
                rank,
                start: previous.relative + previous.offset(now, easing) - relative,
                progress: Transition::from_start(now, duration),
                interrupted: Some(Interrupted {
                    start: previous.start,
                    progress: previous.progress.value(now, easing),
                }),
            },
            None => Tracked {
                relative,
                rank,
                start: Vec2::ZERO,
                progress: Transition::settled(Progress::END, now),
                interrupted: None,
            },
        };
        self.current.insert(id, tracked);
        if tracked.progress.elapsed(now) < Progress::END {
            self.ctx.request_repaint();
        }
        tracked.offset(now, easing)
    }

    /// The state of the slide of `id` drawn this frame, with the node's whole
    /// paint offset from its layout, `offset`.
    pub(crate) fn slide(&self, id: Id, easing: Easing, offset: Vec2) -> Option<Slide> {
        let tracked = self.current.get(&id)?;
        Some(Slide {
            id: SlideId::new(tracked.progress.start),
            start: tracked.start,
            progress: tracked.progress.value(self.now, easing),
            interrupted: tracked.interrupted,
            offset,
        })
    }

    pub(crate) fn finish(self) {
        let nodes = self.current;
        let area = self.area;
        self.kept.with(|kept| {
            kept.animation = Tracking {
                area,
                time: self.now,
                nodes,
            };
        });
    }
}

#[cfg(test)]
mod tracking_tests {
    use crate::theme::{Shadcn, ShadcnStyle};
    use crate::{LayoutState, Problem, SharedLook, tw};
    use core::time::Duration;

    const SLIDE: Duration = Duration::from_millis(1000);

    fn tracked(layout: &LayoutState) -> usize {
        layout.kept().with(|kept| kept.animation.nodes.len())
    }

    /// Builds, lays out and draws `keys` as animated rows, a frame each.
    fn frame(layout: &mut LayoutState, ctx: &egui::Context, keys: &[u32]) {
        ctx.run_ui(egui::RawInput::default(), |ui| {
            layout
                .build(ui.ctx(), |b| {
                    for &key in keys {
                        b.div_with_key(
                            key,
                            tw().w_px(100.0).h_px(30.0).animate_layout(SLIDE),
                            |_| {},
                        );
                    }
                })
                .layout(ui.max_rect())
                .draw(&mut (), ui);
        })
        .drop_without_applying_deltas();
    }

    fn layout() -> LayoutState {
        LayoutState::new(&SharedLook::new(Shadcn::new(ShadcnStyle::ALL[0])))
    }

    #[test]
    fn animating_an_anonymous_node_is_ignored_and_reported() {
        let mut layout = layout();
        let ctx = egui::Context::default();
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .drop_without_applying_deltas();
        layout.build::<()>(&ctx, |b| {
            b.div(tw().animate_layout(SLIDE), |_| {});
        });
        assert!(
            crate::report::reports(&ctx)
                .iter()
                .any(|report| report.problem == Problem::NeedsIdentity)
        );
        assert_eq!(tracked(&layout), 0);
    }

    #[test]
    fn nodes_that_are_no_longer_built_are_forgotten() {
        let mut layout = layout();
        let ctx = egui::Context::default();
        for _ in 0..3 {
            frame(&mut layout, &ctx, &[1, 2, 3]);
        }
        assert_eq!(tracked(&layout), 3);
        frame(&mut layout, &ctx, &[1]);
        assert_eq!(tracked(&layout), 1);
    }
}

#[cfg(test)]
mod cycle_tests {
    use super::*;
    use egui::RawInput;

    fn phase(time: f64, animation_time: f32, period: Duration) -> (Option<Progress>, bool) {
        let ctx = Context::default();
        ctx.global_style_mut(|style| style.animation_time = animation_time);
        let frame = |seen: &mut Option<Progress>| {
            let mut output = ctx.run_ui(
                RawInput {
                    time: Some(time),
                    ..RawInput::default()
                },
                |_| *seen = cycle(&ctx, period),
            );
            output.textures_delta.clear();
            output
                .viewport_output
                .values()
                .any(|viewport| viewport.repaint_delay.is_zero())
        };
        let mut seen = None;
        for _ in 0..3 {
            frame(&mut seen);
        }
        let repainted = frame(&mut seen);
        (seen, repainted)
    }

    fn at(progress: Option<Progress>) -> f32 {
        progress.map_or(-1.0, f32::from)
    }

    const SECOND: Duration = Duration::from_secs(1);

    #[test]
    fn a_cycle_takes_one_period() {
        assert_eq!(f32::from(phase_at(0.0, SECOND)), 0.0);
        assert!((f32::from(phase_at(0.25, SECOND)) - 0.25).abs() < 1e-6);
        assert!((f32::from(phase_at(1.5, SECOND)) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn a_zero_period_stands_at_the_start() {
        assert_eq!(f32::from(phase_at(12.3, Duration::ZERO)), 0.0);
    }

    #[test]
    fn a_running_cycle_reports_its_phase_and_asks_for_the_next_frame() {
        let (progress, repainted) = phase(0.5, 1.0 / 12.0, SECOND);
        assert!((at(progress) - 0.5).abs() < 1e-6);
        assert!(repainted);
    }

    #[test]
    fn reduced_motion_has_no_cycle_and_asks_for_nothing() {
        let (progress, repainted) = phase(0.5, 0.0, SECOND);
        assert_eq!(progress, None);
        assert!(!repainted);
    }

    #[test]
    fn no_period_has_no_cycle_and_asks_for_nothing() {
        let (progress, repainted) = phase(0.5, 1.0 / 12.0, Duration::ZERO);
        assert_eq!(progress, None);
        assert!(!repainted);
    }
}
