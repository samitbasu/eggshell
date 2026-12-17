//! How the Markdown widget looks.

use crate::Weight;
use crate::contract::{Em, LinkFocus};
use egui::Color32;

use super::parse::Level;

/// The space between a document's blocks and its rich text, which
/// [`Typeset`](super::Typeset) derives for the widget as it builds. The
/// blocks' own look is the sheet's, on [`Part`](super::Part).
///
/// Lengths are in Tailwind spacing units (a unit is 4 points), as [`Tw`](crate::Tw)'s
/// spacing classes take them.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Look {
    /// Space above every block but the first, outside lists.
    pub block_gap: f32,
    /// Space above a paragraph that follows a heading, in place
    /// of `block_gap`.
    pub after_heading: f32,
    /// Space above a thematic break (`---`), in place of
    /// `block_gap`.
    pub rule_gap: f32,
    /// Space above each level's headings, `#` first.
    pub headings: [HeadingFlow; 6],
    /// Space between a list item's blocks.
    pub item_gap: f32,
    /// The document's links and inline code, over the page's
    /// [`RichTextLook`](crate::contract::RichTextLook).
    pub rich: RichLook,
    /// The colours of highlighted code, in the tokens' theme.
    pub syntax: super::syntax::SyntaxColors,
}

/// A document's links and inline code. Lengths are in points.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct RichLook {
    pub link: Color32,
    pub link_underline: Color32,
    pub link_weight: Weight,
    pub link_focus: LinkFocus,
    /// A heading that links to itself.
    pub anchor: HeadingAnchor,
    /// Behind inline code.
    pub code_fill: Color32,
    pub code_radius: u8,
    /// Inline code's size, relative to the text around it.
    pub code_size: Em,
    pub code_padding_x: f32,
    pub code_padding_y: f32,
}

/// How a heading that links to itself shows it, under the pointer: its
/// text underlined and a `#` after it. Lengths are in points.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct HeadingAnchor {
    /// The underline's top below the baseline.
    pub underline_offset: f32,
    /// The space before the `#`.
    pub marker_gap: f32,
    /// The colour of the `#`.
    pub marker: Color32,
}

impl Look {
    /// Lays this document's rich text over the page's look.
    pub(super) fn over_page(&self, page: &mut crate::Look) {
        let look = &self.rich;
        let rich = &mut page.rich;
        rich.link = look.link;
        rich.link_underline = Some(look.link_underline);
        rich.link_weight = look.link_weight;
        rich.link_focus = look.link_focus.clone();
        rich.code.fill = look.code_fill;
        rich.code.radius = crate::contract::Radius::Points(look.code_radius);
        rich.code.size = look.code_size;
        rich.code.padding_x = crate::contract::Points::new(look.code_padding_x);
        rich.code.padding_y = crate::contract::Points::new(look.code_padding_y);
    }
}

/// The space above a heading.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct HeadingFlow {
    /// Space above the heading, in place of `block_gap`.
    pub margin_top: f32,
    /// Space above the heading when it follows another, in
    /// place of `margin_top`.
    pub after_heading: f32,
    /// Space above the heading when it follows a thematic
    /// break, in place of `margin_top`.
    pub after_rule: f32,
}

impl Look {
    /// The space above `level`'s headings.
    pub(super) fn heading(&self, level: Level) -> &HeadingFlow {
        let [h1, h2, h3, h4, h5, h6] = &self.headings;
        match level {
            Level::H1 => h1,
            Level::H2 => h2,
            Level::H3 => h3,
            Level::H4 => h4,
            Level::H5 => h5,
            Level::H6 => h6,
        }
    }
}
