//! A test bench for #427, rounded clipping: tables that scroll inside rounded,
//! bordered, `overflow_hidden` frames, and a splitter group of rounded panes.
//! Auto-scroll moves the tables a fraction of a point a frame, so rows pass
//! slowly under the corners.
//!
//! F12 toggles the layout debug overlay and its frame-timing readout.

use eggshell_examples::common;

use eggshell_ui::Align;
use eggshell_ui::owned::splitter::PaneSize;
use eggshell_ui::owned::table::{Column, Stripes};
use eggshell_ui::prelude::*;
use eggshell_ui::{Builder, Track, Tw, tw};

const ROWS: usize = 30;
const METHODS: [&str; 3] = ["Credit card", "PayPal", "Bank transfer"];

#[derive(Clone, Copy, PartialEq)]
pub enum Radius {
    Md,
    Lg,
    Xl,
}

impl Radius {
    fn apply(self, tw: Tw) -> Tw {
        match self {
            Self::Md => tw.rounded_md(),
            Self::Lg => tw.rounded_lg(),
            Self::Xl => tw.rounded_xl(),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum AutoScroll {
    Off,
    Down,
    Up,
}

pub struct State {
    pub header: bool,
    pub footer: bool,
    pub stripes: bool,
    pub radius: Radius,
    pub auto_scroll: AutoScroll,
    pub selected: Option<usize>,
    pub pane_selected: Option<usize>,
    pub left: PaneSize,
    pub top: PaneSize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            header: true,
            footer: true,
            stripes: false,
            radius: Radius::Md,
            auto_scroll: AutoScroll::Off,
            selected: Some(0),
            pane_selected: None,
            left: PaneSize::new(220.0),
            top: PaneSize::new(160.0),
        }
    }
}

#[derive(Clone, Copy, Debug, Hash)]
pub enum Part {
    Header,
    Footer,
    Stripes,
    Radius,
    AutoScroll,
    Table,
    Scroller,
    Group,
    Left,
    LeftSplit,
    Right,
    Top,
    TopSplit,
    Bottom,
    PaneScroller,
    PaneTable,
}

fn frame(state: &State, t: &eggshell_ui::theme::Tokens) -> Tw {
    state
        .radius
        .apply(tw().border(1.0).border_color(t.border).overflow_hidden())
}

/// Scrolls the scroll container `key` of this scope a little, when
/// auto-scroll is on.
fn drift<A: 'static>(b: &mut Builder<'_, '_, A>, key: Part, state: &State) {
    let step = match state.auto_scroll {
        AutoScroll::Off => return,
        AutoScroll::Down => 0.25,
        AutoScroll::Up => -0.25,
    };
    let id = b.id_of(key);
    b.shell().scroll_by(id, egui::vec2(0.0, step));
    b.ctx().request_repaint();
}

/// ```html
/// <div class="overflow-hidden rounded-md border"><table>…30 invoices…</table></div>
/// ```
fn table(
    b: &mut Builder<'_, '_, State>,
    (key, scroller, scroller_tw): (Part, Part, Tw),
    state: &State,
    (selected, select): (Option<usize>, fn(&mut State, usize)),
) {
    drift(b, scroller, state);
    b.scroll(scroller, scroller_tw).children(|b| {
        let mut chain = b
            .table(key)
            .named("Invoices")
            .columns([
                Column::new(Track::auto()),
                Column::new(Track::fr(1.0)),
                Column::new(Track::auto()).align(Align::End),
            ])
            .stripes(if state.stripes {
                Stripes::Alternate
            } else {
                Stripes::None
            });
        if state.header {
            chain = chain.header(|h| {
                for heading in ["Invoice", "Method", "Amount"] {
                    h.cell_text(heading);
                }
            });
        }
        if state.footer {
            chain = chain.footer(|f| {
                f.cell_text("Total");
                f.cell_text("");
                f.cell_text(format!("${}.00", ROWS * 250));
            });
        }
        let rows: Vec<usize> = (0..ROWS).collect();
        chain
            .selected(selected)
            .on_select(move |state: &mut State, row| select(state, row))
            .rows(
                &rows,
                |&row| row,
                |cells, &row| {
                    cells.cell_text(format!("INV-{:03}", row + 1));
                    cells.cell_text(METHODS[row % METHODS.len()]);
                    cells.cell_text("$250.00");
                },
            )
            .add();
    });
}

