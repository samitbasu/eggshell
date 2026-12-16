//! A to-do list: a keyed list with row hover, actions revealed by group hover, and reordering.
//!
//! Every row is a `div_with_key` keyed by its item's data key, never its position,
//! so a row's hover state and transition follow the item when it moves up or
//! down. The text field sits outside the eggshell tree in a plain egui panel
//! until M4 measures stock egui widgets in the same frame.
//!
//! F12 toggles the layout debug overlay and its frame-timing readout.

use eggshell_examples::common;

use core::time::Duration;

use eggshell_ui::theme::Tokens;
use eggshell_ui::{Builder, Opacity, Tw, tw};

type B<'b, 'f, A> = Builder<'b, 'f, A>;

const FAST: Duration = Duration::from_millis(150);

/// An item's identity, which survives reordering.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ItemKey(u32);

pub struct Item {
    pub key: ItemKey,
    pub title: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
}

pub struct State {
    pub items: Vec<Item>,
    pub draft: String,
    next_key: u32,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            items: Vec::new(),
            draft: String::new(),
            next_key: 0,
        };
        for title in ["Lay it out", "Hover over it", "Reorder it", "Ship it"] {
            state.add(title);
        }
        state
    }
}

impl State {
    pub fn add(&mut self, title: &str) {
        let title = title.trim();
        if title.is_empty() {
            return;
        }
        let key = ItemKey(self.next_key);
        self.next_key += 1;
        self.items.push(Item {
            key,
            title: title.to_owned(),
        });
    }

    pub fn remove(&mut self, key: ItemKey) {
        self.items.retain(|item| item.key != key);
    }

    pub fn shift(&mut self, key: ItemKey, direction: Direction) {
        let Some(at) = self.items.iter().position(|item| item.key == key) else {
            return;
        };
        let to = match direction {
            Direction::Up => at.checked_sub(1),
            Direction::Down => Some(at + 1).filter(|&to| to < self.items.len()),
        };
        if let Some(to) = to {
            self.items.swap(at, to);
        }
    }
}

/// A small text button.
///
/// ```html
/// <button class="px-2 py-0.5 rounded text-muted-foreground hover:bg-ring/50 hover:text-foreground
///                active:bg-ring transition duration-150">Up</button>
/// ```
fn action(t: &Tokens) -> Tw {
    tw().px(2.0)
        .py(0.5)
        .rounded()
        .text_color(t.muted_foreground)
        .hover(|p| p.bg(common::ring(t)).text_color(t.foreground))
        .active(|p| p.bg(t.ring))
        .transition(FAST)
}

/// One row. The shift buttons that cannot move the row are inert and dimmed;
/// Remove is revealed while the row, or anything in it, is hovered.
///
/// ```html
/// <li class="group flex items-center gap-2 h-10 px-3 rounded-md border border-input
///            bg-muted hover:bg-border transition duration-150">
///   <span class="grow truncate">Lay it out</span>
///   <button class="px-2 py-0.5 rounded ...">Up</button>
///   <button class="px-2 py-0.5 rounded ... inert opacity-30">Down</button>
///   <button class="px-2 py-0.5 rounded ... opacity-0 group-hover:opacity-100">Remove</button>
/// </li>
/// ```
fn row(b: &mut B<'_, '_, State>, item: &Item, position: Position) {
    let t = common::tokens(b.ctx());
    let key = item.key;
    let movable = |tw: Tw, blocked_at: Position| {
        if position == blocked_at || position == Position::Only {
            tw.inert().opacity(Opacity::new(0.3))
        } else {
            tw
        }
    };
    b.div_with_key(
        key,
        tw().flex()
            .items_center()
            .gap(2.0)
            .h(10.0)
            .px(3.0)
            .rounded_md()
            .border(1.0)
            .border_color(t.input)
            .bg(t.muted)
            .group()
            .hover(|p| p.bg(t.border))
            .transition(FAST)
            .animate_layout(FAST),
        |b| {
            b.text(tw().grow().truncate(), &item.title);
            b.text_with_key("up", movable(action(&t), Position::First), "Up")
                .clickable()
                .on_click(move |state| state.shift(key, Direction::Up));
            b.text_with_key("down", movable(action(&t), Position::Last), "Down")
                .clickable()
                .on_click(move |state| state.shift(key, Direction::Down));
            b.text_with_key(
                "remove",
                action(&t)
                    .opacity(Opacity::TRANSPARENT)
                    .group_hover(|p| p.opacity(Opacity::OPAQUE)),
                "Remove",
            )
            .clickable()
            .on_click(move |state| state.remove(key));
        },
    );
}

/// Where a row sits in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Position {
    First,
    Middle,
    Last,
    Only,
}

impl Position {
    fn of(index: usize, len: usize) -> Self {
        match (index, len) {
            (_, 1) => Self::Only,
            (0, _) => Self::First,
            (i, n) if i + 1 == n => Self::Last,
            _ => Self::Middle,
        }
    }
}

/// ```html
/// <ul class="flex flex-col gap-1 w-full max-w-[480px] mx-auto p-4">
///   <li>...</li>
///   <li class="py-2 text-center text-muted-foreground">Nothing to do</li>
/// </ul>
/// ```
pub fn view(b: &mut B<'_, '_, State>, state: &State) {
    let muted = common::tokens(b.ctx()).muted_foreground;
    b.div(
        tw().flex()
            .flex_col()
            .gap(1.0)
            .w_full()
            .max_w_px(480.0)
            .mx_auto()
            .p(4.0),
        |b| {
            if state.items.is_empty() {
                b.text(
                    tw().py(2.0).text_color(muted).text_center(),
                    "Nothing to do",
                );
            }
            for (index, item) in state.items.iter().enumerate() {
                row(b, item, Position::of(index, state.items.len()));
            }
        },
    );
}

fn add_bar(ui: &mut egui::Ui, state: &mut State) {
    ui.horizontal(|ui| {
        let field =
            ui.add(egui::TextEdit::singleline(&mut state.draft).hint_text("What needs doing?"));
        let submitted = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if ui.button("Add").clicked() || submitted {
            let draft = std::mem::take(&mut state.draft);
            state.add(&draft);
            field.request_focus();
        }
    });
}

fn main() -> eframe::Result {
    let mut state = State::default();
    let shared = common::shared_look();
    let mut layout_state = eggshell_ui::LayoutState::new(&shared);
    let mut theme_bar = common::ThemeBar::new(&shared);
    common::launch("todo", None, move |ui| {
        let ctx = ui.ctx().clone();
        theme_bar.show(ui);
        common::adopt(&ctx, &shared);
        layout_state.set_base_text(Some(common::base_text_in(&ctx)));
        egui::Panel::top("add").show(ui, |ui| add_bar(ui, &mut state));
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(common::tokens(&ctx).background))
            .show(ui, |ui| {
                let area = ui.max_rect();
                let built = layout_state.build(ui.ctx(), |b| common::page(b, |b| view(b, &state)));
                built.layout(area).draw(&mut state, ui);
            });
    })
}
