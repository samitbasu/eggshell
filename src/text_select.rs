//! Selectable text: one selection across the text of a layer, which a drag,
//! a double or triple click, Shift with the arrows, a long press or the text
//! menu makes, and Copy copies.
//!
//! Adapted from egui 0.37's `LabelSelectionState` (MIT OR Apache-2.0), which
//! it replaces for eggshell's text. egui drops a selection in the first pass
//! that draws one of its ends nowhere, as a scroll container that leaves text
//! out of the draw does, and a virtual list that does not build the row.
//! Here the rows that hold an end stay built ([`ends_held`]) and the nodes
//! drawn ([`keeps_drawn`]), so a selection outlives the scrolling that takes
//! it out of view; and a pass that copies builds and draws everything, so
//! the rows between the ends are copied too ([`copying`]).
//!
//! The ends are found in the order the pass draws the text, as egui does: a
//! text between the two is wholly selected.

use std::sync::Arc;

use egui::emath::TSTransform;
use egui::layers::ShapeIdx;
use egui::text::{CCursor, Galley};
use egui::text_selection::text_cursor_state::{
    ccursor_next_word, ccursor_previous_word, cursor_rect, find_line_start, slice_char_range,
};
use egui::text_selection::visuals::{RowVertexIndices, paint_text_selection};
use egui::text_selection::{CCursorRange, TextCursorState};
use egui::{
    Color32, Context, CursorIcon, Event, Id, KeyboardShortcut, LayerId, Modifiers, Pos2, Rect,
    Response, Stroke, Ui, ViewportIdMap,
};

/// The chord that copies the selection, as the text menu shows it.
pub(crate) const COPY: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, egui::Key::C);

/// The chord that selects every text of the page, as the text menu's
/// Select all does.
pub(crate) const SELECT_ALL: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND, egui::Key::A);

/// Where a selection end's text is: what a virtual list keeps built, and
/// the draw keeps drawn, for the end to be found.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Place {
    /// The readable path of the text's node.
    pub(crate) path: String,
    /// The identified nodes around the text, innermost first.
    pub(crate) within: Vec<Id>,
    /// The layout that draws it, by [`crate::kept::Handle::identity`].
    pub(crate) layout: Id,
}

/// One end of a selection, inside any text.
#[derive(Clone, Debug)]
struct End {
    widget: Id,
    ccursor: CCursor,
    /// Last known screen position.
    pos: Pos2,
    place: Option<Arc<Place>>,
}

impl End {
    fn new(widget: Id, ccursor: CCursor, global_from_galley: TSTransform, galley: &Galley) -> Self {
        Self {
            widget,
            ccursor,
            pos: global_from_galley * pos_in_galley(galley, ccursor),
            place: None,
        }
    }
}

fn pos_in_galley(galley: &Galley, ccursor: CCursor) -> Pos2 {
    galley.pos_from_cursor(ccursor).center()
}

/// A selection from `secondary`, where it began, to `primary`, which a drag
/// or Shift with the arrows moves. The two ends come in either order.
#[derive(Clone, Debug)]
struct Range {
    layer: LayerId,
    primary: End,
    secondary: End,
}

#[derive(Clone, Debug)]
enum Selection {
    Range(Range),
    /// Every text of the layer.
    All(LayerId),
}

impl Selection {
    fn layer(&self) -> LayerId {
        match self {
            Self::Range(range) => range.layer,
            Self::All(layer) => *layer,
        }
    }
}

/// What a double or triple click selected: a drag from it extends the
/// selection by that unit, keeping it selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Word,
    Line,
}

#[derive(Clone, Debug)]
struct Granular {
    unit: Unit,
    anchor_min: End,
    anchor_max: End,
}

/// Whether a press lands on what shows the selection's menu or bubble,
/// which leaves the selection as it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Chrome {
    #[default]
    Away,
    Shown,
}

/// The selection of eggshell's selectable text, per viewport.
#[derive(Default)]
pub(crate) struct TextSelection {
    states: ViewportIdMap<State>,
}

