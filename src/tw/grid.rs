//! Grid track lists and placement.

use taffy::geometry::{Line, MinMax};
use taffy::style::{
    GridPlacement, GridTemplateComponent, MaxTrackSizingFunction, MinTrackSizingFunction,
    RepetitionCount, TrackSizingFunction,
};
use taffy::style_helpers::{TaffyAuto as _, TaffyMaxContent as _, TaffyMinContent as _, repeat};

use super::{BoxTw, Tw};

/// One grid track: `48`, `1fr`, `minmax(0, 1fr)`, ...
///
/// ```
/// use eggshell_ui::{tw, Track};
/// let columns = tw().grid().grid_cols_tracks(&[
///     Track::px(48.0),
///     Track::minmax(Track::px(0.0), Track::fr(1.0)),
/// ]);
/// # let _ = columns;
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    min: Bound,
    max: Bound,
    repeat: Option<RepetitionCount>,
}

/// One bound of a track's size. Not taffy's own, which can point at a
/// `calc()` and so cannot be shared between threads, as a sheet's rules are.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Bound {
    Length(f32),
    Fr(f32),
    Auto,
    MinContent,
    MaxContent,
}

impl Bound {
    fn bits(self) -> [u64; 2] {
        match self {
            Self::Length(points) => [0, u64::from(points.to_bits())],
            Self::Fr(fraction) => [1, u64::from(fraction.to_bits())],
            Self::Auto => [2, 0],
            Self::MinContent => [3, 0],
            Self::MaxContent => [4, 0],
        }
    }
}

impl Track {
    /// The track, bit for bit: what a recorded rule compares and hashes.
    pub(crate) fn bits(&self) -> [u64; 5] {
        let [min_tag, min] = self.min.bits();
        let [max_tag, max] = self.max.bits();
        let repeat = match self.repeat {
            None => 0,
            Some(RepetitionCount::AutoFill) => 1,
            Some(RepetitionCount::AutoFit) => 2,
            Some(RepetitionCount::Count(count)) => 3 + u64::from(count),
        };
        [min_tag, min, max_tag, max, repeat]
    }

    fn sizing(self) -> TrackSizingFunction {
        let min = match self.min {
            Bound::Length(points) => MinTrackSizingFunction::length(points),
            // A track's minimum is never a share: `fr` and `minmax` take theirs from `auto`.
            Bound::Fr(_) | Bound::Auto => MinTrackSizingFunction::AUTO,
            Bound::MinContent => MinTrackSizingFunction::MIN_CONTENT,
            Bound::MaxContent => MinTrackSizingFunction::MAX_CONTENT,
        };
        let max = match self.max {
            Bound::Length(points) => MaxTrackSizingFunction::length(points),
            Bound::Fr(fraction) => MaxTrackSizingFunction::fr(fraction),
            Bound::Auto => MaxTrackSizingFunction::AUTO,
            Bound::MinContent => MaxTrackSizingFunction::MIN_CONTENT,
            Bound::MaxContent => MaxTrackSizingFunction::MAX_CONTENT,
        };
        MinMax { min, max }
    }

    /// A fixed length in points.
    pub fn px(points: f32) -> Self {
        Self::single(Bound::Length(points), Bound::Length(points))
    }

    /// A share of the free space.
    pub fn fr(fraction: f32) -> Self {
        Self::single(Bound::Auto, Bound::Fr(fraction))
    }

    /// Sized by its content and the free space.
    pub fn auto() -> Self {
        Self::single(Bound::Auto, Bound::Auto)
    }

    /// As narrow as its content allows.
    pub fn min_content() -> Self {
        Self::single(Bound::MinContent, Bound::MinContent)
    }

    /// As wide as its content wants.
    pub fn max_content() -> Self {
        Self::single(Bound::MaxContent, Bound::MaxContent)
    }

    /// `minmax(min, max)`: the minimum is taken from `min`'s lower bound and
    /// the maximum from `max`'s upper bound.
    pub fn minmax(min: Self, max: Self) -> Self {
        Self::single(min.min, max.max)
    }

