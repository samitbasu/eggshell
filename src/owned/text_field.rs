//! A text field: single- or multi-line, with placeholder text, and a multi-line one
//! that grows with its content up to a cap.
//!
//! This is [`widget::TextEdit`](crate::widget::TextEdit) under the
//! primitive's pair-of-functions shape. Its egui id derives from the leaf's
//! `Ui`, so focus and the cursor survive a reorder of keyed rows.

use egui::{Response, Ui};
use taffy::Size;

use crate::builder::Slot;
use crate::contract::Size as ControlSize;
pub use crate::focus::Select;
use crate::focus::{Autofocus, Token};
use crate::overlay_input::Blur;
use crate::owned::input::{FramePart, INLINE_END, INLINE_START};
use crate::owned::options::{Configure, Interactive, Options, Resolved, Validity};
use crate::owned::{Enablement, FieldHooks, OnResponse, field_box, input, text_sized, tipped};
use crate::sheet::{Key as SheetKey, Part as _};
use crate::widget::Stock as _;
use crate::{Builder, Icon, Key, Measure, Opacity, Tw, tw};

pub use crate::widget::{Enter, MultiLine, SingleLine, TextEdit as Field};

/// What a placed field's leaf draws each frame, given the field it shows.
pub(crate) type Draw<A, L = SingleLine> = Box<dyn FnOnce(&mut A, &mut Ui, &Field<L>)>;

/// A leaf's measure for `field`: its width from the leaf, its height from
/// its text at that width.
pub fn measure<L: 'static>(m: &Measure<'_>, field: &Field<L>) -> Size<f32> {
    field.measure(m)
}

/// Edits `text` in the leaf's content rect.
pub fn show<L>(ui: &mut Ui, text: &mut String, field: &Field<L>) -> Response {
    field.show(ui, text)
}

/// How a field opens when focus arrives in it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Opening {
    /// The whole text selected.
    All,
    /// The caret at a place in the text.
    Caret(egui::text::CCursor),
    /// The caret where the field keeps it, or a click puts it.
    Kept,
}

impl From<Select> for Opening {
    fn from(select: Select) -> Self {
        match select {
            Select::All => Self::All,
            Select::None => Self::Kept,
        }
    }
}

impl Opening {
    /// A number field's: as the application asked when it focused the
    /// field, otherwise the caret where a click put it, otherwise all of it,
    /// as Tab does. `None` in a frame focus did not arrive.
    pub(crate) fn of_number(response: &Response, asked: Option<Select>) -> Option<Self> {
        match asked {
            Some(select) => Some(select.into()),
            None if !response.gained_focus() => None,
            None if response.is_pointer_button_down_on() => Some(Self::Kept),
            None => Some(Self::All),
        }
    }

    /// Selects as this says in the field `response` is of.
    pub(crate) fn open(self, ui: &Ui, response: &Response, text: &str) {
        let range = match self {
            Self::All => all(text),
            Self::Caret(caret) => egui::text::CCursorRange::one(caret),
            Self::Kept => return,
        };
        select(ui, response, range);
    }
}

/// The selection rule of a field that edits a number, the number field's and the
/// slider readout's: focus arriving opens it as `opening` says, and a double
/// click selects all of it. Returns what it did, for the input trace.
pub(crate) fn select_number(
    ui: &Ui,
    response: &Response,
    text: &str,
    opening: Option<Opening>,
) -> &'static str {
    if let Some(opening) = opening {
        opening.open(ui, response, text);
        return match opening {
            Opening::All => "focus, select all",
            Opening::Caret(_) | Opening::Kept => "focus, caret",
        };
    }
    if response.double_clicked() {
        select(ui, response, all(text));
        return "double click, select all";
    }
    "none"
}

/// The whole of `text`, as a selection.
pub(crate) fn all(text: &str) -> egui::text::CCursorRange {
    egui::text::CCursorRange::two(
        egui::text::CCursor::new(0),
        egui::text::CCursor::new(text.chars().count()),
    )
}

/// Sets the selection of the field `response` is of to `range`.
pub(crate) fn select(ui: &Ui, response: &Response, range: egui::text::CCursorRange) {
    let mut state = egui::TextEdit::load_state(ui.ctx(), response.id).unwrap_or_default();
    state.cursor.set_char_range(Some(range));
    state.store(ui.ctx(), response.id);
}