#[derive(Debug)]
struct State {
    selection: Option<Selection>,
    granular: Option<Granular>,
    bbox_last_frame: Rect,
    bbox_this_frame: Rect,
    any_hovered: bool,
    is_dragging: bool,
    has_reached_primary: bool,
    has_reached_secondary: bool,
    text_to_copy: String,
    last_copied_galley_rect: Option<Rect>,
    selection_is_dirty: bool,
    report_selection: bool,
    copy_requested: bool,
    copying: bool,
    chrome: Chrome,
    painted_selections: Vec<(ShapeIdx, Vec<RowVertexIndices>)>,
    /// The layer [`SELECT_ALL`] selects this pass, if a page is live.
    page: Option<LayerId>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            selection: None,
            granular: None,
            bbox_last_frame: Rect::NOTHING,
            bbox_this_frame: Rect::NOTHING,
            any_hovered: false,
            is_dragging: false,
            has_reached_primary: false,
            has_reached_secondary: false,
            text_to_copy: String::new(),
            last_copied_galley_rect: None,
            selection_is_dirty: false,
            report_selection: false,
            copy_requested: false,
            copying: false,
            chrome: Chrome::Away,
            painted_selections: Vec::new(),
            page: None,
        }
    }
}

impl egui::Plugin for TextSelection {
    fn debug_name(&self) -> &'static str {
        "eggshell-ui text selection"
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        self.states
            .entry(ui.ctx().viewport_id())
            .or_default()
            .on_begin_pass(ui);
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        let viewport = ui.ctx().viewport_id();
        let state = self.states.entry(viewport).or_default();
        state.on_end_pass(ui);
        if !state.is_active() {
            self.states.remove(&viewport);
        }
    }
}

fn with_state<R>(ctx: &Context, f: impl FnOnce(&mut State) -> R) -> R {
    register(ctx);
    let plugin = ctx.plugin::<TextSelection>();
    let mut plugin = plugin.lock();
    f(plugin.states.entry(ctx.viewport_id()).or_default())
}

fn register(ctx: &Context) {
    if ctx.plugin_opt::<TextSelection>().is_none() {
        ctx.add_plugin(TextSelection::default());
    }
}

/// What a secondary click on the text does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OnSecondary {
    /// Selects the word under the pointer, unless the click lands in the
    /// selection, and asks for the text menu.
    Menu,
    /// Nothing: something around the text has a context menu of its own.
    Leave,
}

/// Handles the selection in the text `response` is for, whose `galley` is
/// painted at `galley_pos`, and paints it. Returns where the text menu was
/// asked for, if a secondary click on the text asked.
pub(crate) fn label(
    ui: &Ui,
    response: &Response,
    (galley_pos, mut galley): (Pos2, Arc<Galley>),
    (fallback_color, selected_text): (Color32, Option<Color32>),
    on_secondary: OnSecondary,
    place: impl FnOnce() -> Place,
) -> Option<Pos2> {
    let (menu_at, vertices) = with_state(ui.ctx(), |state| {
        let out = state.on_label(
            ui,
            response,
            (galley_pos, &mut galley),
            selected_text,
            on_secondary,
        );
        state.note_place(response.id, place);
        out
    });
    let shape = ui.painter().add(
        egui::epaint::TextShape::new(galley_pos, galley, fallback_color)
            .with_underline(Stroke::NONE),
    );
    if !vertices.is_empty() {
        with_state(ui.ctx(), |state| {
            state.painted_selections.push((shape, vertices))
        });
    }
    menu_at
}

/// Clears the selection.
pub(crate) fn clear(ctx: &Context) {
    with_state(ctx, |state| {
        state.selection = None;
        state.granular = None;
    });
}

/// Copies the selection in the next pass, which builds and draws all of it.
/// Ctrl+C or Cmd+C does the same in its own pass.
pub(crate) fn copy(ctx: &Context) {
    with_state(ctx, |state| state.copy_requested = true);
    ctx.request_repaint();
}

/// Selects every text of `layer`.
pub(crate) fn select_all(ctx: &Context, layer: LayerId) {
    with_state(ctx, |state| state.select_all(layer));
    ctx.request_repaint();
}

/// Whether [`SELECT_ALL`] selects the page's text now: not while a text
/// field has the keyboard, whose own select-all it is.
pub(crate) fn page_takes_select_all(ctx: &Context) -> bool {
    !ctx.text_edit_focused()
}

/// Notes `page` as the layer [`SELECT_ALL`] selects this pass, unless a layout
/// drawn earlier in the pass noted its own.
pub(crate) fn note_page(ctx: &Context, page: LayerId) {
    with_state(ctx, |state| {
        state.page.get_or_insert(page);
    });
}

