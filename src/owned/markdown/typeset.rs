//! shadcn/typeset's parameters, and the Markdown look they generate.
//!
//! Every ratio and multiple is typeset.css's (shadcn-ui/ui,
//! `apps/v4/app/(app)/(typeset)/typeset.css`), copied, not tuned. A length
//! there in `em` is of the element's own font size, which is why the file
//! divides some margins by the element's size ratio; each length here is
//! that `em` resolved to points.

use crate::contract::{Em, Focus, LinkFocus, Points};
use crate::rule::{RuleTw, k};
use crate::{Opacity, TextSpec, Tracking, Weight};
use egui::FontFamily;

use super::look::{HeadingAnchor, HeadingFlow, Look, RichLook};
use super::syntax::SyntaxColors;
use super::{Level, Part};
use crate::owned::table;
use crate::sheet::Key as SheetKey;
use crate::sheet::{Sheet, When, when};
use crate::theme::Tokens;

/// TODO(prose): shadcn/typeset's parameters, from which the rest of a
/// document's look is derived. The defaults are shadcn's.
///
/// ```
/// use eggshell_ui::contract::{Em, Points};
/// use eggshell_ui::owned::markdown::{LineLength, Typeset};
///
/// let mut reading = Typeset::default();
/// reading.size = Points::new(18.0);
/// reading.leading = Em::new(1.9);
/// reading.flow = Em::new(2.0);
/// reading.line_length = LineLength::Ch70;
/// assert_eq!(reading.line_width(), 33.0 * 18.0);
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Typeset {
    /// TODO(prose): the family of body text.
    pub body: FontFamily,
    /// TODO(prose): the family of headings; `None` is the body's.
    pub heading: Option<FontFamily>,
    /// TODO(prose): the family of code.
    pub mono: FontFamily,
    /// TODO(prose): the size of body text.
    pub size: Points,
    /// TODO(prose): the line height of body text, in `em` of its size.
    pub leading: Em,
    /// TODO(prose): the space between blocks, in `em` of the body size.
    pub flow: Em,
    /// TODO(prose): the line length.
    pub line_length: LineLength,
    /// TODO(prose): larger text on a narrow screen; `None` keeps `size`
    /// at every width.
    pub narrow: Option<Narrow>,
}

/// TODO(prose): shadcn/typeset's larger body text below a viewport width:
/// `.typeset { font-size: calc(var(--typeset-size) * 1.125); @media
/// (min-width: 48rem) { font-size: var(--typeset-size) } }`. Everything else
/// is in `em`, so it follows. The width is the viewport's, as a media query
/// measures it, not the document's.
#[derive(Clone, Copy, Debug, PartialEq)]
// Exhaustive: a breakpoint and a scale.
pub struct Narrow {
    /// TODO(prose): the viewport width below which the text is larger.
    pub below: Points,
    /// TODO(prose): the body size there, as a multiple of `size`.
    pub scale: f32,
}

impl Narrow {
    /// shadcn's: ×1.125 below 48rem (768 points).
    pub const SHADCN: Self = Self {
        below: Points::new(768.0),
        scale: 1.125,
    };
}

impl Default for Typeset {
    fn default() -> Self {
        Self {
            body: FontFamily::Proportional,
            heading: None,
            mono: FontFamily::Monospace,
            size: Points::new(15.0),
            leading: Em::new(1.75),
            flow: Em::new(1.25),
            line_length: LineLength::Ch80,
            narrow: Some(Narrow::SHADCN),
        }
    }
}

/// TODO(prose): shadcn's line lengths. Each is a width in `em` of the body
/// size, as shadcn's builder sets it, not a count of characters measured.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum LineLength {
    /// TODO(prose)
    Ch60,
    /// TODO(prose)
    Ch70,
    /// TODO(prose)
    #[default]
    Ch80,
    /// TODO(prose)
    Ch90,
}