    /// `repeat(auto-fill, <track>)`: as many columns (or rows) of `track` as
    /// fit, empty ones included, so that a partial last row keeps the size of
    /// the others. Needs a definite size on its axis.
    pub fn repeat_fill(track: Self) -> Self {
        track.repeated(RepetitionCount::AutoFill)
    }

    /// `repeat(auto-fit, <track>)`: like [`repeat_fill`](Self::repeat_fill),
    /// but tracks that hold no item collapse to nothing, so the others take
    /// their space.
    pub fn repeat_fit(track: Self) -> Self {
        track.repeated(RepetitionCount::AutoFit)
    }

    fn single(min: Bound, max: Bound) -> Self {
        Self {
            min,
            max,
            repeat: None,
        }
    }

    fn repeated(self, count: RepetitionCount) -> Self {
        Self {
            repeat: Some(count),
            ..self
        }
    }

    /// Whether the track is [`auto`](Self::auto), once.
    pub(crate) fn is_auto(&self) -> bool {
        *self == Self::auto()
    }

    /// Whether the track takes a share of the free space, or repeats.
    pub(crate) fn is_flexible(&self) -> bool {
        matches!(self.max, Bound::Fr(_)) || self.repeat.is_some()
    }

    /// `minmax(0, <fraction>fr)`: tracks that share space evenly.
    pub fn flex(fraction: f32) -> Self {
        Self::single(Bound::Length(0.0), Bound::Fr(fraction))
    }
}

pub(crate) fn template(tracks: &[Track]) -> Vec<GridTemplateComponent<String>> {
    tracks
        .iter()
        .map(|track| match track.repeat {
            None => GridTemplateComponent::Single(track.sizing()),
            Some(count) => repeat(count, vec![track.sizing()]),
        })
        .collect()
}

fn even(count: u16) -> Vec<GridTemplateComponent<String>> {
    vec![repeat(
        RepetitionCount::Count(count),
        vec![Track::flex(1.0).sizing()],
    )]
}

fn span(line: &mut Line<GridPlacement>, count: u16) {
    if !matches!(line.start, GridPlacement::Line(_)) {
        line.start = GridPlacement::Span(count);
    }
    line.end = GridPlacement::Span(count);
}

fn full(line: &mut Line<GridPlacement>) {
    line.start = GridPlacement::from_line_index(1);
    line.end = GridPlacement::from_line_index(-1);
}