/// The layer of the selection, if there is one.
pub(crate) fn layer(ctx: &Context) -> Option<LayerId> {
    peek(ctx, |state| state.selection.as_ref().map(Selection::layer))
}

/// Where the selection was on screen in the last pass, if it showed.
pub(crate) fn shown_at(ctx: &Context) -> Option<Rect> {
    peek(ctx, |state| {
        (state.selection.is_some() && state.bbox_last_frame.is_positive())
            .then_some(state.bbox_last_frame)
    })
}

/// Notes that the menu or bubble of the selection is shown this pass, or
/// that a press lands on a menu or its trigger: a press on it, or Escape
/// that closes it, leaves the selection.
pub(crate) fn chrome_shown(ctx: &Context) {
    with_state(ctx, |state| state.chrome = Chrome::Shown);
}

/// Whether the page has text selected, which a Copy with no text field to
/// go to copies.
pub(crate) fn has_selection(ctx: &Context) -> bool {
    peek(ctx, |state| match &state.selection {
        Some(Selection::All(_)) => true,
        Some(Selection::Range(range)) => {
            range.primary.widget != range.secondary.widget
                || range.primary.ccursor.index != range.secondary.ccursor.index
        }
        None => false,
    })
}

/// Whether this pass copies a selection that spans more than one text: it
/// builds every row of a virtual list, and draws what it would leave out.
pub(crate) fn copying(ctx: &Context) -> bool {
    peek(ctx, |state| {
        state.copying_now(ctx)
            && match &state.selection {
                Some(Selection::All(_)) => true,
                Some(Selection::Range(range)) => range.primary.widget != range.secondary.widget,
                None => false,
            }
    })
}

/// How many ends of the selection the node `id` holds: a virtual list keeps
/// such a row built.
pub(crate) fn ends_held(ctx: &Context, id: Id) -> usize {
    peek(ctx, |state| {
        state
            .places()
            .filter(|place| place.within.contains(&id))
            .count()
    })
}

/// Whether the node at `path` holds an end of the selection, or this pass
/// copies: the draw then visits it, though it is out of view.
pub(crate) fn keeps_drawn(ctx: &Context, path: &str) -> bool {
    peek(ctx, |state| {
        if state.selection.is_none() {
            return false;
        }
        // An anonymous node's path is its scope's, with its kind after: the
        // nodes inside it have paths of that scope.
        let scope = match path.rsplit_once('/') {
            Some((scope, kind)) if kind.starts_with('<') => scope,
            _ => path,
        };
        state.copying_now(ctx)
            || state.places().any(|place| {
                place.path == path
                    || place
                        .path
                        .strip_prefix(scope)
                        .is_some_and(|rest| rest.starts_with('/'))
            })
    })
}

/// The layout that draws an end of the selection, if any.
pub(crate) fn layout(ctx: &Context) -> Option<Id> {
    peek(ctx, |state| state.places().next().map(|place| place.layout))
}

fn peek<R: Default>(ctx: &Context, f: impl FnOnce(&State) -> R) -> R {
    ctx.plugin_opt::<TextSelection>()
        .and_then(|plugin| plugin.lock().states.get(&ctx.viewport_id()).map(f))
        .unwrap_or_default()
}

impl State {
    fn copying_now(&self, ctx: &Context) -> bool {
        self.copy_requested || self.copying || got_copy_event(ctx)
    }

    fn places(&self) -> impl Iterator<Item = &Place> {
        let range = match &self.selection {
            Some(Selection::Range(range)) => Some(range),
            _ => None,
        };
        range
            .into_iter()
            .flat_map(|range| [&range.primary, &range.secondary])
            .filter_map(|end| end.place.as_deref())
    }

    fn note_place(&mut self, widget: Id, place: impl FnOnce() -> Place) {
        let Some(Selection::Range(range)) = &mut self.selection else {
            return;
        };
        let ends = [&mut range.primary, &mut range.secondary];
        if ends.iter().all(|end| end.widget != widget) {
            return;
        }
        let place = Arc::new(place());
        for end in ends {
            if end.widget == widget && end.place.as_deref() != Some(&place) {
                end.place = Some(place.clone());
            }
        }
    }

