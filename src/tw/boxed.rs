//! [`BoxTw`]: the classes a `has` rule may set.

use super::Tw;

/// TODO(prose): the classes of a [`has`](Tw::has) rule: layout and box paint,
/// and nothing that is text, behavior or state, so that a parent's rule about
/// what it contains cannot reach what its children inherit.
///
/// ```
/// use eggshell_ui::{Match, tw};
/// let field = tw().has(Match::slot("icon"), |b| b.pl(1.5));
/// ```
///
/// Text classes are not on it:
///
/// ```compile_fail
/// use eggshell_ui::{Match, tw};
/// let field = tw().has(Match::slot("icon"), |b| b.uppercase());
/// ```
#[derive(Clone, Debug)]
pub struct BoxTw(pub(super) Tw);

impl BoxTw {
    pub(super) fn blank() -> Self {
        Self(Tw::blank())
    }

    /// [`Tw::sourced_from`], for a `has` rule's body.
    #[cfg(feature = "inspect")]
    pub(crate) fn sourced_from(self, source: super::Source) -> Self {
        Self(self.0.sourced_from(source))
    }

    /// [`Tw::noted_at`], for a `has` rule's body.
    #[cfg(feature = "inspect")]
    pub(crate) fn noted_at(self, at: super::Source, set: impl FnOnce(Self) -> Self) -> Self {
        Self(self.0.noted_at(at, |t| set(Self(t)).0))
    }

    /// [`Tw::written`], for a `has` rule's body.
    #[cfg(feature = "inspect")]
    pub(crate) fn written(self, written: String, set: impl FnOnce(Self) -> Self) -> Self {
        Self(self.0.written(written, |t| set(Self(t)).0))
    }

    #[cfg_attr(feature = "inspect", track_caller)]
    pub(super) fn with_layout(self, set: impl FnOnce(&mut super::Layout<'_>)) -> Self {
        Self(self.0.with_layout(set))
    }

    #[cfg_attr(feature = "inspect", track_caller)]
    pub(super) fn spaced(self, set: impl FnOnce(&mut super::Layout<'_>)) -> Self {
        Self(self.0.spaced(set))
    }
}
