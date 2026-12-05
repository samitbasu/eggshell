//! Where the content follows a touch drag to, between the whole points the
//! finger is reported in.

use core::time::Duration;

use egui::Vec2;

use crate::finite::clamp_vec2;

/// How finely eframe reports a touch: web-sys reads `Touch::client_y` as an
/// integer, so a browser's thirds of a point arrive as whole points, and a
/// slow drag of 1.3 points a frame as steps of 1, 1, 2.
const REPORTED_STEP: f32 = 1.0;

/// How far back the finger's motion is fitted: about nine moves at 60 Hz.
/// Shorter lets the steps through; longer lags a finger that speeds up.
const WINDOW: Duration = Duration::from_millis(150);

/// How far the content may be from egui's offset: a report and a half, so
/// that it can lead a move by up to two frames. Half a report, the
/// report's rounding alone, eats the lead.
const LEEWAY: f32 = 1.5 * REPORTED_STEP;

/// How far past the last move the line is followed, as frames come without
/// one: two frames. A browser's moves and its animation frames are each
/// about 60 Hz but drift in phase, so a frame without a move, then one with
/// two, would otherwise draw the content still, then two steps at once.
const AHEAD: Duration = Duration::from_millis(34);

/// How long the content then takes to come back from its lead to the line at
/// the last move, once the moves stop: a finger that stops is not overshot
/// for longer than a moment, and a move that is late or missing is not met
/// by a step back.
const SETTLE: Duration = Duration::from_millis(100);

/// The offsets egui moved a container's content to in a touch drag, each at
/// the time of the move that moved it there, over the last [`WINDOW`].
#[derive(Clone, Debug)]
pub(crate) struct TouchPath {
    /// Oldest first.
    earlier: Vec<(Duration, Vec2)>,
    latest: (Duration, Vec2),
    now: Duration,
}

impl TouchPath {
    pub(crate) fn starting(at: Duration, offset: Vec2) -> Self {
        Self {
            earlier: Vec::new(),
            latest: (at, offset),
            now: at,
        }
    }

    /// The frame the content is laid out for is at `now`.
    pub(crate) fn at(&mut self, now: Duration) {
        self.now = now;
    }

    /// Whether the next frame may draw the content elsewhere on the line
    /// than this one, without a move: eframe paints the frame after an event
    /// but not the one after that, which would show this one's offset again.
    pub(crate) fn leads(&self) -> bool {
        self.now.saturating_sub(self.latest.0) < AHEAD + SETTLE
    }

    /// How far past the last move the line is read at `now`: up to
    /// [`AHEAD`], then back to the last move over [`SETTLE`].
    fn ahead(&self) -> f32 {
        let since = self.now.saturating_sub(self.latest.0);
        if since <= AHEAD {
            return since.as_secs_f32();
        }
        let back = since.saturating_sub(AHEAD).as_secs_f32() / SETTLE.as_secs_f32();
        AHEAD.as_secs_f32() * (1.0 - back).max(0.0)
    }

    pub(crate) fn push(&mut self, at: Duration, offset: Vec2) {
        self.earlier
            .push(std::mem::replace(&mut self.latest, (at, offset)));
        self.earlier
            .retain(|&(then, _)| at.saturating_sub(then) <= WINDOW);
    }

    /// The last move: when it came, and the offset it moved the content to.
    pub(crate) fn latest(&self) -> (Duration, Vec2) {
        self.latest
    }