    fn on_begin_pass(&mut self, ui: &Ui) {
        if ui.input(|i| i.pointer.any_pressed() && !i.modifiers.shift) {
            self.granular = None;
        }
        self.copying = std::mem::take(&mut self.copy_requested) || got_copy_event(ui.ctx());
        self.bbox_last_frame = self.bbox_this_frame;
        self.bbox_this_frame = Rect::NOTHING;
        self.any_hovered = false;
        self.has_reached_primary = false;
        self.has_reached_secondary = false;
        self.text_to_copy.clear();
        self.last_copied_galley_rect = None;
        self.painted_selections.clear();
        self.chrome = Chrome::Away;
        self.page = None;
        self.report_selection = self.selection_is_dirty && !ui.input(|i| i.pointer.any_down());
    }

    fn select_all(&mut self, layer: LayerId) {
        self.selection = Some(Selection::All(layer));
        self.granular = None;
        self.selection_is_dirty = true;
    }

    /// Takes [`SELECT_ALL`] once every layout has drawn, so that a command
    /// bound to it in any of them runs instead.
    fn select_all_on_chord(&mut self, ctx: &Context) {
        if let Some(page) = self.page
            && page_takes_select_all(ctx)
            && crate::commands::take(ctx, SELECT_ALL)
        {
            self.select_all(page);
            ctx.request_repaint();
        }
    }

    fn on_end_pass(&mut self, ui: &Ui) {
        if self.is_dragging {
            ui.set_cursor_icon(CursorIcon::Text);
        }
        self.select_all_on_chord(ui.ctx());

        let unseen = matches!(self.selection, Some(Selection::Range(_)))
            && (!self.has_reached_primary || !self.has_reached_secondary);
        if unseen && let Some(selection) = self.selection.take() {
            self.unpaint(ui, selection.layer());
        }

        let chrome = self.chrome == Chrome::Shown;
        let pressed_escape = ui.input(|i| i.key_pressed(egui::Key::Escape)) && !chrome;
        let clicked_something_else =
            ui.input(|i| i.pointer.primary_pressed()) && !self.any_hovered && !chrome;
        if pressed_escape || clicked_something_else {
            self.selection = None;
        }

        if ui.input(|i| i.pointer.any_released()) {
            self.is_dragging = false;
        }

        let text_to_copy = std::mem::take(&mut self.text_to_copy);
        if self.report_selection {
            self.selection_is_dirty = false;
            if !text_to_copy.is_empty() {
                ui.ctx().send_cmd(egui::OutputCommand::TextSelectionSettled(
                    text_to_copy.clone(),
                ));
            }
        }
        if !text_to_copy.is_empty() && self.copying {
            ui.copy_text(text_to_copy);
        }
    }

    /// Hides what this pass painted of a selection whose end it never drew.
    fn unpaint(&mut self, ui: &Ui, layer: LayerId) {
        ui.graphics_mut(|layers| {
            let Some(list) = layers.get_mut(layer) else {
                return;
            };
            for (shape_idx, rows) in self.painted_selections.drain(..) {
                list.mutate_shape(shape_idx, |shape| {
                    let egui::epaint::Shape::Text(text) = &mut shape.shape else {
                        return;
                    };
                    let galley = Arc::make_mut(&mut text.galley);
                    for row in rows {
                        let Some(placed) = galley.rows.get_mut(row.row) else {
                            continue;
                        };
                        let row_mut = Arc::make_mut(&mut placed.row);
                        for index in row.vertex_indices {
                            if let Some(vertex) =
                                row_mut.visuals.mesh.vertices.get_mut(index as usize)
                            {
                                vertex.color = Color32::TRANSPARENT;
                            }
                        }
                    }
                });
            }
        });
    }

    fn is_active(&self) -> bool {
        self.selection.is_some() || self.is_dragging || self.copy_requested
    }

    fn copy_text(&mut self, new_galley_rect: Rect, galley: &Galley, cursor_range: &CCursorRange) {
        let new_text = selected_text(galley, cursor_range);
        if new_text.is_empty() {
            return;
        }
        let Some(last) = self
            .last_copied_galley_rect
            .filter(|_| !self.text_to_copy.is_empty())
        else {
            self.text_to_copy = new_text;
            self.last_copied_galley_rect = Some(new_galley_rect);
            return;
        };
        if last.bottom() <= new_galley_rect.top() {
            self.text_to_copy.push('\n');
            let vertical_distance = new_galley_rect.top() - last.bottom();
            if estimate_row_height(galley) * 0.5 < vertical_distance {
                self.text_to_copy.push('\n');
            }
        } else {
            let ends_with_space = self.text_to_copy.chars().last().map(char::is_whitespace);
            let starts_with_space_or_punctuation = new_text
                .chars()
                .next()
                .is_some_and(|c| c.is_whitespace() || c.is_ascii_punctuation());
            if ends_with_space == Some(false) && !starts_with_space_or_punctuation {
                self.text_to_copy.push(' ');
            }
        }
        self.text_to_copy.push_str(&new_text);
        self.last_copied_galley_rect = Some(new_galley_rect);
    }