/// The grid setters, on [`Tw`] and on [`BoxTw`]: a table for
/// [`tw_setters`](super::table::tw_setters) and the rules' recorder.
macro_rules! grid_table {
    ($($emit:ident)::+ $(, $mode:tt)*) => { $($emit)::+! { ($($mode),*)
        methods {
        /// `grid-cols-<count>`: `count` columns of `minmax(0, 1fr)`.
        #[cfg_attr(feature = "inspect", track_caller)]
        pub fn grid_cols(self, count: u16) -> Self as GridCols([u16]) {
            self.with_layout(|s| *s.grid_template_columns() = even(count))
        }

        /// `grid-rows-<count>`: `count` rows of `minmax(0, 1fr)`.
        #[cfg_attr(feature = "inspect", track_caller)]
        pub fn grid_rows(self, count: u16) -> Self as GridRows([u16]) {
            self.with_layout(|s| *s.grid_template_rows() = even(count))
        }

        /// An arbitrary column track list, as in `grid-cols-[48px_minmax(0,1fr)_...]`.
        #[cfg_attr(feature = "inspect", track_caller)]
        pub fn grid_cols_tracks(self, tracks: &[Track]) -> Self as GridColsTracks(Tracks) {
            self.with_layout(|s| *s.grid_template_columns() = template(tracks))
        }

        /// An arbitrary row track list.
        #[cfg_attr(feature = "inspect", track_caller)]
        pub fn grid_rows_tracks(self, tracks: &[Track]) -> Self as GridRowsTracks(Tracks) {
            self.with_layout(|s| *s.grid_template_rows() = template(tracks))
        }

        /// `grid-flow-row`: auto-placed items fill rows.
        #[cfg_attr(feature = "inspect", track_caller)]
        pub fn grid_flow_row(self) -> Self as GridFlowRow() {
            self.with_layout(|s| *s.grid_auto_flow() = taffy::GridAutoFlow::Row)
        }

        /// `grid-flow-col`: auto-placed items fill columns.
        #[cfg_attr(feature = "inspect", track_caller)]
        pub fn grid_flow_col(self) -> Self as GridFlowCol() {
            self.with_layout(|s| *s.grid_auto_flow() = taffy::GridAutoFlow::Column)
        }

        /// `grid-flow-dense`: back-fills holes, keeping the flow direction.
        #[cfg_attr(feature = "inspect", track_caller)]
        pub fn grid_flow_dense(self) -> Self as GridFlowDense() {
            self.with_layout(|s| {
                let flow = s.grid_auto_flow();
                *flow = match *flow {
                    taffy::GridAutoFlow::Row | taffy::GridAutoFlow::RowDense => {
                        taffy::GridAutoFlow::RowDense
                    }
                    taffy::GridAutoFlow::Column | taffy::GridAutoFlow::ColumnDense => {
                        taffy::GridAutoFlow::ColumnDense
                    }
                }
            })
        }

        #[doc = "Spans `count` columns (`col_span-<count>`)."]
        #[cfg_attr(feature = "inspect", track_caller)]
        pub fn col_span(self, count: u16) -> Self as ColSpan([u16]) {
            self.with_layout(|s| span(s.grid_column(), count))
        }

        #[doc = "Spans every column of the explicit grid."]
        #[cfg_attr(feature = "inspect", track_caller)]
        pub fn col_span_full(self) -> Self as ColSpanFull() {
            self.with_layout(|s| full(s.grid_column()))
        }

        #[doc = "Starts at grid line `line` (negative counts from the end)."]
        #[cfg_attr(feature = "inspect", track_caller)]
        pub fn col_start(self, line: i16) -> Self as ColStart([i16]) {
            self.with_layout(|s| s.grid_column().start = GridPlacement::from_line_index(line))
        }

        #[doc = "Ends at grid line `line` (negative counts from the end)."]
        #[cfg_attr(feature = "inspect", track_caller)]
        pub fn col_end(self, line: i16) -> Self as ColEnd([i16]) {
            self.with_layout(|s| s.grid_column().end = GridPlacement::from_line_index(line))
        }

        #[doc = "Spans `count` rows (`row_span-<count>`)."]
        #[cfg_attr(feature = "inspect", track_caller)]
        pub fn row_span(self, count: u16) -> Self as RowSpan([u16]) {
            self.with_layout(|s| span(s.grid_row(), count))
        }

        #[doc = "Spans every row of the explicit grid."]
        #[cfg_attr(feature = "inspect", track_caller)]
        pub fn row_span_full(self) -> Self as RowSpanFull() {
            self.with_layout(|s| full(s.grid_row()))
        }

        #[doc = "Starts at grid line `line` (negative counts from the end)."]
        #[cfg_attr(feature = "inspect", track_caller)]
        pub fn row_start(self, line: i16) -> Self as RowStart([i16]) {
            self.with_layout(|s| s.grid_row().start = GridPlacement::from_line_index(line))
        }

        #[doc = "Ends at grid line `line` (negative counts from the end)."]
        #[cfg_attr(feature = "inspect", track_caller)]
        pub fn row_end(self, line: i16) -> Self as RowEnd([i16]) {
            self.with_layout(|s| s.grid_row().end = GridPlacement::from_line_index(line))
        }
        }
    } };
}

pub(crate) use grid_table;

impl Tw {
    grid_table!(super::table::tw_setters);
}

impl BoxTw {
    grid_table!(super::table::tw_setters);
}