impl<'b, 'f, A: 'static> Builder<'b, 'f, A> {
    /// An identified leaf that edits `text`, the string of the application's
    /// state as it is when the frame is built. The field edits a copy, which
    /// [`on_change`](Chain::on_change) hands back when it differs.
    /// Assistive technology sees a `Role::TextInput`, unless
    /// [`role`](Chain::role) says otherwise, named by
    /// [`named`](Chain::named).
    pub fn text_field<K: Key>(&mut self, key: K, text: impl Into<String>) -> Chain<'_, 'f, A> {
        self.text_field_with(key, Field::singleline(text))
    }

    /// [`text_field`](Self::text_field) for a `field` configured elsewhere,
    /// which holds the text, for a helper that passes one on.
    pub fn text_field_with<K: Key, L: 'static>(
        &mut self,
        key: K,
        field: Field<L>,
    ) -> Chain<'_, 'f, A, L> {
        Chain {
            slot: self.slot(&key),
            b: self.reborrow(),
            text: field.text().to_owned(),
            field,
            opts: Options::new(),
            hooks: FieldHooks::default(),
            size: None,
            leading: None,
            trailing: None,
            validity: Validity::Valid,
            frame: FramePart::Input,
        }
    }
}

#[derive(Clone, Copy, Debug, Hash)]
enum Node {
    LeadingAddon,
    Leading,
    Field,
    Trailing,
    TrailingAddon,
}

/// A text field leaf. Start one with [`Builder::text_field`] and finish it
/// with [`on_change`](Self::on_change).
///
/// Its shared options come from [`Configure`], [`Interactive`] and
/// [`Respond`](crate::owned::options::Respond). A disabled field is inert, as an HTML `disabled` input is:
/// it takes no focus, and its text cannot be selected.
#[must_use = "a text field is not added until you call `.on_change(..)`"]
pub struct Chain<'a, 'f, A, L = SingleLine> {
    b: Builder<'a, 'f, A>,
    slot: Slot,
    field: Field<L>,
    text: String,
    opts: Options,
    hooks: FieldHooks<A>,
    size: Option<ControlSize>,
    leading: Option<Icon>,
    trailing: Option<Icon>,
    validity: Validity,
    frame: FramePart,
}