    /// The new primary end of a drag that goes on in or past this text.
    fn dragged_primary(
        &mut self,
        ui: &Ui,
        response: &Response,
        global_from_galley: TSTransform,
        galley: &Galley,
    ) -> Option<CCursor> {
        let Some(Selection::Range(range)) = &mut self.selection else {
            return None;
        };
        let pointer_pos = ui.ctx().pointer_interact_pos()?;
        let galley_from_global = global_from_galley.inverse();
        let galley_rect = global_from_galley * Rect::from_min_size(Pos2::ZERO, galley.size());
        let galley_rect = galley_rect.intersect(ui.clip_rect());
        let is_in_same_column = galley_rect
            .x_range()
            .intersects(self.bbox_last_frame.x_range());
        let has_reached_primary = self.has_reached_primary || response.id == range.primary.widget;
        let has_reached_secondary =
            self.has_reached_secondary || response.id == range.secondary.widget;

        if response.contains_pointer() {
            let at_pointer = galley.cursor_from_pos((galley_from_global * pointer_pos).to_vec2());
            let Some(granular) = &self.granular else {
                return Some(at_pointer);
            };
            if response.id == granular.anchor_min.widget {
                let anchor =
                    CCursorRange::two(granular.anchor_min.ccursor, granular.anchor_max.ccursor);
                let extended = extend(granular.unit, anchor, galley.text(), at_pointer);
                range.secondary =
                    End::new(response.id, extended.secondary, global_from_galley, galley);
                return Some(extended.primary);
            }
            let after_anchor = granular.anchor_max.pos.y < pointer_pos.y
                || (granular.anchor_min.pos.y <= pointer_pos.y
                    && granular.anchor_max.pos.x <= pointer_pos.x);
            let [unit_min, unit_max] =
                unit_at(granular.unit, galley.text(), at_pointer).sorted_cursors();
            if after_anchor {
                range.secondary = granular.anchor_min.clone();
                Some(unit_max)
            } else {
                range.secondary = granular.anchor_max.clone();
                Some(unit_min)
            }
        } else if is_in_same_column
            && !self.has_reached_primary
            && range.primary.pos.y <= range.secondary.pos.y
            && pointer_pos.y <= galley_rect.top()
            && galley_rect.top() <= range.secondary.pos.y
        {
            Some(galley.begin())
        } else if is_in_same_column
            && has_reached_secondary
            && has_reached_primary
            && range.secondary.pos.y <= range.primary.pos.y
            && range.secondary.pos.y <= galley_rect.bottom()
            && galley_rect.bottom() <= pointer_pos.y
        {
            Some(galley.end())
        } else {
            None
        }
    }

