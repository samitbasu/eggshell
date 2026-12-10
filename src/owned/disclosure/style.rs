//! How section headers and disclosure buttons look.

use crate::{Angle, Icon, SwappingIcon, TurningIcon, icons};

/// TODO(prose): the look of [`section`](super::SectionExt::section) headers
/// and [`disclosure`](super::Ext::disclosure) buttons, one
/// family: the button is a section header's chevron on its own. Lengths are
/// in points.
///
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Style {
    /// A section header's chevron.
    pub section: SwappingIcon,
    /// A disclosure button's chevron.
    pub tree: TurningIcon,
}

impl Style {
    /// TODO(prose): headers in the style's text, medium, with a muted
    /// `chevron-down` trailing a section's title that is `chevron-up` while
    /// the section is open, and a
    /// `chevron-right` that turns down in a disclosure button.
    pub(crate) fn shadcn() -> Self {
        Self {
            section: SwappingIcon::new(
                Icon::new(icons::CHEVRON_DOWN),
                Icon::new(icons::CHEVRON_UP),
            ),
            tree: TurningIcon::new(Icon::new(icons::CHEVRON_RIGHT), Angle::degrees(90.0)),
        }
    }
}