impl LineLength {
    /// The width, in `em` of the body size.
    pub fn ems(self) -> f32 {
        match self {
            Self::Ch60 => 28.0,
            Self::Ch70 => 33.0,
            Self::Ch80 => 37.0,
            Self::Ch90 => 42.0,
        }
    }
}

/// Points in a Tailwind spacing unit, which the widget's spacing is in.
const UNIT: f32 = 4.0;

/// The attribute of a document's tables, which its table rules are under.
pub(super) const TABLE: (&str, &str) = ("markdown", "true");

/// The attribute the narrow look's rules are under.
const NARROW: (&str, &str) = ("viewport", "narrow");

/// Which viewport a set of the parts' rules is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Viewport {
    Any,
    Narrow,
}

impl Viewport {
    fn when(self, when: When) -> When {
        match self {
            Self::Any => when,
            Self::Narrow => when.attr(NARROW.0, NARROW.1),
        }
    }

    /// The attribute a document's table says in this viewport.
    pub(super) fn attr(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Any => None,
            Self::Narrow => Some(NARROW),
        }
    }

    /// The keys a document's nodes say in this viewport.
    pub(super) fn keys(self) -> &'static [SheetKey] {
        match self {
            Self::Any => &[],
            Self::Narrow => &[SheetKey::Attr(NARROW.0, NARROW.1)],
        }
    }
}

/// A code block's size, in `em` of the body.
const CODE: f32 = 0.875;

/// Inline code's size, in `em` of the text around it.
const INLINE_CODE: f32 = 0.85;

/// One heading's row of typeset.css.
struct Heading {
    /// `font-size`, in `em` of the body.
    size: f32,
    /// `line-height`, as a multiple of the heading's size.
    leading: f32,
    weight: Weight,
    /// `margin-block-start`, in flows of the heading's own `em`.
    flows: f32,
    minor: Minor,
}

/// Whether a heading is one of the two typeset.css mutes.
#[derive(Clone, Copy, PartialEq)]
enum Minor {
    No,
    Muted,
    /// h6's: also uppercase and tracked out.
    Small,
}

/// h1 to h6.
const HEADINGS: [Heading; 6] = [
    Heading {
        size: 1.75,
        leading: 1.3,
        weight: Weight::SemiBold,
        flows: 1.0,
        minor: Minor::No,
    },
    Heading {
        size: 1.25,
        leading: 1.4,
        weight: Weight::SemiBold,
        flows: 1.4,
        minor: Minor::No,
    },
    Heading {
        size: 1.125,
        leading: 1.45,
        weight: Weight::SemiBold,
        flows: 1.0,
        minor: Minor::No,
    },
    Heading {
        size: 1.0,
        leading: 1.5,
        weight: Weight::SemiBold,
        flows: 1.0,
        minor: Minor::No,
    },
    // `calc(var(--typeset-flow) / 0.875)`: one flow of the body.
    Heading {
        size: 0.875,
        leading: 1.5,
        weight: Weight::Medium,
        flows: 1.0 / 0.875,
        minor: Minor::Muted,
    },
    Heading {
        size: 0.8125,
        leading: 1.5,
        weight: Weight::Medium,
        flows: 1.0 / 0.8125,
        minor: Minor::Small,
    },
];

impl Typeset {
    /// TODO(prose): the width of the line, in points, for the layout around
    /// the document to cap it at: typeset leaves the width to the layout.
    pub fn line_width(&self) -> f32 {
        self.line_length.ems() * f32::from(self.size)
    }

    /// TODO(prose): the Markdown widget's look in `style`: its parts' rules
    /// in `style`'s sheet, at the layer it writes at, in place of the ones
    /// there, and this typeset as the one the widget spaces its blocks by.
    /// Every length and weight is derived from these parameters as
    /// typeset.css derives them, in the style's colours.
    pub fn apply(&self, look: &mut crate::Look) {
        self.write_rules(&mut look.sheet);
        look.markdown = self.clone();
    }

