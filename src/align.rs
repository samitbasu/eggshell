/// Where something sits along an axis: an overlay along the edge it is
/// placed against, a table cell's content in its column, or a row scrolled
/// into a viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
// Exhaustive: Radix's `align`: start, center or end.
pub enum Align {
    /// At the start: left or top.
    #[default]
    Start,
    /// Centered.
    Center,
    /// At the end: right or bottom.
    End,
}

impl Align {
    /// How far along the axis, from 0 at the start to 1 at the end.
    pub(crate) fn to_factor(self) -> f32 {
        match self {
            Self::Start => 0.0,
            Self::Center => 0.5,
            Self::End => 1.0,
        }
    }
}