    fn cursor_for(
        &mut self,
        ui: &Ui,
        response: &Response,
        global_from_galley: TSTransform,
        galley: &Galley,
    ) -> TextCursorState {
        match &self.selection {
            None => return TextCursorState::default(),
            Some(selection) if selection.layer() != response.layer_id => {
                return TextCursorState::default();
            }
            Some(Selection::All(_)) => {
                return TextCursorState::from(CCursorRange::two(galley.begin(), galley.end()));
            }
            Some(Selection::Range(_)) => {}
        }

        if self.is_dragging
            && let Some(new_primary) =
                self.dragged_primary(ui, response, global_from_galley, galley)
            && let Some(Selection::Range(range)) = &mut self.selection
        {
            range.primary = End {
                place: (range.primary.widget == response.id)
                    .then(|| range.primary.place.clone())
                    .flatten(),
                ..End::new(response.id, new_primary, global_from_galley, galley)
            };
            if ui.input(|i| i.pointer.any_pressed()) && !ui.input(|i| i.modifiers.shift) {
                range.secondary = range.primary.clone();
            }
        }

        let Some(Selection::Range(range)) = &mut self.selection else {
            return TextCursorState::default();
        };
        let has_primary = response.id == range.primary.widget;
        let has_secondary = response.id == range.secondary.widget;
        if has_primary {
            range.primary.pos = global_from_galley * pos_in_galley(galley, range.primary.ccursor);
        }
        if has_secondary {
            range.secondary.pos =
                global_from_galley * pos_in_galley(galley, range.secondary.ccursor);
        }
        self.has_reached_primary |= has_primary;
        self.has_reached_secondary |= has_secondary;

        let primary = has_primary.then_some(range.primary.ccursor);
        let secondary = has_secondary.then_some(range.secondary.ccursor);
        let range = match (primary, secondary) {
            (Some(primary), Some(secondary)) => Some(CCursorRange {
                primary,
                secondary,
                h_pos: None,
            }),
            (Some(primary), None) => Some(CCursorRange {
                primary,
                secondary: if self.has_reached_secondary {
                    galley.begin()
                } else {
                    galley.end()
                },
                h_pos: None,
            }),
            (None, Some(secondary)) => Some(CCursorRange {
                primary: if self.has_reached_primary {
                    galley.begin()
                } else {
                    galley.end()
                },
                secondary,
                h_pos: None,
            }),
            (None, None) => (self.has_reached_primary != self.has_reached_secondary)
                .then(|| CCursorRange::two(galley.begin(), galley.end())),
        };
        range.map_or_else(TextCursorState::default, TextCursorState::from)
    }

    /// Returns where the text menu was asked for, and the painted selection.
    fn on_label(
        &mut self,
        ui: &Ui,
        response: &Response,
        (galley_pos_in_layer, galley): (Pos2, &mut Arc<Galley>),
        selected_text: Option<Color32>,
        on_secondary: OnSecondary,
    ) -> (Option<Pos2>, Vec<RowVertexIndices>) {
        let widget_id = response.id;
        let global_from_layer = ui
            .ctx()
            .layer_transform_to_global(ui.layer_id())
            .unwrap_or_default();
        let layer_from_galley = TSTransform::from_translation(galley_pos_in_layer.to_vec2());
        let global_from_galley = global_from_layer * layer_from_galley;
        let galley_from_global = global_from_galley.inverse();

        if response.hovered() {
            ui.set_cursor_icon(CursorIcon::Text);
        }
        self.any_hovered |= response.hovered();
        self.is_dragging |= response.is_pointer_button_down_on();

        let pressed_here = response.contains_pointer() && ui.input(|i| i.pointer.primary_pressed());
        if pressed_here && matches!(self.selection, Some(Selection::All(_))) {
            self.selection = None;
        }

        let old_primary = self.primary_end();
        let mut cursor_state = self.cursor_for(ui, response, global_from_galley, galley);
        let mut old_range = cursor_state.range(galley);
        let mut menu_at = None;

        if let Some(pointer_pos) = ui.ctx().pointer_interact_pos()
            && response.contains_pointer()
        {
            let at_pointer = galley.cursor_from_pos((galley_from_global * pointer_pos).to_vec2());
            let shift = ui.input(|i| i.modifiers.shift);
            cursor_state.pointer_interaction(ui, response, at_pointer, galley, false);
            if pressed_here
                && !shift
                && ui.ctx().is_being_dragged(widget_id)
                && let Some(range) = cursor_state.range(galley).filter(|range| !range.is_empty())
            {
                let unit = if range.sorted_cursors()
                    == word_at(galley.text(), at_pointer).sorted_cursors()
                {
                    Unit::Word
                } else {
                    Unit::Line
                };
                let [min, max] = range.sorted_cursors();
                self.granular = Some(Granular {
                    unit,
                    anchor_min: End::new(widget_id, min, global_from_galley, galley),
                    anchor_max: End::new(widget_id, max, global_from_galley, galley),
                });
            }
            if on_secondary == OnSecondary::Menu && ui.input(|i| i.pointer.secondary_clicked()) {
                let inside = cursor_state.range(galley).is_some_and(|range| {
                    let [min, max] = range.sorted_cursors();
                    !range.is_empty()
                        && min.index <= at_pointer.index
                        && at_pointer.index <= max.index
                });
                if !inside {
                    let word = word_at(galley.text(), at_pointer);
                    self.selection = None;
                    self.granular = None;
                    old_range = None;
                    cursor_state = TextCursorState::default();
                    cursor_state.set_char_range(Some(word));
                    ui.ctx().request_repaint();
                }
                menu_at = Some(pointer_pos);
            }
        }

        if let Some(mut cursor_range) = cursor_state.range(galley) {
            let galley_rect = global_from_galley * Rect::from_min_size(Pos2::ZERO, galley.size());
            self.bbox_this_frame |= galley_rect;
            if self
                .primary_end()
                .is_some_and(|(widget, _)| widget == widget_id)
                && process_selection_key_events(ui.ctx(), galley, widget_id, &mut cursor_range)
            {
                self.granular = None;
            }
            if self.copying || self.report_selection {
                self.copy_text(galley_rect, galley, &cursor_range);
            }
            cursor_state.set_char_range(Some(cursor_range));
        }

        let new_range = cursor_state.range(galley);
        let selection_changed = old_range != new_range;
        self.selection_is_dirty |= selection_changed;
        if let (true, Some(range)) = (selection_changed, new_range) {
            self.store(response, range, old_range, (global_from_galley, galley));
        }

        if let Some(range) = new_range
            && selection_changed
            && let Some(new_primary) = self.primary_end()
            && new_primary.0 == widget_id
            && old_primary != Some(new_primary)
            && !ui.clip_rect().contains_rect(response.rect)
        {
            let row_height = estimate_row_height(galley);
            let primary_rect = global_from_galley * cursor_rect(galley, &range.primary, row_height);
            ui.scroll_to_rect(primary_rect, None);
        }

        let mut vertices = Vec::new();
        if let Some(range) = new_range {
            paint_selection(galley, ui.visuals(), (&range, selected_text), &mut vertices);
        }
        egui::text_selection::accesskit_text::update_accesskit_for_text_widget(
            ui.ctx(),
            widget_id,
            new_range,
            global_from_galley,
            galley,
        );
        (menu_at, vertices)
    }