    /// One `em` of an element `ratio` times the body's size, in units.
    fn em(&self, ratio: f32) -> f32 {
        ratio * f32::from(self.size) / UNIT
    }

    /// The text of an element `ratio` times the body's size.
    fn text(&self, ratio: f32, leading: f32, family: &FontFamily, weight: Weight) -> TextSpec {
        TextSpec {
            size: ratio * f32::from(self.size),
            line_height: leading * ratio * f32::from(self.size),
            family: family.clone(),
            weight,
        }
    }

    /// `pre { font-size: 0.875em; line-height: 1.5 }`
    fn code(&self) -> TextSpec {
        self.text(CODE, 1.5, &self.mono, Weight::Normal)
    }

    pub(crate) fn write_rules(&self, sheet: &mut Sheet) {
        self.write_set(sheet, Viewport::Any);
        if let Some(narrow) = self.narrow {
            self.scaled(narrow.scale).write_set(sheet, Viewport::Narrow);
        }
    }

    /// This typeset at `scale` times its size, without a narrow look of its
    /// own.
    fn scaled(&self, scale: f32) -> Self {
        Self {
            size: Points::new(scale * f32::from(self.size)),
            narrow: None,
            ..self.clone()
        }
    }

    /// The parts' rules for a viewport: each replaces the ones before it for
    /// the nodes that viewport's key picks out.
    fn write_set(&self, sheet: &mut Sheet, viewport: Viewport) {
        let on = viewport.when(when());
        let body = self.text(1.0, self.leading.into(), &self.body, Weight::Normal);
        let em = |ratio: f32| self.em(ratio);
        sheet.replace_when(Part::Root, on, |t| t.flex().flex_col());
        let text = body.clone();
        sheet.replace_when(Part::Paragraph, on, move |t| {
            t.role(text.clone()).text_color(k::foreground)
        });
        self.write_headings(sheet, viewport);
        // `blockquote { border-inline-start: 2px; padding-inline-start: 1em }`
        let padding = em(1.0);
        sheet.replace_when(Part::Blockquote, on, move |t| {
            t.flex()
                .flex_col()
                .border_l(2.0)
                .border_color(k::border)
                .pl(padding)
                .text_color(k::foreground)
        });
        // `pre { padding: 0.75em 1em }`, in `em` of the code.
        let (x, y) = (em(CODE), 0.75 * em(CODE));
        sheet.replace_when(Part::CodeBlock, on, move |t| {
            t.bg(k::muted).rounded_px(k::part_radius.lg()).px(x).py(y)
        });
        let code = self.code();
        sheet.replace_when(Part::Code, on, move |t| t.role(code.clone()));
        // `ul, ol { padding-inline-start: 1.5em }`, `li { margin-block-start:
        // 0.5em; padding-inline-start: 0.4em }`
        let gap = em(0.5);
        sheet.replace_when(Part::List, on, move |t| t.flex().flex_col().gap(gap));
        let gap = em(0.4);
        sheet.replace_when(Part::ListItem, on, move |t| {
            t.flex().flex_row().items_start().gap(gap)
        });
        let indent = em(1.5);
        sheet.replace_when(Part::ListMarker, on, move |t| {
            t.role(body.clone())
                .text_color(k::muted_foreground)
                .w(indent)
                .shrink_0()
                .text_right()
        });
        sheet.replace_when(Part::Unsupported, on, |t| {
            t.flex()
                .flex_col()
                .gap(1.0)
                .p(3.0)
                .border(1.0)
                .border_color(k::border)
                .rounded_px(k::part_radius.lg())
        });
        sheet.replace_when(Part::UnsupportedLabel, on, |t| {
            t.text_color(k::muted_foreground)
        });
        // shadcn's code block: `[data-slot=code-block]>&:absolute top-3 end-3`,
        // `*:[button]:bg-background ring-1 ring-foreground/10`, `opacity-0
        // group-hover/code-block:opacity-100`.
        sheet.replace_when(Part::CopyButton, on, |t| {
            t.absolute()
                .top(3.0)
                .right(3.0)
                .bg(k::background)
                .ring(1.0)
                .ring_color(k::foreground.gamma_multiply(Opacity::new(0.1)))
                .opacity(Opacity::TRANSPARENT)
                .group_hover(|p| p.opacity(Opacity::OPAQUE))
                .focus(|p| p.opacity(Opacity::OPAQUE))
        });
        self.write_tables(sheet, viewport);
    }