impl<'a, 'f, A: 'static, L: 'static> Chain<'a, 'f, A, L> {
    /// Greyed text shown while the field is empty.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.field = self.field.placeholder(placeholder);
        self
    }

    /// Shows dots for what is typed, like a password field.
    pub fn masked(mut self) -> Self {
        self.field = self.field.masked();
        self
    }

    /// Draws no frame, margin or background: the field is its text, for a
    /// field that sits inside a box of the application's own.
    pub fn bare(mut self) -> Self {
        self.field = self.field.bare();
        self
    }

    /// Takes keyboard focus in the first frame the field is built after a
    /// frame in which it was not: an inline edit or a sheet's name field that
    /// appears on a click. A field that stays built keeps whatever focus it
    /// has.
    pub fn focus_on_appear(mut self) -> Self {
        self.opts.set_autofocus(Autofocus::OnAppear(Select::None));
        self
    }

    /// TODO(prose): what the field selects when it takes focus, by any of
    /// [`focus_now`](crate::owned::options::Interactive::focus_now), [`focus_on_open`](crate::owned::options::Interactive::focus_on_open),
    /// [`focus_on_change`](Self::focus_on_change) and [`focus_on_appear`](Self::focus_on_appear): with [`Select::All`], typing
    /// replaces the text, as a browser's `input.select()` arranges.
    /// [`Select::None`] until it is set.
    ///
    /// ```
    /// use eggshell_ui::prelude::*;
    /// use eggshell_ui::owned::text_field::Select;
    ///
    /// struct App { name: String, focus_name: u32 }
    ///
    /// fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    ///     b.text_field("name", &app.name)
    ///         .focus_on_change(app.focus_name)
    ///         .select_on_focus(Select::All)
    ///         .on_change(|app, name| app.name = name);
    /// }
    /// ```
    pub fn select_on_focus(mut self, select: Select) -> Self {
        self.opts.set_select(select);
        self
    }

    /// TODO(prose): draws at the style's size `size`, over the one the subtree inherits.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = Some(size);
        self
    }

    /// TODO(prose): takes focus once each time `token` differs from the last frame's.
    ///
    /// ```
    /// use eggshell_ui::Builder;
    ///
    /// struct App { name: String, focus_name: u32 }
    ///
    /// fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    ///     b.text_field("name", &app.name)
    ///         .focus_on_change(app.focus_name)
    ///         .on_change(|app, name| app.name = name);
    /// }
    /// ```
    pub fn focus_on_change(mut self, token: impl std::hash::Hash) -> Self {
        self.opts
            .set_autofocus(Autofocus::OnChange(Token::of(&token), Select::None));
        self
    }

    /// TODO(prose): the role assistive technology sees, `Role::TextInput` unless set: a combobox's field says `Role::ComboBox`, a search box `Role::SearchInput`.
    ///
    /// ```
    /// use eggshell_ui::prelude::*;
    /// use eggshell_ui::Builder;
    ///
    /// struct App { query: String }
    ///
    /// fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    ///     b.text_field("search", &app.query)
    ///         .role(egui::Role::SearchInput)
    ///         .named("Search")
    ///         .on_change(|app, query| app.query = query);
    /// }
    /// ```
    pub fn role(mut self, role: egui::Role) -> Self {
        self.field = self.field.role(role);
        self
    }

    /// TODO(prose): marks the field invalid while `error` is `Some`: shadcn's
    /// `aria-invalid` look, a destructive border and ring, which an input
    /// group around the field takes too, and the error as its accessible
    /// description. `None` clears it; the last call wins. A disabled or
    /// refused field keeps its disabled look, and is still reported invalid.
    ///
    /// ```
    /// use eggshell_ui::prelude::*;
    /// use eggshell_ui::Builder;
    ///
    /// fn email(b: &mut Builder<'_, '_, String>, text: &String) {
    ///     let error: Option<&str> = (!text.contains('@')).then_some("Enter an email address");
    ///     b.text_field("email", text.clone())
    ///         .named("Email")
    ///         .invalid(error)
    ///         .on_change(|text: &mut String, new| *text = new);
    /// }
    /// ```
    pub fn invalid(mut self, error: Option<impl Into<String>>) -> Self {
        self.validity = Validity::of(error);
        self
    }

    /// Runs `then` with why, when the field loses focus. Enter blurs it too:
    /// `when_submitted` runs first, then this with [`Blur::Submitted`].
    pub fn when_blurred(mut self, then: impl Fn(&mut A, Blur) + 'static) -> Self {
        self.hooks.blurred(then);
        self
    }

    /// Adds the field. `on_change` runs with the new text in the frame the
    /// user edits it, and not otherwise.
    #[track_caller]
    pub fn on_change(self, on_change: impl Fn(&mut A, String) + 'static) {
        self.on_change_with(move |app, _, text| on_change(app, text));
    }

    /// Like [`on_change`](Self::on_change), with a handler that also gets
    /// the egui context, for an effect the context performs.
    #[track_caller]
    pub fn on_change_with(self, on_change: impl Fn(&mut A, &egui::Context, String) + 'static) {
        self.place(|resolved, text, hooks, validity, field_id| {
            let (tooltip, autofocus) = (resolved.tooltip.clone(), resolved.autofocus);
            Box::new(move |app, ui, field| {
                let mut edited = text;
                let shown = show(ui, &mut edited, field);
                let response = tipped(ui, shown, &tooltip);
                input::focus_from_addon(ui, field_id, &response);
                validity.describe(ui.ctx(), response.id);
                if let Some(select) = autofocus.apply(ui.ctx(), &response) {
                    Opening::from(select).open(ui, &response, &edited);
                }
                if response.changed() {
                    on_change(app, ui.ctx(), edited);
                }
                hooks.run(app, ui, &response, field.enter());
            })
        });
    }

    /// A chain of a control that is a field, with its own `opts`, `size`
    /// and `validity`: the number field.
    pub(crate) fn of(
        b: Builder<'a, 'f, A>,
        slot: Slot,
        field: Field<L>,
        (opts, size, validity): (Options, Option<ControlSize>, Validity),
    ) -> Self {
        Self {
            b,
            slot,
            text: field.text().to_owned(),
            field,
            opts,
            hooks: FieldHooks::default(),
            size,
            leading: None,
            trailing: None,
            validity,
            frame: FramePart::Input,
        }
    }

    /// This field, its frame read from the sheet's part `frame` rather than
    /// the input's.
    #[cfg_attr(
        not(feature = "sidebar"),
        expect(dead_code, reason = "the sidebar's input uses it")
    )]
    pub(crate) fn framed_by(mut self, frame: FramePart) -> Self {
        self.frame = frame;
        self.field = self.field.framed_by(frame);
        self
    }

    /// Places the field in the input's look at its size, enabled, disabled
    /// or invalid, with its icons. `draw` makes what its leaf draws each
    /// frame from the resolved options, the text, the hooks, the validity
    /// and the field's id.
    #[track_caller]
    pub(crate) fn place(
        self,
        draw: impl FnOnce(&Resolved, String, FieldHooks<A>, Validity, egui::Id) -> Draw<A, L>,
    ) {
        let Self {
            mut b,
            slot,
            field,
            text,
            opts,
            hooks,
            size,
            leading,
            trailing,
            validity,
            frame,
        } = self;
        let resolved = opts.resolve(&mut b, slot.id);
        let draw = draw(&resolved, text, hooks, validity.clone(), slot.id);
        let Resolved {
            name,
            classes,
            enablement,
            autofocus,
            ..
        } = resolved;
        let field = match name {
            Some(name) => field.named(name),
            None => field,
        };
        // shadcn's Input: `min-w-0`, so a field shrinks below egui's
        // text-edit width rather than out of a narrow row.
        let classes = tw().min_w_0().merge(classes);
        let size = b.size_of(size);
        let field = field.sized(size);
        let measured = field.clone();
        let look = b.look().clone();
        let icons = leading.is_some() || trailing.is_some();
        let mut control_keys =
            crate::owned::input::keys(look.input.sizes.key_for(size), enablement);
        for (icon, side) in [(&leading, INLINE_START), (&trailing, INLINE_END)] {
            if icon.is_some() {
                control_keys.push(SheetKey::Attr("addon", side));
            }
        }
        control_keys.extend(validity.key(enablement));
        let invalid = validity.aria(enablement);
        let disabled_frame = enablement == Enablement::Disabled && !field.is_bare();
        // A disabled field takes the input look's disabled colours through the
        // field box, as the number field's does; egui's own frame has none.
        // A field framed by another part is shadcn's plain `Input`, as a
        // sidebar's, which takes no group.
        if field.is_single_line() && (icons || disabled_frame) && frame == FramePart::Input {
            let size_key = SheetKey::Size(look.input.sizes.key_for(size));
            let field_id = slot.id;
            let put = |s: &mut Builder<'_, '_, A>, (addon_key, part), side, icon| {
                let mut keys = vec![size_key, SheetKey::Attr("align", side)];
                if enablement == Enablement::Disabled {
                    keys.push(SheetKey::Aria(crate::Aria::Disabled));
                }
                let addon = s.part(input::GroupPart::Addon, &keys, tw().attr("align", side));
                input::addon(s, addon_key, addon, field_id, |s| {
                    s.icon_with_key(part, tw().shrink_0(), icon);
                });
            };
            let field = field.inset();
            let measured = field.clone();
            field_box::Chain::new(b, slot)
                .size(size)
                .enablement(enablement)
                .classes(classes)
                .children(|s| {
                    if let Some(icon) = leading {
                        put(s, (Node::LeadingAddon, Node::Leading), INLINE_START, icon);
                    }
                    s.div(tw().flex().items_center().grow().min_w_0().h_full(), |b| {
                        let control = b.part(
                            input::GroupPart::Input,
                            &control_keys,
                            tw().w_full().h_full(),
                        );
                        b.leaf(Node::Field, control, move |m| measure(m, &measured))
                            .open_focus(autofocus.open_focus())
                            .draw_widgets(move |app, ui| draw(app, ui, &field));
                    });
                    if let Some(icon) = trailing {
                        put(s, (Node::TrailingAddon, Node::Trailing), INLINE_END, icon);
                    }
                });
            return;
        }
        let placed_icons = icons && field.is_single_line();
        let (own, classes) = match placed_icons {
            true => (classes, tw().w_full()),
            false => (tw(), classes),
        };
        let classes = text_sized(&b, look.input.sizes.lookup(b.ctx(), size).text).merge(classes);
        let in_group = b.within_part() == Some(input::GroupPart::Root.slot());
        let classes = if field.is_bare() && in_group {
            let control = match field.is_single_line() {
                true => input::GroupPart::Input,
                false => input::GroupPart::Textarea,
            };
            b.part(control, &control_keys, classes)
        } else if field.is_bare() {
            match invalid {
                Some(aria) => classes.aria(aria),
                None => classes,
            }
        } else {
            crate::owned::text_field_classes(&mut b, (frame, size), invalid).merge(classes)
        };
        let field = field.aria(invalid);
        let classes = match enablement {
            Enablement::Disabled if frame != FramePart::Input => {
                let keys = input::keys(look.input.sizes.key_for(size), enablement);
                classes.opacity(frame.resolved(&mut b, &keys).paint.opacity)
            }
            Enablement::Disabled | Enablement::Enabled => classes,
        };
        let classes = enablement.apply(classes);
        if !placed_icons {
            b.leaf_with(&slot, classes, move |m| measure(m, &measured))
                .open_focus(autofocus.open_focus())
                .draw_widgets(move |app, ui| draw(app, ui, &field));
            return;
        }
        // shadcn's search form over a sidebar's input: `pl-8` beside a
        // `size-4` icon at `left-2`, `opacity-50`, centered on the field.
        let room = look.tokens.spacing.points(8.0);
        let field = field.padded_ends(
            leading.is_some().then_some(room),
            trailing.is_some().then_some(room),
        );
        let measured = field.clone();
        let icon = |s: &mut Builder<'_, '_, A>, key: Node, at: Tw, icon: Icon| {
            let holder = tw()
                .absolute()
                .inset_y(0.0)
                .flex()
                .items_center()
                .pointer_events_none();
            s.div_with_key(key, holder.merge(at), |s| {
                s.icon(tw().size(4.0).opacity(Opacity::new(0.5)), icon);
            });
        };
        b.div_in(&slot, tw().relative().merge(own), |s| {
            s.leaf(Node::Field, classes, move |m| measure(m, &measured))
                .open_focus(autofocus.open_focus())
                .draw_widgets(move |app, ui| draw(app, ui, &field));
            if let Some(leading) = leading {
                icon(s, Node::Leading, tw().left(2.0), leading);
            }
            if let Some(trailing) = trailing {
                icon(s, Node::Trailing, tw().right(2.0), trailing);
            }
        });
    }
}