    fn primary_end(&self) -> Option<(Id, CCursor)> {
        match &self.selection {
            Some(Selection::Range(range)) => Some((range.primary.widget, range.primary.ccursor)),
            _ => None,
        }
    }

    /// Keeps a change the text's own handling made to its part of the
    /// selection.
    fn store(
        &mut self,
        response: &Response,
        range: CCursorRange,
        old_range: Option<CCursorRange>,
        (global_from_galley, galley): (TSTransform, &Galley),
    ) {
        let widget_id = response.id;
        let end = |ccursor| End::new(widget_id, ccursor, global_from_galley, galley);
        if let Some(Selection::Range(selection)) = &mut self.selection {
            selection.layer = response.layer_id;
            if Some(range.primary) != old_range.map(|r| r.primary) {
                selection.primary = end(range.primary);
                self.has_reached_primary = true;
            }
            if Some(range.secondary) != old_range.map(|r| r.secondary) {
                selection.secondary = end(range.secondary);
                self.has_reached_secondary = true;
            }
        } else {
            self.selection = Some(Selection::Range(Range {
                layer: response.layer_id,
                primary: end(range.primary),
                secondary: end(range.secondary),
            }));
            self.has_reached_primary = true;
            self.has_reached_secondary = true;
        }
    }
}

fn got_copy_event(ctx: &Context) -> bool {
    ctx.input(|i| {
        i.events
            .iter()
            .any(|e| matches!(e, Event::Copy | Event::Cut))
    })
}

/// egui's selection painting, which paints the selected glyphs in the
/// visuals' selection colour; with `selected_text` `None` they keep their own.
fn paint_selection(
    galley: &mut Arc<Galley>,
    visuals: &egui::Visuals,
    (range, selected_text): (&CCursorRange, Option<Color32>),
    vertices: &mut Vec<RowVertexIndices>,
) {
    let own = selected_text.is_none().then(|| glyph_colors(galley));
    paint_text_selection(galley, visuals, range, Some(vertices));
    if let Some(own) = own {
        let galley = Arc::make_mut(galley);
        for (placed, colors) in galley.rows.iter_mut().zip(own) {
            let row = Arc::make_mut(&mut placed.row);
            let start = row.visuals.glyph_vertex_range.start;
            for (vertex, color) in row.visuals.mesh.vertices.iter_mut().skip(start).zip(colors) {
                vertex.color = color;
            }
        }
    }
}