    /// A document's tables, over the page's: a rule under the header and
    /// every row, and typeset.css's `thead th { padding: 0.65em 1em }`,
    /// `td { padding: 0.75em 1em }`, `th:first-child, td:first-child {
    /// padding-inline-start: 0 }` and `table { line-height: 1.5 }`.
    fn write_tables(&self, sheet: &mut Sheet, viewport: Viewport) {
        let base = f32::from(self.size);
        let ours = viewport.when(when()).attr(TABLE.0, TABLE.1);
        let ruled = |t: RuleTw| t.border_b(1.0).border_b_color(k::border);
        sheet.replace_when(table::Part::Root, ours, |t| t.grid().w_full());
        sheet.replace_when(table::Part::Header, ours, ruled);
        sheet.replace_when(table::Part::Row, ours, ruled);
        let text = self.text(1.0, 1.5, &self.body, Weight::Normal);
        let cell = |t: RuleTw| {
            t.flex()
                .items_center()
                .px_px(base)
                .role(text.clone())
                .text_color(k::foreground)
                .tabular_nums()
        };
        sheet.replace_when(table::Part::Cell, ours, |t| cell(t).py_px(0.75 * base));
        sheet.replace_when(table::Part::Head, ours, |t| {
            cell(t).font_weight(Weight::Medium).py_px(0.65 * base)
        });
        for part in [table::Part::Head, table::Part::Cell] {
            let first = viewport.when(table::Part::first_column().attr(TABLE.0, TABLE.1));
            sheet.rule_when(part, first, |t| t.pl_px(0.0));
        }
    }

    /// Each heading's row of typeset.css, under its level's key.
    fn write_headings(&self, sheet: &mut Sheet, viewport: Viewport) {
        let on = viewport.when(when());
        let family = self.heading.as_ref().unwrap_or(&self.body);
        sheet.replace_when(Part::Heading, on, |t| t);
        for (level, h) in Level::ALL.into_iter().zip(HEADINGS) {
            let text = self.text(h.size, h.leading, family, h.weight);
            let minor = h.minor;
            let tracking = match minor {
                Minor::Small => Tracking::points(0.08 * h.size * f32::from(self.size)),
                Minor::No | Minor::Muted => Tracking::points(0.0),
            };
            sheet.rule_when(Part::Heading, on.attr("level", level.attr()), move |t| {
                let t = t.role(text.clone()).tracking(tracking);
                match minor {
                    Minor::No => t.text_color(k::foreground),
                    Minor::Muted => t.text_color(k::muted_foreground),
                    Minor::Small => t.text_color(k::muted_foreground).uppercase(),
                }
            });
        }
    }

    /// The spacing and rich text of a document in a viewport `width` points
    /// wide, in `t`'s colours, and which of the parts' rule sets is for it.
    pub(super) fn at(&self, width: f32, t: &Tokens) -> (Look, Viewport) {
        match self.narrow {
            Some(narrow) if width < f32::from(narrow.below) => {
                (self.scaled(narrow.scale).flow(t), Viewport::Narrow)
            }
            _ => (self.flow(t), Viewport::Any),
        }
    }

