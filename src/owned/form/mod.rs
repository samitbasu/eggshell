//! TODO(prose): grouped forms: sections of labelled rows, after shadcn/ui's
//! `FieldSet` in a `Card`'s frame and SwiftUI's `LabeledContent`.
//!
//! ```
//! use eggshell_ui::Builder;
//! use eggshell_ui::prelude::*;
//!
//! struct App { gain: f64, mute: bool }
//!
//! fn view(b: &mut Builder<'_, '_, App>, app: &App) {
//!     b.form_section("audio")
//!         .title("Audio")
//!         .divided()
//!         .children(|b| {
//!             b.labeled("Gain", |b| {
//!                 b.slider("gain", app.gain, 0.0..=100.0)
//!                     .on_change(|app: &mut App, v| app.gain = v);
//!             });
//!             b.labeled_text("Sample rate", "48 kHz");
//!             b.labeled("Mute", |b| {
//!                 b.switch_unlabelled("mute", app.mute)
//!                     .named("Mute")
//!                     .on_change(|app: &mut App, on| app.mute = on);
//!             });
//!         });
//! }
//! ```

use crate::contract::Size;
use crate::owned::field;
use crate::relation::NamedBy;
use crate::sheet::{Key as SheetKey, Part};
use crate::{Builder, Key, tw};
use egui::Role;

/// TODO(prose): a form section's frame for the style's sheet: shadcn's
/// `card`, whose surface and spacing the section takes. The section's rows
/// and title are its own.
///
/// TODO(prose): the keys its rules see: the size, `data-[size=sm]` for the
/// compact card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CardPart {
    /// TODO(prose): the frame.
    Root,
}

impl Part for CardPart {
    const SOURCE: &'static str = "card.tsx";

    fn slot(self) -> &'static str {
        "card"
    }
}

/// TODO(prose): a form row's anatomy for the style's sheet: shadcn's
/// `item`, its title leading and its actions trailing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ItemPart {
    /// TODO(prose): the row.
    Root,
    /// TODO(prose): what holds the title.
    Content,
    /// TODO(prose): the row's label.
    Title,
    /// TODO(prose): a row's text value.
    Description,
    /// TODO(prose): what holds the row's value.
    Actions,
}

impl Part for ItemPart {
    const SOURCE: &'static str = "item.tsx";

    fn slot(self) -> &'static str {
        match self {
            Self::Root => "item",
            Self::Content => "item-content",
            Self::Title => "item-title",
            Self::Description => "item-description",
            Self::Actions => "item-actions",
        }
    }
}

/// TODO(prose): adds [`form_section`](Self::form_section),
/// [`labeled`](Self::labeled) and [`labeled_text`](Self::labeled_text) to
/// the builder.
pub trait Ext<'b, 'f, A> {
    /// TODO(prose): a section of a form: a box of rows, under an optional
    /// title. Add it with [`children`](SectionChain::children).
    fn form_section<K: Key>(&mut self, key: K) -> SectionChain<'_, 'b, 'f, A, K>;

    /// TODO(prose): a row with `label` leading and the value `value` builds
    /// at its trailing edge. Inside a section, it takes the section's inset.
    fn labeled(&mut self, label: impl Into<String>, value: impl FnOnce(&mut Builder<'_, 'f, A>));

    /// TODO(prose): a [`labeled`](Self::labeled) row whose value is `text`,
    /// in the secondary colour.
    fn labeled_text(&mut self, label: impl Into<String>, text: impl Into<String>);
}

/// TODO(prose): a form section being configured; see
/// [`Ext::form_section`].
#[must_use = "a form section is not added until you call `.children(..)`"]
pub struct SectionChain<'s, 'b, 'f, A, K> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    title: Option<String>,
    size: Size,
    rules: Rules,
}

/// Writes the form section's recorded exceptions over the card's generated
/// look: the card's default size keeps the generated look; naming it says
/// so.
pub(crate) fn write_exceptions(sheet: &mut crate::sheet::Sheet) {
    use crate::sheet::When;
    sheet.rule_when(CardPart::Root, When::always().size(Size::DEFAULT), |t| t);
}

/// Whether a section draws a rule between its rows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Rules {
    #[default]
    None,
    Between,
}

/// The rules of the section whose rows `b` builds, this pass: a row asks
/// whether to draw a separator before it.
fn rules_id<A>(b: &Builder<'_, '_, A>) -> egui::Id {
    b.id_of("eggshell-form-rules")
}

fn set_rules<A>(b: &Builder<'_, '_, A>, rules: Rules) {
    let (id, pass) = (rules_id(b), b.ctx().cumulative_pass_nr());
    b.ctx().data_mut(|data| data.insert_temp(id, (pass, rules)));
}

fn rules_of<A>(b: &Builder<'_, '_, A>) -> Rules {
    let (id, pass) = (rules_id(b), b.ctx().cumulative_pass_nr());
    b.ctx()
        .data(|data| data.get_temp::<(u64, Rules)>(id))
        .filter(|(seen, _)| *seen == pass)
        .map_or(Rules::None, |(_, rules)| rules)
}