use taffy::style_helpers::TaffyGridLine as _;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tw::layout::tests::expect;
    use crate::tw::tw;
    use taffy::style::GridAutoFlow;
    use taffy::style_helpers::{flex, fr, length, minmax};

    #[test]
    fn tracks_map_to_taffy() {
        assert_eq!(
            Track::px(48.0).sizing(),
            length::<_, TrackSizingFunction>(48.0)
        );
        assert_eq!(Track::fr(2.0).sizing(), fr::<_, TrackSizingFunction>(2.0));
        assert_eq!(
            Track::flex(1.0).sizing(),
            flex::<_, TrackSizingFunction>(1.0)
        );
        assert_eq!(Track::auto().sizing(), TrackSizingFunction::AUTO);
        assert_eq!(
            Track::min_content().sizing(),
            TrackSizingFunction::MIN_CONTENT
        );
        assert_eq!(
            Track::max_content().sizing(),
            TrackSizingFunction::MAX_CONTENT
        );
        assert_eq!(
            Track::minmax(Track::px(0.0), Track::fr(1.0)).sizing(),
            minmax::<TrackSizingFunction>(length(0.0), fr(1.0))
        );
        assert_eq!(
            Track::flex(1.0),
            Track::minmax(Track::px(0.0), Track::fr(1.0))
        );
    }

    #[test]
    fn evenly_sized_columns() {
        expect(tw().grid_cols(3), |s| {
            s.grid_template_columns = taffy::style_helpers::evenly_sized_tracks(3)
        });
        expect(tw().grid_rows(2), |s| {
            s.grid_template_rows = taffy::style_helpers::evenly_sized_tracks(2)
        });
    }

    #[test]
    fn arbitrary_track_list() {
        let tracks = [
            Track::px(48.0),
            Track::minmax(Track::px(0.0), Track::fr(1.0)),
            Track::px(68.0),
            Track::px(73.6),
            Track::px(48.0),
            Track::px(20.0),
        ];
        expect(tw().grid_cols_tracks(&tracks), |s| {
            s.grid_template_columns = vec![
                GridTemplateComponent::Single(length(48.0)),
                GridTemplateComponent::Single(minmax(length(0.0), fr(1.0))),
                GridTemplateComponent::Single(length(68.0)),
                GridTemplateComponent::Single(length(73.6)),
                GridTemplateComponent::Single(length(48.0)),
                GridTemplateComponent::Single(length(20.0)),
            ]
        });
        expect(tw().grid_rows_tracks(&[Track::auto()]), |s| {
            s.grid_template_rows = vec![GridTemplateComponent::Single(TrackSizingFunction::AUTO)]
        });
    }

    #[test]
    fn flow() {
        expect(tw().grid_flow_col(), |s| {
            s.grid_auto_flow = GridAutoFlow::Column
        });
        expect(tw().grid_flow_row(), |s| {
            s.grid_auto_flow = GridAutoFlow::Row
        });
        expect(tw().grid_flow_dense(), |s| {
            s.grid_auto_flow = GridAutoFlow::RowDense
        });
        expect(tw().grid_flow_col().grid_flow_dense(), |s| {
            s.grid_auto_flow = GridAutoFlow::ColumnDense
        });
    }

    #[test]
    fn placement() {
        use taffy::style_helpers::{line, span};
        expect(tw().col_span(2), |s| {
            s.grid_column = Line {
                start: span(2),
                end: span(2),
            }
        });
        expect(tw().col_span_full(), |s| {
            s.grid_column = Line {
                start: line(1),
                end: line(-1),
            }
        });
        expect(tw().row_start(2).row_end(4), |s| {
            s.grid_row = Line {
                start: line(2),
                end: line(4),
            }
        });
    }

    #[test]
    fn a_definite_start_survives_a_span_in_either_order() {
        use taffy::style_helpers::{line, span};
        let want = |s: &mut taffy::Style| {
            s.grid_column = Line {
                start: line(2),
                end: span(3),
            }
        };
        expect(tw().col_start(2).col_span(3), want);
        expect(tw().col_span(3).col_start(2), want);
    }
}