    /// The space between a document's blocks, and its rich text in `t`'s
    /// colours.
    fn flow(&self, t: &Tokens) -> Look {
        let base = f32::from(self.size);
        let em = |ratio: f32| self.em(ratio);
        let flow = |ratio: f32| f32::from(self.flow) * em(ratio);
        let headings = HEADINGS.map(|h| HeadingFlow {
            margin_top: f32::from(self.flow) * h.flows * em(h.size),
            // `h1 + *, … { margin-block-start: 1em }`
            after_heading: em(h.size),
            // `hr + h1, … hr + h4 { margin-block-start: var(--typeset-flow) }`
            after_rule: match h.minor {
                Minor::No => flow(h.size),
                Minor::Muted | Minor::Small => f32::from(self.flow) * h.flows * em(h.size),
            },
        });
        Look {
            block_gap: flow(1.0),
            after_heading: em(1.0),
            // `hr { margin-block-start: calc(var(--typeset-flow) * 2.4) }`
            rule_gap: 2.4 * flow(1.0),
            headings,
            item_gap: em(0.5),
            // `a { color: inherit; font-weight: 500; text-decoration-color:
            // color-mix(currentColor 30%) }`; `:not(pre) > code { font-size:
            // 0.85em; border-radius: min(var(--radius) * 0.6, 0.35em);
            // padding: 0.125em 0.3em }`, in `em` of the code.
            rich: RichLook {
                link: t.foreground,
                link_underline: t.foreground.gamma_multiply(0.3),
                link_weight: Weight::Medium,
                // `a:focus-visible { outline: 2px solid var(--color-ring);
                // outline-offset: 2px; border-radius: 0.125em }`
                link_focus: LinkFocus {
                    ring: Focus {
                        width: crate::contract::Points::new(2.0),
                        color: t.ring,
                    },
                    offset: crate::Distance::new(2.0),
                    radius: Em::new(0.125),
                },
                // shadcn's docs `mdx-components`: a heading is
                // `<a class="group"><span class="underline-offset-4
                // group-hover:underline">…</span><span class="ml-2
                // text-muted-foreground opacity-0 group-hover:opacity-100">#`.
                anchor: HeadingAnchor {
                    underline_offset: 4.0,
                    marker_gap: 8.0,
                    marker: t.muted_foreground,
                },
                code_fill: t.muted,
                code_radius: (t.part_radius(crate::contract::RadiusStep::Lg) * 0.6)
                    .min(0.35 * INLINE_CODE * base)
                    .round() as u8,
                code_size: Em::new(INLINE_CODE),
                code_padding_x: 0.3 * INLINE_CODE * base,
                code_padding_y: 0.125 * INLINE_CODE * base,
            },
            syntax: SyntaxColors::of(t),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::Key;
    use crate::{TextCase, TextStyle};
    use egui::Color32;

    /// The text `typeset` gives `part` under `keys`, in the light tokens.
    fn text_of(typeset: &Typeset, part: Part, keys: &[Key]) -> TextStyle {
        let mut sheet = Sheet::new();
        typeset.write_rules(&mut sheet);
        let page = TextStyle::new(
            Typeset::default().text(1.0, 1.0, &FontFamily::Proportional, Weight::Normal),
            Color32::PLACEHOLDER,
        );
        let tokens = Tokens::light(crate::theme::ShadcnStyle::Vega);
        sheet
            .resolve(part, keys, &tokens)
            .text_classes()
            .over(&page, &tokens.text)
    }

    fn heading(typeset: &Typeset, level: Level) -> TextStyle {
        text_of(typeset, Part::Heading, &[Key::Attr("level", level.attr())])
    }

    #[test]
    fn heading_sizes_and_line_heights_are_typesets_ratios_of_the_base() {
        let sizes: Vec<_> = Level::ALL
            .into_iter()
            .map(|level| {
                let text = heading(&Typeset::default(), level).spec;
                (text.size, text.line_height)
            })
            .collect();
        let expected = [
            (26.25, 26.25 * 1.3),
            (18.75, 18.75 * 1.4),
            (16.875, 16.875 * 1.45),
            (15.0, 22.5),
            (13.125, 13.125 * 1.5),
            (12.1875, 12.1875 * 1.5),
        ];
        for (actual, expected) in sizes.into_iter().zip(expected) {
            assert!(
                (actual.0 - expected.0).abs() < 1e-4 && (actual.1 - expected.1).abs() < 1e-4,
                "{actual:?} is not {expected:?}"
            );
        }
    }

    #[test]
    fn a_minor_heading_is_medium_and_muted_and_h6_is_uppercase_and_tracked() {
        let typeset = Typeset::default();
        let tokens = Tokens::light(crate::theme::ShadcnStyle::Vega);
        let (h4, h5, h6) = (
            heading(&typeset, Level::H4),
            heading(&typeset, Level::H5),
            heading(&typeset, Level::H6),
        );
        assert_eq!(h4.spec.weight, Weight::SemiBold);
        assert_eq!(h5.spec.weight, Weight::Medium);
        assert_eq!(
            (h4.color, h5.color),
            (tokens.foreground, tokens.muted_foreground)
        );
        assert_eq!((h5.case, h6.case), (TextCase::Normal, TextCase::Upper));
        assert_eq!(h6.tracking, Tracking::points(0.08 * 12.1875));
    }

    #[test]
    fn a_minor_heading_has_one_flow_of_the_body_above_it() {
        let look = Typeset::default().flow(&Tokens::light(crate::theme::ShadcnStyle::Vega));
        for level in [Level::H5, Level::H6] {
            assert!((look.heading(level).margin_top - look.block_gap).abs() < 1e-5);
        }
    }

    #[test]
    fn code_is_0_875_em_on_the_themes_muted_fill_and_radius() {
        let typeset = Typeset::default();
        let code = text_of(&typeset, Part::Code, &[]).spec;
        assert_eq!(code.size, 13.125);
        assert_eq!(code.line_height, 13.125 * 1.5);
        assert_eq!(code.family, FontFamily::Monospace);
        let mut sheet = Sheet::new();
        typeset.write_rules(&mut sheet);
        let tokens = Tokens::light(crate::theme::ShadcnStyle::Vega);
        let block = sheet.resolve(Part::CodeBlock, &[], &tokens);
        let expected = crate::tw()
            .bg(tokens.muted)
            .rounded_px(f32::from(tokens.radius_lg().corner()))
            .px(13.125 / UNIT)
            .py(0.75 * 13.125 / UNIT);
        assert_eq!(block.taffy_style(), expected.taffy_style());
        assert_eq!(block.paint_classes(), expected.paint_classes());
    }

    #[test]
    fn a_narrow_viewports_rules_are_the_typeset_at_1_125_times_its_size() {
        let typeset = Typeset::default();
        let narrow = Key::Attr("viewport", "narrow");
        let body = text_of(&typeset, Part::Paragraph, &[narrow]).spec;
        assert_eq!(body.size, 1.125 * 15.0);
        let h1 = text_of(
            &typeset,
            Part::Heading,
            &[Key::Attr("level", Level::H1.attr()), narrow],
        );
        assert_eq!(h1.spec.size, 1.75 * 1.125 * 15.0);
        let plain = Typeset {
            narrow: None,
            ..typeset
        };
        let body = text_of(&plain, Part::Paragraph, &[narrow]).spec;
        assert_eq!(body.size, 15.0, "no narrow look: the key picks nothing");
    }

    #[test]
    fn a_heading_family_of_none_is_the_bodys() {
        let typeset = Typeset {
            body: FontFamily::Name("Serif".into()),
            ..Typeset::default()
        };
        assert_eq!(heading(&typeset, Level::H1).spec.family, typeset.body);
        let typeset = Typeset {
            heading: Some(FontFamily::Monospace),
            ..typeset
        };
        assert_eq!(
            heading(&typeset, Level::H1).spec.family,
            FontFamily::Monospace
        );
        let paragraph = text_of(&typeset, Part::Paragraph, &[]);
        assert_eq!(paragraph.spec.family, typeset.body);
    }
}
