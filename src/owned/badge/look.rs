//! How badges and chips look.

use std::time::Duration;

use crate::contract::{BoxLook, Colors, Keyed, States, Variant};
use egui::Color32;

/// TODO(prose): the look of [`badge`](super::Ext::badge)s and
/// [`chip`](super::Ext::chip)s, one visual family: a chip is a badge
/// that takes input. Their box is the style's sheet's
/// [`Part`](super::Part)s.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Look {
    /// The variants the look defines; the default entry is the variant of a
    /// badge that names none. A badge draws only the `rest` colours; a chip
    /// draws every state and the focus ring.
    pub variants: Keyed<Variant, BoxLook>,
    /// How long a chip's state changes animate.
    pub transition: Duration,
}

impl Look {
    /// TODO(prose): a badge in the style's secondary colours, the accent's
    /// under the pointer, in 12 pt medium text.
    pub(crate) fn from_base(base: &crate::contract::Base<'_>) -> Self {
        let t = &base.tokens;
        let flat = |fill, text| Colors {
            fill,
            border: Color32::TRANSPARENT,
            text,
        };
        let look = BoxLook::new(States::new(
            flat(t.secondary, t.secondary_foreground),
            flat(t.accent, t.accent_foreground),
            t.background,
        ));
        Self {
            variants: Keyed::new(Variant::DEFAULT, look),
            transition: Duration::from_millis(150),
        }
    }
}
