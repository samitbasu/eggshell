//! eggshell's own refinements of the shadcn look, which an app turns on.
//!
//! A [`Look`](crate::Look) draws the generated shadcn sheets as they are.
//! A refinement is a look eggshell's author prefers where it differs from
//! shadcn's; it is off unless the app names it in its preset's
//! [`refinements`](crate::theme::Shadcn::refinements), and
//! [`Refinements::eggshell`] turns on all of them. A refinement's rules are
//! written over the generated sheet, so an app's own rules still win.
//!
//! ```
//! use eggshell_ui::refine::{Refinement, Refinements};
//! use eggshell_ui::theme::{Shadcn, ShadcnStyle};
//!
//! let plain = Shadcn::new(ShadcnStyle::Vega);
//! assert_eq!(plain.tokens(egui::Theme::Light).refinements, Refinements::NONE);
//! let refined = plain.refinements(Refinements::eggshell());
//! assert!(refined.tokens(egui::Theme::Light).refinements.contains(Refinement::SplitterBand));
//! ```

use std::collections::BTreeSet;

use crate::sheet::Sheet;

/// One of eggshell's refinements of the shadcn look.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Refinement {
    /// A splitter lights up while hot (#53): under the pointer, with focus
    /// or while dragged, a band of `primary`/15 fills its hit area and its
    /// line turns `primary`, fading over 150 ms. shadcn's handle does not
    /// change.
    SplitterBand,
}

impl Refinement {
    /// Every refinement.
    const ALL: [Self; 1] = [Self::SplitterBand];

    fn write(self, sheet: &mut Sheet) {
        match self {
            Self::SplitterBand => crate::owned::splitter::write_band(sheet),
        }
    }
}

/// The refinements a look draws: none by default.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Refinements(BTreeSet<Refinement>);

impl Refinements {
    /// No refinement: shadcn's look as the generated sheets give it.
    pub const NONE: Self = Self(BTreeSet::new());

    /// Every refinement: eggshell's own look.
    pub fn eggshell() -> Self {
        Self(Refinement::ALL.into_iter().collect())
    }

    /// These refinements and `refinement`.
    #[must_use]
    pub fn with(mut self, refinement: Refinement) -> Self {
        self.0.insert(refinement);
        self
    }

    /// These refinements without `refinement`.
    #[must_use]
    pub fn without(mut self, refinement: Refinement) -> Self {
        self.0.remove(&refinement);
        self
    }

    /// Whether `refinement` is one of these.
    pub fn contains(&self, refinement: Refinement) -> bool {
        self.0.contains(&refinement)
    }

    /// Writes each refinement's rules into `sheet`, over what it holds.
    pub(crate) fn write(&self, sheet: &mut Sheet) {
        for refinement in &self.0 {
            refinement.write(sheet);
        }
    }
}