fn controls(b: &mut Builder<'_, '_, State>, state: &State) {
    b.div(tw().flex().flex_wrap().items_center().gap(4.0), |b| {
        b.div(tw().flex(), |b| {
            b.switch(Part::Header, "Header", state.header)
                .on_change(|state: &mut State, on| state.header = on);
        });
        b.div(tw().flex(), |b| {
            b.switch(Part::Footer, "Footer", state.footer)
                .on_change(|state: &mut State, on| state.footer = on);
        });
        b.div(tw().flex(), |b| {
            b.switch(Part::Stripes, "Stripes", state.stripes)
                .on_change(|state: &mut State, on| state.stripes = on);
        });
        b.segmented(
            Part::Radius,
            state.radius,
            [
                (Radius::Md, "rounded-md"),
                (Radius::Lg, "rounded-lg"),
                (Radius::Xl, "rounded-xl"),
            ],
        )
        .named("Radius")
        .on_change(|state: &mut State, radius| state.radius = radius);
        b.segmented(
            Part::AutoScroll,
            state.auto_scroll,
            [
                (AutoScroll::Off, "Still"),
                (AutoScroll::Down, "Drift down"),
                (AutoScroll::Up, "Drift up"),
            ],
        )
        .named("Auto-scroll")
        .on_change(|state: &mut State, auto| state.auto_scroll = auto);
    });
}

/// ```html
/// <div class="flex h-[420px]">
///   <div class="rounded-md border overflow-hidden bg-muted" style="width: 220px"/> <splitter/>
///   <div class="flex flex-col flex-1">
///     <div class="rounded-md border overflow-hidden bg-blue-500" style="height: 160px"/> <splitter/>
///     <div class="rounded-md border overflow-hidden">…table…</div>
///   </div>
/// </div>
/// ```
fn panes(b: &mut Builder<'_, '_, State>, state: &State) {
    let t = common::tokens(b.ctx());
    b.div_with_key(Part::Group, tw().flex().h_px(420.0).shrink_0(), |b| {
        b.div_with_key(
            Part::Left,
            frame(state, &t).w_px(state.left.into()).min_w_0(),
            |b| b.div(tw().size_full().bg(t.muted), |_| {}),
        );
        b.splitter(Part::LeftSplit)
            .before(state.left)
            .range(80.0..=600.0)
            .reset_to(220.0)
            .named("Left pane")
            .on_resize(|state: &mut State, size| state.left = size);
        b.div_with_key(
            Part::Right,
            tw().flex().flex_col().flex_1().min_w_0(),
            |b| {
                b.div_with_key(
                    Part::Top,
                    frame(state, &t).h_px(state.top.into()).min_h_0(),
                    |b| {
                        b.div(
                            tw().size_full().bg(egui::Color32::from_rgb(59, 130, 246)),
                            |_| {},
                        )
                    },
                );
                b.splitter(Part::TopSplit)
                    .before(state.top)
                    .range(40.0..=360.0)
                    .reset_to(160.0)
                    .named("Top pane")
                    .on_resize(|state: &mut State, size| state.top = size);
                b.div_with_key(
                    Part::Bottom,
                    tw().flex().flex_col().flex_1().min_h_0(),
                    |b| {
                        table(
                            b,
                            (
                                Part::PaneTable,
                                Part::PaneScroller,
                                frame(state, &t).flex_1().min_h_0(),
                            ),
                            state,
                            (state.pane_selected, |state, row| {
                                state.pane_selected = Some(row)
                            }),
                        );
                    },
                );
            },
        );
    });
}

pub fn view(b: &mut Builder<'_, '_, State>, state: &State) {
    let t = common::tokens(b.ctx());
    b.scroll("page", tw().size_full().bg(t.background).text_color(t.foreground))
        .children(|b| {
            b.div(tw().flex().flex_col().gap(4.0).p(6.0), |b| {
                controls(b, state);
                table(
                    b,
                    (
                        Part::Table,
                        Part::Scroller,
                        frame(state, &t).h_px(300.0).shrink_0(),
                    ),
                    state,
                    (state.selected, |state, row| state.selected = Some(row)),
                );
                panes(b, state);
            });
        });
}

fn main() -> eframe::Result {
    common::run_app("rounded_clip", State::default(), view)
}