/// The ordinal of the next keyless row under the parent `b` builds into,
/// counted afresh each pass: a row's positional key.
fn next_row<A>(b: &Builder<'_, '_, A>) -> u32 {
    let id = b.id_of("eggshell-ui-labeled-rows");
    let pass = b.ctx().cumulative_pass_nr();
    b.ctx().data_mut(|data| {
        let (seen, next) = data.get_temp::<(u64, u32)>(id).unwrap_or((pass, 0));
        let next = if seen == pass { next } else { 0 };
        data.insert_temp(id, (pass, next + 1));
        next
    })
}

impl<'s, 'b, 'f, A: 'static, K: Key> SectionChain<'s, 'b, 'f, A, K> {
    /// TODO(prose): the title over the box; it names the section's group.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// TODO(prose): a separator between the rows, from edge to edge, which
    /// takes room as shadcn's `Separator` does: the card's gap on each side.
    pub fn divided(mut self) -> Self {
        self.rules = Rules::Between;
        self
    }

    /// TODO(prose): the card's size: [`size::SM`](crate::theme::size::SM),
    /// shadcn's compact card, unless set; [`Size::DEFAULT`] spaces it as
    /// shadcn's default card. An app that wants it tighter still writes the
    /// card's spacing, or pulls its separators in with a negative margin:
    ///
    /// ```
    /// use eggshell_ui::owned::{form::CardPart, separator};
    ///
    /// let mut look = eggshell_ui::theme::Shadcn::light(eggshell_ui::theme::ShadcnStyle::Vega).build();
    /// look.sheet.as_app().rule(CardPart::Root, |t| t.py(2.0).gap(0.0));
    /// look.sheet.as_app().rule(separator::Part::Root, |t| t.my(-1.0));
    /// ```
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// TODO(prose): adds the section, its rows built by `rows`.
    pub fn children(self, rows: impl FnOnce(&mut Builder<'_, 'f, A>)) {
        let Self {
            b,
            key,
            title,
            size,
            rules,
        } = self;
        let frame = b.part(
            CardPart::Root,
            &[SheetKey::Size(size)],
            tw().flex().flex_col(),
        );
        let legend = b.part(
            field::Part::Legend,
            &[SheetKey::Variant(crate::contract::Variant("label"))],
            tw(),
        );
        let mut legend_id = None;
        let section = b.div_with_key(key, tw().flex().flex_col().sense_hover(), |b| {
            if let Some(title) = title {
                legend_id = Some(b.keyed_text(LEGEND, legend, title).id());
            }
            b.div_with_key("Box", frame, |b| {
                set_rules(b, rules);
                rows(b);
            });
        });
        let section = section.role(Role::Group);
        if let Some(legend) = legend_id {
            section.named_by(NamedBy::Text(legend));
        }
    }
}

impl<'b, 'f, A: 'static> Ext<'b, 'f, A> for Builder<'b, 'f, A> {
    fn form_section<K: Key>(&mut self, key: K) -> SectionChain<'_, 'b, 'f, A, K> {
        SectionChain {
            b: self,
            key,
            title: None,
            size: crate::theme::size::SM,
            rules: Rules::None,
        }
    }

    fn labeled(&mut self, label: impl Into<String>, value: impl FnOnce(&mut Builder<'_, 'f, A>)) {
        row(self, label.into(), value);
    }

    fn labeled_text(&mut self, label: impl Into<String>, text: impl Into<String>) {
        let text = text.into();
        row(self, label.into(), |b| {
            let classes = b.part(ItemPart::Description, &[], tw());
            b.text(classes, text)
        });
    }
}

/// A labelled row: `label` leading, `value` trailing, a group with no name
/// of its own whose label names its first control, as shadcn's `Field` is.
fn row<'f, A: 'static>(
    b: &mut Builder<'_, 'f, A>,
    label: String,
    value: impl FnOnce(&mut Builder<'_, 'f, A>),
) {
    let item = [
        SheetKey::Variant(crate::contract::Variant("default")),
        SheetKey::Size(crate::contract::Size::DEFAULT),
    ];
    let classes = b.part(ItemPart::Root, &item, tw().sense_hover());
    let (content, title) = (
        b.part(ItemPart::Content, &[], tw().min_w(0.0)),
        b.part(ItemPart::Title, &[], tw()),
    );
    let actions = b.part(ItemPart::Actions, &[], tw().shrink_0());
    let at = next_row(b);
    if at > 0 && rules_of(b) == Rules::Between {
        b.separator(crate::owned::separator::Orientation::Horizontal);
    }
    let key = ("eggshell-labeled", at);
    let mut label_id = None;
    let node = b
        .div_with_key(key, classes, |b| {
            b.div(content, |b| {
                label_id = Some(b.keyed_text(LABEL, title, label).id())
            });
            b.div_with_key("Value", actions, |b| value(b));
        })
        .role(Role::Group);
    if let Some(label) = label_id {
        node.names_its_control(NamedBy::Text(label));
    }
}

/// The keys of a section's legend and a row's label.
const LEGEND: &str = "Legend";
const LABEL: &str = "Label";