fn glyph_colors(galley: &Galley) -> Vec<Vec<Color32>> {
    galley
        .rows
        .iter()
        .map(|placed| {
            let glyphs = &placed.row.visuals.glyph_vertex_range;
            placed
                .row
                .visuals
                .mesh
                .vertices
                .iter()
                .skip(glyphs.start)
                .take(glyphs.len())
                .map(|vertex| vertex.color)
                .collect()
        })
        .collect()
}

fn process_selection_key_events(
    ctx: &Context,
    galley: &Galley,
    widget_id: Id,
    cursor_range: &mut CCursorRange,
) -> bool {
    let os = ctx.os();
    ctx.input(|i| {
        i.events.iter().fold(false, |changed, event| {
            cursor_range.on_event(os, event, galley, widget_id) | changed
        })
    })
}

fn selected_text(galley: &Galley, cursor_range: &CCursorRange) -> String {
    let everything = cursor_range.contains(CCursorRange::select_all(galley));
    if cursor_range.is_empty() || everything {
        galley.text().to_owned()
    } else {
        cursor_range.slice_str(galley.text()).to_owned()
    }
}

fn estimate_row_height(galley: &Galley) -> f32 {
    galley
        .rows
        .first()
        .map_or(galley.size().y, |row| row.height())
}

/// The end of the line `ccursor` is on, before its line break.
fn line_end(text: &str, ccursor: CCursor) -> CCursor {
    let after = text
        .chars()
        .skip(ccursor.index.0)
        .take_while(|&c| c != '\n' && c != '\r')
        .count();
    CCursor::new(ccursor.index.0 + after)
}

/// The word at `ccursor`, as a double click selects it.
fn word_at(text: &str, ccursor: CCursor) -> CCursorRange {
    if text.is_empty() {
        return CCursorRange::one(ccursor);
    }
    let start = find_line_start(text, ccursor);
    let end = line_end(text, start);
    let line = slice_char_range(text, start.index..end.index);
    let at = CCursor::new(ccursor.index.0.saturating_sub(start.index.0));
    let min = ccursor_previous_word(line, at);
    let max = ccursor_next_word(line, at);
    CCursorRange::two(
        CCursor::new(start.index.0 + min.index.0),
        CCursor::new(start.index.0 + max.index.0),
    )
}

/// The line at `ccursor`, as a triple click selects it.
fn line_at(text: &str, ccursor: CCursor) -> CCursorRange {
    let start = find_line_start(text, ccursor);
    CCursorRange::two(start, line_end(text, start))
}

fn unit_at(unit: Unit, text: &str, ccursor: CCursor) -> CCursorRange {
    match unit {
        Unit::Word => word_at(text, ccursor),
        Unit::Line => line_at(text, ccursor),
    }
}

/// The anchor and the unit at the pointer, with the primary end at the
/// pointer's side.
fn extend(unit: Unit, anchor: CCursorRange, text: &str, at_pointer: CCursor) -> CCursorRange {
    let [unit_min, unit_max] = unit_at(unit, text, at_pointer).sorted_cursors();
    let [anchor_min, anchor_max] = anchor.sorted_cursors();
    if at_pointer.index < anchor_min.index {
        CCursorRange {
            primary: unit_min,
            secondary: anchor_max,
            h_pos: None,
        }
    } else if anchor_max.index < at_pointer.index {
        CCursorRange {
            primary: unit_max,
            secondary: anchor_min,
            h_pos: None,
        }
    } else {
        anchor
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_bounded_by_its_line() {
        let text = "alpha bravo\ncharlie";
        let word = |at| word_at(text, CCursor::new(at)).slice_str(text).to_owned();
        assert_eq!(word(2), "alpha");
        assert_eq!(word(8), "bravo");
        assert_eq!(word(14), "charlie");
    }

    #[test]
    fn a_line_stops_before_its_break() {
        let text = "alpha bravo\ncharlie";
        assert_eq!(
            line_at(text, CCursor::new(3)).slice_str(text),
            "alpha bravo"
        );
        assert_eq!(line_at(text, CCursor::new(15)).slice_str(text), "charlie");
    }

    #[test]
    fn extending_keeps_the_anchor() {
        let text = "alpha bravo charlie";
        let anchor = word_at(text, CCursor::new(8));
        let after = extend(Unit::Word, anchor, text, CCursor::new(14));
        assert_eq!(after.slice_str(text), "bravo charlie");
        let before = extend(Unit::Word, anchor, text, CCursor::new(1));
        assert_eq!(before.slice_str(text), "alpha bravo");
    }
}