impl<'a, 'f, A: 'static> Chain<'a, 'f, A, SingleLine> {
    /// TODO(prose): `icon` before the text, inside the field's box. Display only.
    ///
    /// A multi-line field takes no icons:
    ///
    /// ```compile_fail
    /// use eggshell_ui::owned::text_field::Field;
    /// use eggshell_ui::{Builder, Icon, icons};
    ///
    /// fn view(b: &mut Builder<'_, '_, String>, notes: &str) {
    ///     b.text_field_with("notes", Field::multiline(notes, 3))
    ///         .leading(Icon::new(icons::SEARCH))
    ///         .on_change(|notes, text| *notes = text);
    /// }
    /// ```
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }

    /// TODO(prose): `icon` after the text, inside the field's box. Display only.
    ///
    /// A multi-line field takes no icons:
    ///
    /// ```compile_fail
    /// use eggshell_ui::owned::text_field::Field;
    /// use eggshell_ui::{Builder, Icon, icons};
    ///
    /// fn view(b: &mut Builder<'_, '_, String>, notes: &str) {
    ///     b.text_field_with("notes", Field::multiline(notes, 3))
    ///         .trailing(Icon::new(icons::SEARCH))
    ///         .on_change(|notes, text| *notes = text);
    /// }
    /// ```
    pub fn trailing(mut self, icon: Icon) -> Self {
        self.trailing = Some(icon);
        self
    }

    /// Runs `then` when Enter is pressed in the field.
    ///
    /// Enter in a multi-line field starts a new line, so it takes no
    /// `when_submitted`:
    ///
    /// ```compile_fail
    /// use eggshell_ui::owned::text_field::Field;
    /// use eggshell_ui::Builder;
    ///
    /// fn view(b: &mut Builder<'_, '_, String>, notes: &str) {
    ///     b.text_field_with("notes", Field::multiline(notes, 3))
    ///         .when_submitted(|_| {})
    ///         .on_change(|notes, text| *notes = text);
    /// }
    /// ```
    pub fn when_submitted(mut self, then: impl Fn(&mut A) + 'static) -> Self {
        self.hooks.submitted(then);
        self
    }

    /// TODO(prose): what Enter does in this one-line field.
    ///
    /// ```
    /// use eggshell_ui::Builder;
    /// use eggshell_ui::owned::text_field::Enter;
    ///
    /// struct App { name: String }
    ///
    /// fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    ///     b.text_field("name", &app.name)
    ///         .on_enter(Enter::KeepFocus)
    ///         .when_submitted(|app| println!("wrote {}", app.name))
    ///         .on_change(|app, name| app.name = name);
    /// }
    /// ```
    pub fn on_enter(mut self, enter: Enter) -> Self {
        self.field = self.field.on_enter(enter);
        self
    }
}

impl<A> Chain<'_, '_, A, MultiLine> {
    /// Stops the field growing at `max` rows. It scrolls instead.
    pub fn max_rows(mut self, max: usize) -> Self {
        self.field = self.field.max_rows(max);
        self
    }
}

impl<A, L> crate::owned::options::sealed::HasOptions for Chain<'_, '_, A, L> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A, L> crate::owned::options::Configure for Chain<'_, '_, A, L> {}

impl<A, L> Interactive for Chain<'_, '_, A, L> {}

impl<A, L> crate::owned::options::sealed::HasResponses for Chain<'_, '_, A, L> {
    type App = A;

    fn responses(&mut self) -> &mut OnResponse<A> {
        &mut self.hooks.response
    }
}
