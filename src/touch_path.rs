//! Where the content follows a touch drag to, between the whole points the
//! finger is reported in.

use core::time::Duration;

use egui::Vec2;

use crate::finite::clamp_vec2;

/// How finely eframe reports a touch: web-sys reads `Touch::client_y` as an
/// integer, so a browser's thirds of a point arrive as whole points, and a
/// slow drag of 1.3 points a frame as steps of 1, 1, 2.
const REPORTED_STEP: f32 = 1.0;

/// How far back the finger's motion is fitted: about five moves at 60 Hz.
/// Shorter lets the steps through; longer lags a finger that speeds up.
const WINDOW: Duration = Duration::from_millis(75);

/// The offsets egui moved a container's content to in a touch drag, each at
/// the time of the move that moved it there, over the last [`WINDOW`].
#[derive(Clone, Debug)]
pub(crate) struct TouchPath {
    /// Oldest first.
    earlier: Vec<(Duration, Vec2)>,
    latest: (Duration, Vec2),
}

impl TouchPath {
    pub(crate) fn starting(at: Duration, offset: Vec2) -> Self {
        Self {
            earlier: Vec::new(),
            latest: (at, offset),
        }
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
    /// `reported`: on the line fitted through the path's moves, at the last
    /// one, and never further from `reported` than the report rounds off.
    pub(crate) fn followed(&self, reported: Vec2) -> Vec2 {
        let half = Vec2::splat(REPORTED_STEP / 2.0);
        clamp_vec2(self.fitted(), reported - half, reported + half)
    }

    /// The least-squares line through the moves, at the time of the last.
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
        mean - covariance / spread * mean_time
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
    fn the_content_stays_within_half_a_step_of_the_report() {
        let stopped = path([0.0, 10.0, 20.0, 30.0, 30.0]);
        let followed = stopped.followed(Vec2::new(0.0, 30.0)).y;
        assert!(
            (30.0..=30.5).contains(&followed),
            "a finger that stopped at 30 is followed to {followed}"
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
