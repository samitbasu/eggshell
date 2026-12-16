//! The taffy types eggshell's public signatures name, so that an application
//! needs no `taffy` dependency of its own: a measure closure answers a
//! [`Size`], [`Measure::available`](crate::Measure::available) offers
//! [`AvailableSpace`], and `Tw::taffy_style`, with the `inspect` feature, is
//! a [`Style`]. The rest of taffy, such as the types of a `Style`'s fields, is
//! [`eggshell_ui::taffy`](crate::taffy), at the version eggshell is built
//! with.

pub use taffy::{AvailableSpace, Size, Style};