    fn moves(&self) -> impl Iterator<Item = (Duration, Vec2)> + '_ {
        self.earlier.iter().copied().chain([self.latest])
    }

    /// Where the content follows the finger to while egui has it at
    /// `reported`: on the line fitted through the path's moves, a little past
    /// the last as [`Self::ahead`] says, and never further from `reported`
    /// than [`LEEWAY`].
    pub(crate) fn followed(&self, reported: Vec2) -> Vec2 {
        let leeway = Vec2::splat(LEEWAY);
        clamp_vec2(self.fitted(), reported - leeway, reported + leeway)
    }

    /// The least-squares line through the moves, [`Self::ahead`] past the
    /// last.
    fn fitted(&self) -> Vec2 {
        let (last, _) = self.latest;
        let before = |then: Duration| -last.saturating_sub(then).as_secs_f32();
        let count = self.moves().count() as f32;
        let mean_time = self.moves().map(|(then, _)| before(then)).sum::<f32>() / count;
        let mean = self
            .moves()
            .fold(Vec2::ZERO, |sum, (_, offset)| sum + offset)
            / count;
        let (spread, covariance) =
            self.moves()
                .fold((0.0, Vec2::ZERO), |(spread, covariance), (then, offset)| {
                    let time = before(then) - mean_time;
                    (spread + time * time, covariance + (offset - mean) * time)
                });
        if spread <= 0.0 {
            return mean;
        }
        mean + covariance / spread * (self.ahead() - mean_time)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_micros(16_667);

    fn path(offsets: impl IntoIterator<Item = f32>) -> TouchPath {
        let mut offsets = offsets.into_iter().enumerate().map(|(at, y)| {
            let frames = u32::try_from(at).expect("a short path");
            (FRAME * frames, Vec2::new(0.0, y))
        });
        let (at, first) = offsets.next().expect("a move");
        let mut path = TouchPath::starting(at, first);
        for (at, offset) in offsets {
            path.push(at, offset);
        }
        path
    }

    #[test]
    fn a_steady_finger_is_followed_exactly() {
        let followed = path((0..10).map(|frame| frame as f32 * 4.0));
        assert_eq!(followed.followed(Vec2::new(0.0, 36.0)).y, 36.0);
    }

    #[test]
    fn a_finger_that_has_not_moved_is_where_it_is_reported() {
        assert_eq!(path([7.0]).followed(Vec2::new(0.0, 7.0)).y, 7.0);
    }

    #[test]
    fn whole_point_steps_of_a_slow_finger_are_evened_out() {
        let finger = |frame: u32| frame as f32 * 4.0 / 3.0;
        let reported = |frame: u32| finger(frame).floor();
        let followed: Vec<f32> = (6..40)
            .map(|last| {
                path((0..=last).map(reported))
                    .followed(Vec2::new(0.0, reported(last)))
                    .y
            })
            .collect();
        for pair in followed.windows(2) {
            let step = pair[1] - pair[0];
            assert!(
                (step - 4.0 / 3.0).abs() < 0.3,
                "a step of {step} where the finger moved 4/3, reported as 1, 1, 2: {followed:?}"
            );
        }
    }

    #[test]
    fn the_content_stays_within_its_leeway_of_the_report() {
        let stopped = path([0.0, 10.0, 20.0, 30.0, 30.0]);
        let followed = stopped.followed(Vec2::new(0.0, 30.0)).y;
        assert!(
            (30.0..=30.0 + LEEWAY).contains(&followed),
            "a finger that stopped at 30 is followed to {followed}"
        );
    }

    /// Frames between moves draw a steady finger where it is by then, up to
    /// [`AHEAD`] past the last move, then take the lead back over
    /// [`SETTLE`] and stop asking for frames.
    #[test]
    fn frames_between_moves_lead_the_last_one_then_settle_back() {
        let mut steady = path((0..6).map(|frame| frame as f32 / 2.0));
        let (last, reported) = steady.latest();
        let at = |steady: &mut TouchPath, after: Duration| {
            steady.at(last + after);
            (steady.followed(reported).y, steady.leads())
        };
        let (on_move, leads) = at(&mut steady, Duration::ZERO);
        assert!(
            (on_move - 2.5).abs() < 1e-3 && leads,
            "{on_move} on the move"
        );
        // Half a point a frame: two frames on, it is a point further.
        let (ahead, leads) = at(&mut steady, AHEAD);
        assert!(
            (ahead - 2.5 - 0.5 * AHEAD.as_secs_f32() / FRAME.as_secs_f32()).abs() < 1e-3 && leads,
            "{ahead} two frames on"
        );
        let (later, leads) = at(&mut steady, AHEAD * 2);
        assert!(
            on_move < later && later < ahead && leads,
            "{later} while it settles"
        );
        let (settled, leads) = at(&mut steady, AHEAD + SETTLE);
        assert!(
            (settled - on_move).abs() < 1e-3 && !leads,
            "{settled}, asking for frames {leads}, once settled"
        );
    }

    #[test]
    fn moves_older_than_the_window_are_forgotten() {
        let long = path((0..20).map(|frame| frame as f32));
        let (last, _) = long.latest();
        let kept: Vec<_> = long.moves().collect();
        assert!(
            kept.iter()
                .all(|&(then, _)| last.saturating_sub(then) <= WINDOW),
            "moves kept: {kept:?}"
        );
        assert!(kept.len() > 2, "precondition: a line to fit");
    }
}
