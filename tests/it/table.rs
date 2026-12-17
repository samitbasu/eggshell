//! Tables through kittest's real pointer and key events: one grid whose
//! columns line up across rows, a band per row for its rule, hover and
//! selection, and the accessibility tree.

use eggshell_ui::Align;
use eggshell_ui::owned::table::{self, Column, Stripes};
use eggshell_ui::prelude::*;
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::theme::Shadcn;
use eggshell_ui::theme::ShadcnStyle;
use eggshell_ui::{Builder, Look, TextStyle, Track, tw};
use egui::accesskit::Action;
use egui::epaint::Shape;
use egui::{Color32, Key, Modifiers, Rect, Role, Theme, Vec2, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::support::{self, focused_path};

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/table.rs"]
mod table_example;

const WINDOW: Vec2 = vec2(640.0, 480.0);

struct Invoice {
    id: u32,
    status: &'static str,
    amount: &'static str,
}

struct App {
    invoices: Vec<Invoice>,
    selection: Selection,
    selected: Option<u32>,
    selections: Vec<u32>,
    archived: Vec<u32>,
    stripes: Stripes,
}

#[derive(Clone, Copy, PartialEq)]
enum Selection {
    Off,
    On,
}

impl App {
    fn new(selection: Selection) -> Self {
        Self {
            invoices: vec![
                Invoice {
                    id: 7,
                    status: "Paid",
                    amount: "$250.00",
                },
                Invoice {
                    id: 1024,
                    status: "Pending",
                    amount: "$1,150.00",
                },
                Invoice {
                    id: 31,
                    status: "Unpaid",
                    amount: "$35.00",
                },
            ],
            selection,
            selected: None,
            selections: Vec::new(),
            archived: Vec::new(),
            stripes: Stripes::None,
        }
    }
}

#[derive(Clone, Copy, Debug, Hash)]
enum Part {
    Page,
    Invoices,
    Archive,
}

fn columns() -> [Column; 3] {
    [
        Column::new(Track::auto()),
        Column::new(Track::fr(1.0)),
        Column::new(Track::auto()).align(Align::End),
    ]
}

fn row(row: &mut eggshell_ui::owned::table::Cells<'_, '_, App>, invoice: &Invoice) {
    let id = invoice.id;
    row.cell_text(format!("INV-{id}"));
    row.cell(move |b| {
        b.text(tw(), invoice.status);
        b.button(Part::Archive, "Archive")
            .on_click(move |app: &mut App| app.archived.push(id));
    });
    row.cell_text(invoice.amount);
}

/// ```html
/// <div class="p-4">
///   <table> <thead>Invoice Status Amount</thead> <tbody>…</tbody> <tfoot>Total · $1,435.00</tfoot> </table>
/// </div>
/// ```
fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div_with_key(Part::Page, tw().p(4.0).w_full(), |b| {
        let table = b
            .table(Part::Invoices)
            .named("Invoices")
            .columns(columns())
            .stripes(app.stripes)
            .header(|h| {
                h.cell_text("Invoice");
                h.cell_text("Status");
                h.cell_text("Amount");
            })
            .footer(|f| {
                f.cell_text("Total");
                f.cell_text("");
                f.cell_text("$1,435.00");
            });
        match app.selection {
            Selection::Off => table.rows(&app.invoices, |invoice| invoice.id, row).add(),
            Selection::On => table
                .selected(app.selected)
                .on_select(|app: &mut App, id| {
                    app.selected = Some(id);
                    app.selections.push(id);
                })
                .rows(&app.invoices, |invoice| invoice.id, row)
                .add(),
        }
    });
}

fn harness(selection: Selection) -> Driver<App> {
    let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
    let mut d = support::driver(
        WINDOW,
        TextStyle::new(tokens.text_role(), tokens.foreground),
        App::new(selection),
        view,
    )
    .build();
    d.frames(3);
    d
}

const TABLE: &str = "/Page/Invoices";

fn band(name: &str) -> String {
    format!("{TABLE}/{name}")
}

fn cell(band: &str, column: usize) -> String {
    format!("{TABLE}/({band}, {column})")
}

fn table_look(d: &Driver<App>) -> eggshell_ui::contract::TableLook {
    d.shell().look().table.clone()
}

/// The padding beside a body cell's content in `look`.
fn cell_padding(look: &Look) -> f32 {
    let padding = support::part(look, table::Part::Cell)
        .taffy_style_at(look.tokens.spacing)
        .padding;
    padding.left.into_raw().value()
}

/// The height of a header cell in `look`.
fn header_height(look: &Look) -> f32 {
    let size = support::part(look, table::Part::Head)
        .taffy_style_at(look.tokens.spacing)
        .size;
    size.height.into_raw().value()
}

/// shadcn's `hover:bg-muted/50` and `data-[state=selected]:bg-muted`, in
/// the theme `d` draws.
fn hover(d: &Driver<App>) -> Color32 {
    d.shell().look().tokens.muted.gamma_multiply(0.5)
}

fn selected(d: &Driver<App>) -> Color32 {
    d.shell().look().tokens.muted
}

fn press<A>(d: &mut Driver<A>, key: Key) {
    d.harness().key_press_modifiers(Modifiers::NONE, key);
    d.frames(3);
}

/// The fill of the box last painted over the band `name`: the box, not the
/// focus ring drawn over the same rect.
fn fill_of(d: &Driver<App>, name: &str) -> Option<Color32> {
    let rect = d.rect(Target::suffix(&band(name)));
    support::shapes(d)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::Rect(r) if support::same(r.rect, rect) && r.stroke.width == 0.0 => Some(r.fill),
            _ => None,
        })
        .next_back()
}

/// Tabs into the view from past the rig's bar.
fn tab_in<A>(d: &mut Driver<A>) {
    support::drive_past_bar(d);
    press(d, Key::Tab);
}

/// Whether a strip of `color` lies along the bottom edge of `rect`.
fn rule_under(d: &Driver<App>, rect: Rect, color: Color32) -> bool {
    support::shapes(d).into_iter().any(|shape| match shape {
        Shape::Rect(r) => {
            r.fill == color
                && (r.rect.bottom() - rect.bottom()).abs() < 0.6
                && r.rect.height() < 2.0
                && (r.rect.width() - rect.width()).abs() < 0.6
        }
        _ => false,
    })
}

mod layout {
    use super::*;

    #[test]
    fn content_sized_columns_line_up_across_rows() {
        let d = harness(Selection::Off);
        let header = d.rect(Target::suffix(&cell("Header", 0)));
        let rows = ["Row(7)", "Row(1024)", "Row(31)", "Footer"]
            .map(|band| d.rect(Target::suffix(&cell(band, 0))));
        for rect in rows {
            assert_eq!((rect.left(), rect.right()), (header.left(), header.right()));
        }
        let narrow = support::shapes(&d)
            .into_iter()
            .find_map(|shape| match shape {
                Shape::Text(t) if t.galley.text() == "INV-7" => Some(t.galley.rect.width()),
                _ => None,
            })
            .expect("INV-7 is drawn");
        assert!(
            header.width() > narrow + 2.0 * cell_padding(&d.shell().look()),
            "the column is as wide as its widest cell"
        );
    }

    #[test]
    fn the_header_is_the_looks_height_and_bands_span_the_table() {
        let d = harness(Selection::Off);
        let table = d.rect(Target::suffix(TABLE));
        let header = d.rect(Target::suffix(&band("Header")));
        // shadcn's `h-10` head cells, and the row's `border-b` under them (#629).
        let rule = 1.0;
        assert!((header.height() - header_height(&d.shell().look()) - rule).abs() < 0.6);
        for name in ["Header", "Row(7)", "Row(1024)", "Row(31)", "Footer"] {
            let band = d.rect(Target::suffix(&band(name)));
            assert_eq!(
                (band.left(), band.right()),
                (table.left(), table.right()),
                "{name}"
            );
        }
        let first = d.rect(Target::suffix(&cell("Row(7)", 0)));
        let row = d.rect(Target::suffix(&band("Row(7)")));
        assert_eq!(
            (first.top(), first.bottom() + rule),
            (row.top(), row.bottom())
        );
    }

    #[test]
    fn an_end_column_aligns_header_and_body_text_to_its_end() {
        let d = harness(Selection::Off);
        let padding = cell_padding(&d.shell().look());
        for (band, text) in [
            ("Header", "Amount"),
            ("Row(7)", "$250.00"),
            ("Footer", "$1,435.00"),
        ] {
            let cell = d.rect(Target::suffix(&cell(band, 2)));
            let right = support::shapes(&d)
                .into_iter()
                .find_map(|shape| match shape {
                    Shape::Text(t) if t.galley.text() == text => {
                        Some(t.visual_bounding_rect().right())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{text} is drawn"));
            assert!(
                (right - (cell.right() - padding)).abs() < 1.5,
                "{text}: {right} in {cell:?}"
            );
        }
    }

    #[test]
    fn rows_are_ruled_except_the_last() {
        let d = harness(Selection::Off);
        let rule = d.shell().look().tokens.border;
        for name in ["Header", "Row(7)", "Row(1024)"] {
            assert!(
                rule_under(&d, d.rect(Target::suffix(&band(name))), rule),
                "{name}"
            );
        }
        assert!(!rule_under(
            &d,
            d.rect(Target::suffix(&band("Row(31)"))),
            rule
        ));
    }
}

mod text {
    use super::*;

    fn family(d: &Driver<App>, text: &str) -> egui::FontFamily {
        d.painted().expect(text).galley().job.sections[0]
            .format
            .font_id
            .family
            .clone()
    }

    #[test]
    fn the_footer_s_weight_reaches_the_text_of_its_cells() {
        let d = harness(Selection::Off);
        let medium = family(&d, "Invoice");
        assert_ne!(
            medium,
            family(&d, "INV-7"),
            "precondition: a medium head and a normal cell draw in different faces"
        );
        assert_eq!(family(&d, "Total"), medium);
        assert_eq!(family(&d, "$1,435.00"), medium);
    }

    #[test]
    fn a_rule_on_a_body_row_colors_the_text_of_its_cells() {
        const INK: Color32 = Color32::from_rgb(200, 30, 30);
        let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
        let mut d = support::driver(
            WINDOW,
            TextStyle::new(tokens.text_role(), tokens.foreground),
            App::new(Selection::Off),
            view,
        )
        .look(&eggshell_ui::SharedLook::new(support::shadcn_with(
            |look| {
                look.sheet
                    .as_app()
                    .rule(table::Part::Row, |b| b.text_color(INK));
            },
        )))
        .build();
        d.frames(3);
        assert_eq!(d.painted().expect("INV-7").color(), INK);
        assert_eq!(
            d.painted().expect("$35.00").color(),
            INK,
            "the last row too"
        );
        assert_ne!(d.painted().expect("Total").color(), INK, "not the footer");
    }

    #[test]
    fn the_footer_is_ruled_above_and_not_below() {
        let d = harness(Selection::Off);
        let rule = d.shell().look().tokens.border;
        let footer = d.rect(Target::suffix(&band("Footer")));
        let rule_over = support::shapes(&d).into_iter().any(|shape| match shape {
            Shape::Rect(r) => {
                r.fill == rule
                    && (r.rect.top() - footer.top()).abs() < 0.6
                    && r.rect.height() < 2.0
                    && (r.rect.width() - footer.width()).abs() < 0.6
            }
            _ => false,
        });
        assert!(rule_over, "precondition: the footer's border-t is drawn");
        assert!(!rule_under(&d, footer, rule));
    }
}

mod stripe {
    use super::*;

    const STRIPE: Color32 = Color32::from_rgb(200, 220, 240);

    fn striped(look: &mut Look) {
        look.sheet
            .as_app()
            .rule_when(table::Part::Row, table::Part::striped_row(), |t| {
                t.bg(STRIPE)
            });
    }

    fn striped_fills(stripes: Stripes) -> [bool; 5] {
        let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
        let mut d = support::driver(
            WINDOW,
            TextStyle::new(tokens.text_role(), tokens.foreground),
            App {
                stripes,
                ..App::new(Selection::Off)
            },
            view,
        )
        .look(&eggshell_ui::SharedLook::new(support::shadcn_with(striped)))
        .build();
        d.frames(3);
        ["Header", "Row(7)", "Row(1024)", "Row(31)", "Footer"]
            .map(|name| fill_of(&d, name) == Some(STRIPE))
    }

    #[test]
    fn a_stripe_fills_every_second_body_row() {
        assert_eq!(
            striped_fills(Stripes::Alternate),
            [false, false, true, false, false]
        );
    }

    #[test]
    fn a_table_is_striped_only_when_it_asks() {
        assert_eq!(striped_fills(Stripes::None), [false; 5]);
    }

    /// The preset's own stripe, `muted/30`.
    fn stripe(d: &Driver<App>) -> Color32 {
        d.shell().look().tokens.muted.gamma_multiply(0.3)
    }

    fn striped_selectable() -> Driver<App> {
        let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
        let mut d = support::driver(
            WINDOW,
            TextStyle::new(tokens.text_role(), tokens.foreground),
            App {
                stripes: Stripes::Alternate,
                ..App::new(Selection::On)
            },
            view,
        )
        .build();
        d.frames(3);
        d
    }

    fn select(d: &mut Driver<App>, row: &str) {
        d.click(Target::suffix(&cell(row, 0)));
        d.hover(egui::pos2(1.0, 1.0)).frames(12);
    }

    #[test]
    fn a_selected_striped_row_paints_the_selection_as_an_unstriped_one_does() {
        let mut d = striped_selectable();
        let stripe = stripe(&d);
        assert_eq!(
            fill_of(&d, "Row(1024)"),
            Some(stripe),
            "Row(1024) is striped"
        );
        assert_ne!(fill_of(&d, "Row(31)"), Some(stripe), "Row(31) is not");

        select(&mut d, "Row(1024)");
        assert_eq!(d.app().selected, Some(1024));
        let striped = fill_of(&d, "Row(1024)");

        select(&mut d, "Row(31)");
        assert_eq!(d.app().selected, Some(31));
        let plain = fill_of(&d, "Row(31)");

        assert_eq!(striped, Some(selected(&d)));
        assert_eq!(striped, plain);
        assert_eq!(
            fill_of(&d, "Row(1024)"),
            Some(stripe),
            "deselected, the row is striped again"
        );
    }

    #[test]
    fn hovering_a_striped_row_fills_it_as_any_row() {
        let mut d = striped_selectable();
        assert_eq!(fill_of(&d, "Row(1024)"), Some(stripe(&d)), "precondition");
        let at = d.rect(Target::suffix(&cell("Row(1024)", 0))).center();
        d.hover(at);
        d.frames(12);
        assert_eq!(fill_of(&d, "Row(1024)"), Some(hover(&d)));
    }

    #[test]
    fn hovering_a_selected_striped_row_keeps_the_selection() {
        let mut d = striped_selectable();
        select(&mut d, "Row(1024)");
        let at = d.rect(Target::suffix(&cell("Row(1024)", 0))).center();
        d.hover(at);
        d.frames(12);
        assert_eq!(fill_of(&d, "Row(1024)"), Some(selected(&d)));
    }
}

mod hover {
    use super::*;

    #[test]
    fn hovering_a_cell_fills_its_row() {
        let mut d = harness(Selection::Off);
        let hover = hover(&d);
        assert_ne!(fill_of(&d, "Row(1024)"), Some(hover));
        let at = d.rect(Target::suffix(&cell("Row(1024)", 0))).center();
        d.hover(at);
        d.frames(12);
        assert_eq!(fill_of(&d, "Row(1024)"), Some(hover));
        assert_ne!(fill_of(&d, "Row(7)"), Some(hover));
    }

    #[test]
    fn a_button_in_a_cell_keeps_its_row_hovered() {
        let mut d = harness(Selection::Off);
        let hover = hover(&d);
        let button = d.rect(Target::suffix(&format!("{TABLE}/(Row(1024), 1)/Archive")));
        assert!(
            d.rect(Target::suffix(&band("Row(1024)")))
                .contains_rect(button),
            "the button lies over the row"
        );
        d.hover(button.center());
        d.frames(12);
        assert_eq!(fill_of(&d, "Row(1024)"), Some(hover));
    }

    #[test]
    fn the_header_and_footer_do_not_hover() {
        let mut d = harness(Selection::Off);
        for name in ["Header", "Footer"] {
            let resting = fill_of(&d, name);
            let at = d.rect(Target::suffix(&band(name))).center();
            d.hover(at);
            d.frames(12);
            assert_eq!(fill_of(&d, name), resting, "{name}");
        }
    }
}

mod selection {
    use super::*;

    #[test]
    fn clicking_a_row_selects_it_and_fills_it() {
        let mut d = harness(Selection::On);
        d.click(Target::suffix(&cell("Row(31)", 0)));
        d.frames(12);
        assert_eq!(d.app().selected, Some(31));
        let selected = selected(&d);
        assert_eq!(fill_of(&d, "Row(31)"), Some(selected));
    }

    #[test]
    fn an_app_rule_on_the_selected_row_part_fills_the_selected_row() {
        let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
        let mut d = support::driver(
            WINDOW,
            TextStyle::new(tokens.text_role(), tokens.foreground),
            App::new(Selection::On),
            view,
        )
        .look(&eggshell_ui::SharedLook::new(support::shadcn_with(
            |look| {
                look.sheet.as_app().rule_when(
                    eggshell_ui::owned::table::Part::Row,
                    eggshell_ui::sheet::when().aria(eggshell_ui::Aria::Selected),
                    |b| b.bg(Color32::RED),
                );
            },
        )))
        .build();
        d.frames(3);
        assert_ne!(fill_of(&d, "Row(31)"), Some(Color32::RED), "precondition");
        d.click(Target::suffix(&cell("Row(31)", 0)));
        // Off the row: the preset's hover paints over any row's fill.
        d.hover(egui::pos2(1.0, 1.0)).frames(12);
        assert_eq!(d.app().selected, Some(31));
        assert_eq!(fill_of(&d, "Row(31)"), Some(Color32::RED));
        assert_ne!(
            fill_of(&d, "Row(7)"),
            Some(Color32::RED),
            "only the selected row"
        );
    }

    fn copied(d: &mut Driver<App>) -> Option<String> {
        d.event(egui::Event::Copy);
        d.harness()
            .output()
            .platform_output
            .commands
            .iter()
            .find_map(|command| match command {
                egui::OutputCommand::CopyText(text) => Some(text.clone()),
                _ => None,
            })
    }

    /// Where the text `shown` is painted, checked to lie over the band `row`.
    fn text_over(d: &Driver<App>, shown: &str, row: &str) -> Rect {
        let text = d.painted().expect(shown).rect();
        assert!(
            d.rect(Target::suffix(&band(row))).contains_rect(text),
            "precondition: {shown} lies over {row}"
        );
        text
    }

    #[test]
    fn a_click_on_a_cells_text_selects_its_row() {
        let mut d = harness(Selection::On);
        let text = text_over(&d, "INV-31", "Row(31)");
        support::press_and_release(&mut d, text.center());
        d.frames(4);
        assert_eq!(d.app().selected, Some(31));
    }

    #[test]
    fn a_drag_across_a_cells_text_selects_the_text_and_not_the_row() {
        let mut d = harness(Selection::On);
        let text = text_over(&d, "INV-1024", "Row(1024)");
        d.drag(
            text.left_center() + vec2(1.0, 0.0),
            text.right_center() - vec2(1.0, 0.0),
        );
        assert_eq!(copied(&mut d).as_deref(), Some("INV-1024"));
        assert_eq!(d.app().selections, Vec::<u32>::new());
    }

    /// As a browser's `dblclick` on text in a clickable `<tr>`: the word is
    /// selected and the row takes the clicks.
    #[test]
    fn a_double_click_on_a_cells_word_selects_the_word_and_the_row() {
        let mut d = harness(Selection::On);
        let text = text_over(&d, "Pending", "Row(1024)");
        d.double_click(text.center());
        d.frames(4);
        assert_eq!(copied(&mut d).as_deref(), Some("Pending"));
        assert_eq!(d.app().selected, Some(1024));
    }

    #[test]
    fn a_button_in_a_row_does_not_select_it() {
        let mut d = harness(Selection::On);
        d.click(Target::suffix(&format!("{TABLE}/(Row(7), 1)/Archive")));
        d.frames(12);
        assert_eq!(d.app().archived, vec![7]);
        assert_eq!(d.app().selections, Vec::<u32>::new());
    }

    #[test]
    fn tab_skips_the_rows_and_reaches_the_controls_in_their_cells() {
        let mut d = harness(Selection::On);
        d.app_mut().selected = Some(1024);
        d.frames(2);
        let archive = |row: &str| format!("{TABLE}/({row}, 1)/Archive");
        let stops = [archive("Row(7)"), archive("Row(1024)"), archive("Row(31)")];
        tab_in(&mut d);
        for (index, stop) in stops.iter().enumerate() {
            if index > 0 {
                press(&mut d, Key::Tab);
            }
            assert_eq!(focused_path(&d).as_deref(), Some(stop.as_str()));
        }
    }

    #[test]
    fn a_clicked_row_takes_no_focus_and_draws_no_ring() {
        let mut d = harness(Selection::On);
        d.click(Target::suffix(&cell("Row(1024)", 0)));
        d.frames(12);
        assert_eq!(d.app().selected, Some(1024));
        assert_eq!(focused_path(&d), None);
        let row = d.rect(Target::suffix(&band("Row(1024)")));
        let ringed = support::shapes(&d)
            .into_iter()
            .any(|shape| matches!(shape, Shape::Rect(r) if support::same(r.rect, row) && r.stroke.width > 0.0));
        assert!(!ringed, "no ring is drawn on the row");
    }

    #[test]
    fn keys_do_not_move_the_selection() {
        let mut d = harness(Selection::On);
        d.click(Target::suffix(&cell("Row(7)", 0)));
        d.frames(12);
        for key in [Key::ArrowDown, Key::End, Key::Space] {
            press(&mut d, key);
        }
        assert_eq!(d.app().selections, vec![7]);
    }
}

mod access {
    use super::*;

    #[test]
    fn the_table_rows_and_cells_are_described() {
        let d = harness(Selection::On);
        let table = d.harness().get_by_role(Role::Table);
        assert_eq!(table.accesskit_node().label().as_deref(), Some("Invoices"));
        assert_eq!(table.accesskit_node().data().row_count(), Some(5));
        assert_eq!(table.accesskit_node().data().column_count(), Some(3));
        let rows: Vec<_> = d.harness().get_all_by_role(Role::Row).collect();
        assert_eq!(rows.len(), 5);
        let indices: Vec<_> = rows
            .iter()
            .map(|row| row.accesskit_node().data().row_index())
            .collect();
        assert_eq!(indices, [0, 1, 2, 3, 4].map(Some));
        let headers: Vec<_> = d
            .harness()
            .get_all_by_role(Role::ColumnHeader)
            .map(|header| {
                (
                    header.accesskit_node().label(),
                    header.accesskit_node().data().column_index(),
                )
            })
            .collect();
        assert_eq!(
            headers,
            [("Invoice", 0), ("Status", 1), ("Amount", 2)]
                .map(|(name, index)| (Some(name.to_owned()), Some(index)))
        );
        let amount = d
            .harness()
            .get_all_by_role(Role::Cell)
            .find(|cell| cell.accesskit_node().label().as_deref() == Some("$35.00"))
            .expect("the amount cell");
        assert_eq!(
            (
                amount.accesskit_node().data().row_index(),
                amount.accesskit_node().data().column_index()
            ),
            (Some(3), Some(2))
        );
    }

    #[test]
    fn a_control_in_a_cell_is_in_the_cell_and_the_cell_in_its_row() {
        let d = harness(Selection::On);
        let archives: Vec<_> = d
            .harness()
            .get_all_by_role_and_label(Role::Button, "Archive")
            .collect();
        assert_eq!(archives.len(), 3, "precondition: one per invoice");
        for archive in archives {
            let cell = archive
                .accesskit_node()
                .parent()
                .into_iter()
                .flat_map(|node| std::iter::successors(Some(node), |node| node.parent()))
                .find(|node| node.role() != Role::GenericContainer)
                .expect("the button is in a node");
            assert_eq!(cell.role(), Role::Cell);
            assert_eq!(cell.data().column_index(), Some(1));
            assert_eq!(
                support::container_of(cell).map(|(role, _)| role),
                Some(Role::Row)
            );
        }
    }

    #[test]
    fn a_selectable_row_reports_whether_it_is_selected() {
        let mut d = harness(Selection::On);
        d.app_mut().selected = Some(1024);
        d.frames(2);
        let selected: Vec<_> = d
            .harness()
            .get_all_by_role(Role::Row)
            .map(|row| row.accesskit_node().is_selected())
            .collect();
        assert_eq!(selected, [None, Some(false), Some(true), Some(false), None]);
    }

    #[test]
    fn a_selectable_row_is_not_focusable() {
        let d = harness(Selection::On);
        let focusable: Vec<_> = d
            .harness()
            .get_all_by_role(Role::Row)
            .map(|row| row.accesskit_node().data().supports_action(Action::Focus))
            .collect();
        assert_eq!(focusable, [false; 5]);
    }
}

mod misuse {
    use super::*;

    /// INV-7 has one cell and INV-1024 four, in a table of three columns.
    fn ragged(b: &mut Builder<'_, '_, App>, app: &App) {
        b.div_with_key(Part::Page, tw().p(4.0).w_full(), |b| {
            b.table(Part::Invoices)
                .columns(columns())
                .rows(
                    &app.invoices,
                    |invoice| invoice.id,
                    |row, invoice| {
                        let cells = match invoice.id {
                            7 => 1,
                            1024 => 4,
                            _ => 3,
                        };
                        for column in 0..cells {
                            row.cell_text(format!("{}.{column}", invoice.id));
                        }
                    },
                )
                .add();
        });
    }

    #[test]
    fn a_row_drops_cells_past_the_columns_and_leaves_missing_ones_blank() {
        let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
        let mut d = support::driver(
            WINDOW,
            TextStyle::new(tokens.text_role(), tokens.foreground),
            App::new(Selection::Off),
            ragged,
        )
        .build();
        d.frames(3);
        let nodes = &support::nodes(&d);
        let has =
            |band: &str, column: usize| nodes.iter().any(|(path, _)| *path == cell(band, column));
        assert!(has("Row(1024)", 2), "precondition: the long row is drawn");
        assert!(!has("Row(1024)", 3), "the fourth cell is dropped");
        assert!(
            (1..3).all(|column| !has("Row(7)", column)),
            "the short row has one cell"
        );
        let table = d.rect(Target::suffix(TABLE));
        for name in ["Row(7)", "Row(1024)", "Row(31)"] {
            let band = d.rect(Target::suffix(&band(name)));
            assert_eq!(
                (band.left(), band.right()),
                (table.left(), table.right()),
                "{name}"
            );
        }
        let last = d.rect(Target::suffix(&cell("Row(1024)", 2)));
        assert_eq!(
            last.right(),
            d.rect(Target::suffix(&cell("Row(31)", 2))).right()
        );
        d.expect_reported(eggshell_ui::Problem::TableShape);
    }
}

mod preset {
    use super::*;

    #[test]
    fn shadcn_draws_its_table() {
        let preset = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
        let t = &preset;
        let look = eggshell_ui::Look::new(&preset);
        assert_eq!(header_height(&look), 40.0);
        assert_eq!(cell_padding(&look), 8.0);
        let stripe = support::part_at(
            &look,
            table::Part::Row,
            &[eggshell_ui::sheet::Key::Attr("stripe", "odd")],
        )
        .paint_classes()
        .background;
        assert_eq!(stripe, Some(t.muted.gamma_multiply(0.3)));
        assert_ne!(
            stripe,
            Some(t.muted.gamma_multiply(0.5)),
            "a hovered stripe still changes"
        );
    }
}

mod example {
    use super::*;

    type Example = Driver<table_example::Invoices>;

    fn example() -> Example {
        let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
        let mut d = support::driver(
            vec2(760.0, 520.0),
            TextStyle::new(tokens.text_role(), tokens.foreground),
            table_example::Invoices::default(),
            table_example::view,
        )
        .build();
        d.frames(3);
        d
    }

    fn path_ending(d: &Example, end: &str) -> String {
        support::nodes(d)
            .iter()
            .find(|(path, _)| path.ends_with(end))
            .map(|(path, _)| path.clone())
            .unwrap_or_else(|| panic!("the example has a node ending {end}"))
    }

    #[test]
    fn a_click_on_a_row_selects_it() {
        let mut d = example();
        let row = path_ending(&d, "/Row(\"INV-003\")");
        d.click(Target::suffix(&row)).frames(3);
        assert_eq!(d.app().selected, Some("INV-003"));
    }

    #[test]
    fn the_checkbox_selects_its_row_by_click_and_by_keys() {
        let mut d = example();
        let pick = path_ending(&d, "(Row(\"INV-004\"), 0)/Pick/Box");
        d.click(Target::suffix(&pick)).frames(3);
        assert_eq!(d.app().selected, Some("INV-004"));
        d.click(Target::suffix(&pick)).frames(3);
        assert_eq!(d.app().selected, None);
        tab_in(&mut d);
        assert_eq!(
            focused_path(&d),
            Some(path_ending(&d, "(Row(\"INV-001\"), 0)/Pick/Box"))
        );
        press(&mut d, Key::Space);
        assert_eq!(d.app().selected, Some("INV-001"));
    }

    #[test]
    fn the_menu_button_does_not_select_its_row() {
        let mut d = example();
        let menu = path_ending(&d, "(Row(\"INV-002\"), 5)/Menu");
        d.click(Target::suffix(&menu)).frames(3);
        assert_eq!(d.app().selected, None);
    }
}

mod shape {
    use eggshell_ui::Problem;
    use eggshell_ui::testing::Headless;

    use super::*;

    #[test]
    fn a_row_of_too_few_or_too_many_cells_is_reported_and_the_extra_is_dropped() {
        let mut headless = Headless::new(vec2(400.0, 200.0));
        let rows = [1_u32, 2];
        let placed = headless.layout(&(), |b: &mut Builder<'_, '_, ()>, _| {
            b.table("t")
                .named("T")
                .columns(columns())
                .rows(
                    &rows,
                    |row| *row,
                    |cells, row| {
                        let texts: &[&str] = if *row == 1 {
                            &["short"]
                        } else {
                            &["a", "b", "c", "extra"]
                        };
                        for text in texts {
                            cells.cell_text(*text);
                        }
                    },
                )
                .add();
        });
        let messages: Vec<String> = headless
            .reports()
            .into_iter()
            .filter(|report| report.problem == Problem::TableShape)
            .map(|report| report.message)
            .collect();
        assert_eq!(messages.len(), 2, "{messages:#?}");
        assert!(
            messages[0].contains("1 cells for 3 columns"),
            "{}",
            messages[0]
        );
        assert!(
            messages[1].contains("past its 3 columns"),
            "{}",
            messages[1]
        );
        assert!(
            placed.try_at("t").is_some(),
            "precondition: the table is laid out"
        );
        let shown = |text: &str| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| placed.at("t").text(text)))
                .is_ok()
        };
        assert!(
            shown("short") && shown("c"),
            "precondition: the text query finds cells"
        );
        assert!(!shown("extra"));
    }

    #[test]
    fn a_table_of_whole_rows_reports_nothing() {
        let _d = harness(Selection::Off);
    }
}

/// The table fields a typeset needs (#355): its own top-bottom padding, a
/// header sized by padding, a flush first column and a rule under the last
/// row, each set in a `with_look` scope.
mod spacing {
    use super::*;

    const LINE: f32 = 20.0;

    fn view<A: 'static>(b: &mut Builder<'_, '_, A>, edit: fn(&mut Look)) {
        b.with_look(edit, |b| {
            b.table("t")
                .columns([Column::new(Track::auto()), Column::new(Track::auto())])
                .header(|h| {
                    h.cell_text("Name");
                    h.cell_text("Kind");
                })
                .rows(
                    &[1, 2],
                    |row| *row,
                    |cells, _| {
                        cells.cell_text("alpha");
                        cells.cell_text("beta");
                    },
                )
                .add();
        });
    }

    fn harness(edit: fn(&mut Look)) -> Driver<fn(&mut Look)> {
        let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
        let mut text = tokens.text_role();
        text.line_height = LINE;
        let mut d = support::driver(
            WINDOW,
            TextStyle::new(text, tokens.foreground),
            edit,
            |b, edit| view(b, *edit),
        )
        .build();
        d.frames(3);
        d
    }

    fn cell(d: &Driver<fn(&mut Look)>, band: &str, column: usize) -> Rect {
        d.rect(Target::suffix(&format!("/\"t\"/({band}, {column})")))
    }

    #[test]
    fn a_first_column_inset_moves_only_the_first_columns_text() {
        let d = harness(|look| {
            for part in [
                table::Part::Head,
                table::Part::Cell,
                table::Part::FooterCell,
            ] {
                look.sheet
                    .as_app()
                    .rule_when(part, table::Part::first_column(), |t| t.pl_px(0.0));
            }
        });
        let padding = cell_padding(&d.shell().look());
        let (first, second) = (cell(&d, "Row(1)", 0), cell(&d, "Row(1)", 1));
        let alpha = d.painted().expect("alpha").pos();
        let beta = d.painted().expect("beta").pos();
        assert!(
            (alpha.x - first.left()).abs() < 0.6,
            "flush: {alpha:?} in {first:?}"
        );
        assert!(
            (beta.x - second.left() - padding).abs() < 0.6,
            "padded: {beta:?}"
        );
        let name = d.painted().expect("Name").pos();
        assert!(
            (name.x - cell(&d, "Header", 0).left()).abs() < 0.6,
            "the header too"
        );
    }

    #[test]
    fn rule_below_last_rules_off_the_last_row() {
        let rule = |d: &Driver<fn(&mut Look)>| {
            let last = d.rect(Target::suffix("/\"t\"/Row(2)"));
            let color = d.shell().look().tokens.border;
            support::shapes(d).into_iter().any(|shape| match shape {
                Shape::Rect(r) => {
                    r.fill == color
                        && (r.rect.bottom() - last.bottom()).abs() < 0.6
                        && r.rect.height() < 2.0
                }
                _ => false,
            })
        };
        assert!(!rule(&harness(|_| {})), "open by default");
        assert!(rule(&harness(|look| {
            look.sheet
                .as_app()
                .rule_when(table::Part::Row, table::Part::last_row(), |t| {
                    t.border_b(1.0)
                });
        })));
    }
}

mod groups {
    use super::*;
    use egui_kittest::kittest::AccessKitNode;

    const GROUPED: &str = "/Page/\"Grouped\"";

    fn grouped_band(name: &str) -> String {
        format!("{GROUPED}/{name}")
    }

    fn grouped_cell(band: &str, column: usize) -> String {
        format!("{GROUPED}/({band}, {column})")
    }

    /// ```html
    /// <table>
    ///   <tbody><tr><th scope="rowgroup" colspan="3">Paid</th></tr> INV-7 </tbody>
    ///   <tbody><tr><th scope="rowgroup" colspan="3">Open</th></tr> INV-1024 INV-31 </tbody>
    /// </table>
    /// ```
    fn grouped(b: &mut Builder<'_, '_, App>, app: &App) {
        b.div_with_key(Part::Page, tw().p(4.0).w_full(), |b| {
            let sections: [(&str, &[u32]); 2] = [("Paid", &[7]), ("Open", &[1024, 31])];
            let table = b
                .table("Grouped")
                .named("Grouped")
                .columns(columns())
                .stripes(app.stripes);
            let body = |rows: &mut eggshell_ui::owned::table::Rows<'_, '_, App, u32>| {
                for (title, ids) in sections {
                    rows.group(title);
                    for id in ids {
                        let invoice = app.invoices.iter().find(|invoice| invoice.id == *id);
                        if let Some(invoice) = invoice {
                            rows.row(invoice.id, |cells| row(cells, invoice));
                        }
                    }
                }
            };
            match app.selection {
                Selection::Off => table.rows_with(body),
                Selection::On => table
                    .selected(app.selected)
                    .on_select(|app: &mut App, id| {
                        app.selected = Some(id);
                        app.selections.push(id);
                    })
                    .rows_with(body),
            }
        });
    }

    /// A group fill unlike any other fill of the preset.
    const GROUP: Color32 = Color32::from_rgb(220, 240, 200);

    fn group_filled(look: &mut Look) {
        look.sheet.rule(table::Part::Group, |t| t.bg(GROUP));
    }

    fn harness_of(app: App) -> Driver<App> {
        let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
        let mut d = support::driver(
            WINDOW,
            TextStyle::new(tokens.text_role(), tokens.foreground),
            app,
            grouped,
        )
        .look(&eggshell_ui::SharedLook::new(support::shadcn_with(
            group_filled,
        )))
        .build();
        d.frames(3);
        d
    }

    fn group_fill(d: &Driver<App>, name: &str) -> Option<Color32> {
        let rect = d.rect(Target::suffix(&grouped_band(name)));
        support::shapes(d)
            .into_iter()
            .filter_map(|shape| match shape {
                Shape::Rect(r) if support::same(r.rect, rect) && r.stroke.width == 0.0 => {
                    Some(r.fill)
                }
                _ => None,
            })
            .next_back()
    }

    #[test]
    fn a_group_row_spans_every_column() {
        let d = harness_of(App::new(Selection::Off));
        assert!(columns().len() > 1, "precondition: more than one column");
        let title = d.rect(Target::suffix(&grouped_cell("Group(1)", 0)));
        let first = d.rect(Target::suffix(&grouped_cell("Row(1024)", 0)));
        let last = d.rect(Target::suffix(&grouped_cell("Row(1024)", 2)));
        assert_eq!((title.left(), title.right()), (first.left(), last.right()));
        let band = d.rect(Target::suffix(&grouped_band("Group(1)")));
        let rule = 1.0;
        assert_eq!(
            (title.top(), title.bottom() + rule),
            (band.top(), band.bottom()),
            "the band is its cell and its rule"
        );
        assert!(
            band.bottom() <= first.top() + 0.5,
            "the group row heads its rows"
        );
    }

    #[test]
    fn a_group_row_is_neither_selected_nor_hovered() {
        let mut d = harness_of(App::new(Selection::On));
        assert_eq!(group_fill(&d, "Group(0)"), Some(GROUP), "precondition");
        d.click(Target::suffix(&grouped_cell("Group(0)", 0)));
        d.frames(12);
        assert_eq!(d.app().selected, None);
        assert_eq!(
            group_fill(&d, "Group(0)"),
            Some(GROUP),
            "the pointer on it does not hover it"
        );
        d.click(Target::suffix(&grouped_cell("Row(31)", 0)));
        d.frames(12);
        assert_eq!(
            d.app().selected,
            Some(31),
            "precondition: rows still select"
        );
    }

    #[test]
    fn stripes_count_afresh_after_each_group_row() {
        let mut d = harness_of(App {
            stripes: Stripes::Alternate,
            ..App::new(Selection::Off)
        });
        d.frames(3);
        let stripe = d.shell().look().tokens.muted.gamma_multiply(0.3);
        assert_ne!(
            stripe,
            Color32::TRANSPARENT,
            "precondition: the preset stripes"
        );
        let fills = ["Group(0)", "Row(7)", "Group(1)", "Row(1024)", "Row(31)"]
            .map(|name| group_fill(&d, name) == Some(stripe));
        assert_eq!(fills, [false, false, false, false, true]);
    }

    fn ancestor_roles(node: AccessKitNode<'_>) -> Vec<(Role, Option<String>)> {
        let mut roles = Vec::new();
        let mut at = node.parent();
        while let Some(node) = at {
            roles.push((node.role(), node.label()));
            at = node.parent();
        }
        roles
    }

    fn row_named(d: &Driver<App>, cell: &str) -> Vec<(Role, Option<String>)> {
        let node = d
            .harness()
            .get_all_by_role(Role::Cell)
            .find(|node| node.accesskit_node().label().as_deref() == Some(cell))
            .unwrap_or_else(|| panic!("the cell {cell}"));
        ancestor_roles(node.accesskit_node())
            .into_iter()
            .filter(|(role, _)| *role != Role::GenericContainer)
            .collect()
    }

    #[test]
    fn a_group_row_is_a_row_header_spanning_the_table() {
        let d = harness_of(App::new(Selection::Off));
        let headers: Vec<_> = d
            .harness()
            .get_all_by_role(Role::RowHeader)
            .map(|header| {
                let data = header.accesskit_node();
                (
                    data.label(),
                    data.data().row_index(),
                    data.data().column_index(),
                    data.data().column_span(),
                )
            })
            .collect();
        assert_eq!(
            headers,
            [
                (Some("Paid".to_owned()), Some(0), Some(0), Some(3)),
                (Some("Open".to_owned()), Some(2), Some(0), Some(3)),
            ]
        );
        let table = d.harness().get_by_role(Role::Table);
        assert_eq!(table.accesskit_node().data().row_count(), Some(5));
    }

    #[test]
    fn each_group_s_rows_are_inside_a_row_group_named_by_its_title() {
        let d = harness_of(App::new(Selection::Off));
        let groups: Vec<_> = d
            .harness()
            .get_all_by_role(Role::RowGroup)
            .map(|group| group.accesskit_node().label())
            .collect();
        assert_eq!(groups, [Some("Paid".to_owned()), Some("Open".to_owned())]);
        let around = |cell: &str| -> Vec<(Role, Option<String>)> {
            row_named(&d, cell)
                .into_iter()
                .take(3)
                .map(|(role, label)| (role, label.filter(|_| role != Role::Row)))
                .collect()
        };
        for (cell, group) in [("INV-7", "Paid"), ("INV-1024", "Open"), ("INV-31", "Open")] {
            assert_eq!(
                around(cell),
                [
                    (Role::Row, None),
                    (Role::RowGroup, Some(group.to_owned())),
                    (Role::Table, Some("Grouped".to_owned())),
                ],
                "{cell}"
            );
        }
    }

    #[test]
    fn rows_outside_any_group_are_inside_the_table() {
        let d = harness(Selection::Off);
        let around: Vec<Role> = row_named(&d, "INV-7")
            .into_iter()
            .take(2)
            .map(|(role, _)| role)
            .collect();
        assert_eq!(around, [Role::Row, Role::Table]);
    }

    /// A group's end before rows in no group (#428), through `rows_with`.
    mod ends {
        use super::*;
        use eggshell_ui::contract::GroupEnd;

        const GAP: f32 = 20.0;

        /// ```html
        /// <table>
        ///   <tbody><tr><th scope="rowgroup">Paid</th></tr> INV-7 </tbody>
        ///   <!-- a gap --> INV-1024 INV-31
        /// </table>
        /// ```
        fn ended(b: &mut Builder<'_, '_, App>, app: &App) {
            table(b, app, |rows, app| {
                rows.group("Paid");
                body(rows, app, 7);
                rows.end_group();
                body(rows, app, 1024);
                body(rows, app, 31);
            });
        }

        /// `end_group` with no group open.
        fn unopened(b: &mut Builder<'_, '_, App>, app: &App) {
            table(b, app, |rows, app| {
                body(rows, app, 7);
                rows.end_group();
                body(rows, app, 1024);
            });
        }

        fn body(rows: &mut eggshell_ui::owned::table::Rows<'_, '_, App, u32>, app: &App, id: u32) {
            if let Some(invoice) = app.invoices.iter().find(|invoice| invoice.id == id) {
                rows.row(invoice.id, |cells| row(cells, invoice));
            }
        }

        fn table(
            b: &mut Builder<'_, '_, App>,
            app: &App,
            rows: impl FnOnce(&mut eggshell_ui::owned::table::Rows<'_, '_, App, u32>, &App),
        ) {
            b.div_with_key(Part::Page, tw().p(4.0).w_full(), |b| {
                b.table("Grouped")
                    .named("Grouped")
                    .columns(columns())
                    .stripes(app.stripes)
                    .rows_with(|r| rows(r, app));
            });
        }

        fn gapped(look: &mut Look) {
            let mut table = look.table.clone();
            table.group_end = GroupEnd::Gap(eggshell_ui::contract::Points::new(GAP));
            look.table = table;
        }

        fn harness_with(app: App, view: support::View<App>) -> Driver<App> {
            let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
            let mut d = support::driver(
                WINDOW,
                TextStyle::new(tokens.text_role(), tokens.foreground),
                app,
                view,
            )
            .look(&eggshell_ui::SharedLook::new(support::shadcn_with(gapped)))
            .build();
            d.frames(3);
            d
        }

        #[test]
        fn rows_after_a_group_s_end_are_in_the_table_not_the_group() {
            let d = harness_with(App::new(Selection::Off), ended);
            let parent = |cell: &str| row_named(&d, cell).into_iter().nth(1);
            assert_eq!(
                parent("INV-7"),
                Some((Role::RowGroup, Some("Paid".to_owned())))
            );
            for cell in ["INV-1024", "INV-31"] {
                assert_eq!(
                    parent(cell).map(|(role, _)| role),
                    Some(Role::Table),
                    "{cell}"
                );
            }
        }

        #[test]
        fn a_group_s_end_is_no_row() {
            let d = harness_with(App::new(Selection::Off), ended);
            let table = d.harness().get_by_role(Role::Table);
            assert_eq!(
                table.accesskit_node().data().row_count(),
                Some(4),
                "the group row and three rows"
            );
            let index = |cell: &str| {
                d.harness()
                    .get_all_by_role(Role::Cell)
                    .find(|node| node.accesskit_node().label().as_deref() == Some(cell))
                    .and_then(|node| node.accesskit_node().data().row_index())
            };
            assert_eq!(
                [index("INV-7"), index("INV-1024"), index("INV-31")],
                [Some(1), Some(2), Some(3)]
            );
        }

        #[test]
        fn a_group_s_end_shows_as_the_look_s_gap() {
            let d = harness_with(App::new(Selection::Off), ended);
            let (last, next) = (
                d.rect(Target::suffix(&grouped_band("Row(7)"))),
                d.rect(Target::suffix(&grouped_band("Row(1024)"))),
            );
            assert!(
                (next.top() - last.bottom() - GAP).abs() < 0.5,
                "{last:?} then {next:?}"
            );
        }

        #[test]
        fn stripes_count_afresh_after_a_group_s_end() {
            let d = harness_with(
                App {
                    stripes: Stripes::Alternate,
                    ..App::new(Selection::Off)
                },
                ended,
            );
            let stripe = d.shell().look().tokens.muted.gamma_multiply(0.3);
            assert_ne!(
                stripe,
                Color32::TRANSPARENT,
                "precondition: the preset stripes"
            );
            let fills = ["Row(1024)", "Row(31)"].map(|name| group_fill(&d, name) == Some(stripe));
            assert_eq!(fills, [false, true]);
        }

        #[test]
        fn ending_no_group_does_nothing() {
            let d = harness_with(App::new(Selection::Off), unopened);
            let (last, next) = (
                d.rect(Target::suffix(&grouped_band("Row(7)"))),
                d.rect(Target::suffix(&grouped_band("Row(1024)"))),
            );
            assert!(
                (next.top() - last.bottom()).abs() < 0.5,
                "{last:?} then {next:?}"
            );
        }
    }

    /// `grouped_by` (#428): group rows from a flat list's labels.
    mod grouped_by {
        use super::*;

        /// Rows with labels A, A, B, none, none, A.
        const ENTRIES: [(u32, Option<&str>, &str); 6] = [
            (1, Some("A"), "a1"),
            (2, Some("A"), "a2"),
            (3, Some("B"), "b1"),
            (4, None, "x1"),
            (5, None, "x2"),
            (6, Some("A"), "a3"),
        ];

        /// ```html
        /// <table>
        ///   <tbody><tr><th scope="rowgroup">A</th></tr> a1 a2 </tbody>
        ///   <tbody><tr><th scope="rowgroup">B</th></tr> b1 </tbody>
        ///   <!-- the group's end --> x1 x2
        ///   <tbody><tr><th scope="rowgroup">A</th></tr> a3 </tbody>
        /// </table>
        /// ```
        fn flat(b: &mut Builder<'_, '_, App>, _: &App) {
            b.div_with_key(Part::Page, tw().p(4.0).w_full(), |b| {
                b.table("Grouped")
                    .named("Grouped")
                    .columns(columns())
                    .rows(
                        &ENTRIES,
                        |entry| entry.0,
                        |cells, entry| {
                            cells.cell_text(entry.2);
                            cells.cell_text("");
                            cells.cell_text("");
                        },
                    )
                    .grouped_by(|entry| entry.1)
                    .add();
            });
        }

        fn harness() -> Driver<App> {
            let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
            let mut d = support::prepared_driver(
                WINDOW,
                TextStyle::new(tokens.text_role(), tokens.foreground),
                App::new(Selection::Off),
                flat,
                |_, _| {},
            )
            .build();
            d.frames(3);
            d
        }

        #[test]
        fn a_heading_each_time_the_label_changes_and_neighbours_share_one() {
            let d = harness();
            let headings: Vec<_> = d
                .harness()
                .get_all_by_role(Role::RowHeader)
                .map(|header| header.accesskit_node().label())
                .collect();
            assert_eq!(
                headings,
                [
                    Some("A".to_owned()),
                    Some("B".to_owned()),
                    Some("A".to_owned())
                ],
                "a label that recurs later gets a heading of its own"
            );
        }

        #[test]
        fn each_row_is_in_its_label_s_group_and_unlabeled_rows_in_the_table() {
            let d = harness();
            let parent = |cell: &str| {
                row_named(&d, cell)
                    .into_iter()
                    .nth(1)
                    .map(|(role, label)| (role, label.filter(|_| role == Role::RowGroup)))
            };
            let group = |name: &str| Some((Role::RowGroup, Some(name.to_owned())));
            assert_eq!(parent("a1"), group("A"));
            assert_eq!(parent("a2"), group("A"));
            assert_eq!(parent("b1"), group("B"));
            assert_eq!(parent("x1"), Some((Role::Table, None)));
            assert_eq!(parent("x2"), Some((Role::Table, None)));
            assert_eq!(parent("a3"), group("A"));
        }

        #[test]
        fn a_group_ends_before_the_first_unlabeled_row() {
            let d = harness();
            let gap = match table_look(&d).group_end {
                eggshell_ui::contract::GroupEnd::Gap(points) => points.into(),
                eggshell_ui::contract::GroupEnd::Rule { .. } => 0.0,
            };
            assert!(gap > 0.0, "precondition: the look ends a group with a gap");
            let (last, first) = (
                d.rect(Target::suffix(&grouped_band("Row(3)"))),
                d.rect(Target::suffix(&grouped_band("Row(4)"))),
            );
            assert!(
                (first.top() - last.bottom() - gap).abs() < 0.5,
                "{last:?} then {first:?}"
            );
            let (x2, a3) = (
                d.rect(Target::suffix(&grouped_band("Row(5)"))),
                d.rect(Target::suffix(&grouped_band("Group(2)"))),
            );
            assert!(
                (a3.top() - x2.bottom()).abs() < 0.5,
                "a new group needs no end: {x2:?} then {a3:?}"
            );
        }
    }
}

/// table.tsx in `style-vega.css`: `h-10` heads, `border-b` rows in the base
/// layer's `border-border`, `data-[state=selected]:bg-muted`, and, as
/// recorded, the header band's own rule, none under the last body row, and
/// a selected row's fill kept under the pointer.
#[test]
fn the_table_is_shadcns_with_its_bands_ruled() {
    let mut d = harness(Selection::On);
    let t = Shadcn::new(ShadcnStyle::Vega).tokens(d.ctx().theme());
    let head = d.rect(Target::suffix(&cell("Header", 0)));
    assert_eq!(head.height(), 40.0, "h-10");
    let header = d.rect(Target::suffix(&band("Header")));
    assert!(rule_under(&d, header, t.border), "the header band's rule");
    let first = d.rect(Target::suffix(&band("Row(7)")));
    assert!(rule_under(&d, first, t.border), "a body row's border-b");
    let last = d.rect(Target::suffix(&band("Row(31)")));
    assert!(!rule_under(&d, last, t.border), "none under the last");
    d.click(Target::suffix(&cell("Row(1024)", 0))).frames(12);
    assert_eq!(d.app().selected, Some(1024), "precondition");
    assert_eq!(
        fill_of(&d, "Row(1024)"),
        Some(t.muted),
        "selected, under the pointer"
    );
}

/// Auto table layout (#628): a table's `auto` columns share its width as a
/// browser's auto table layout shares it, by their content widths.
mod auto_layout {
    use super::*;

    const WIDE: f32 = 600.0;
    const FIXED: f32 = 60.0;

    #[derive(Clone, Copy, Debug, Hash)]
    enum Key {
        Fit,
        Wide,
        Narrow,
    }

    fn levels(b: &mut Builder<'_, '_, ()>, key: Key) {
        b.table(key)
            .columns([
                Column::new(Track::auto()),
                Column::new(Track::auto()),
                Column::new(Track::px(FIXED)),
                Column::new(Track::auto()).truncate(),
            ])
            .header(|h| {
                for text in ["Name", "A much longer heading", "Px", "Note"] {
                    h.cell_text(text);
                }
            })
            .rows(
                &[1],
                |n| *n,
                |cells, _| {
                    for text in ["Gain", "12", "3", "A longer note"] {
                        cells.cell_text(text);
                    }
                },
            )
            .add();
    }

    /// The table at its max-content width, in a row that does not stretch
    /// it; at a width with room past that; and at one too narrow for it.
    fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
        b.div(tw().flex().flex_col().items_start().gap(4.0), |b| {
            b.div(tw().flex(), |b| levels(b, Key::Fit));
            b.div(tw().w_px(WIDE), |b| levels(b, Key::Wide));
            b.div(tw().w_px(300.0), |b| levels(b, Key::Narrow));
        });
    }

    fn widths(d: &Driver<()>, key: Key) -> Vec<f32> {
        (0..4)
            .map(|column| {
                d.rect(Target::suffix(&format!("/{key:?}/(Header, {column})")))
                    .width()
            })
            .collect()
    }

    fn driver() -> Driver<()> {
        let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
        let mut d = support::driver(
            vec2(640.0, 400.0),
            TextStyle::new(tokens.text_role(), tokens.foreground),
            (),
            view,
        )
        .build();
        d.frames(3);
        d
    }

    #[track_caller]
    fn assert_near(actual: f32, expected: f32, what: &str) {
        assert!(
            (actual - expected).abs() < 0.1,
            "{what}: {actual} is not {expected}"
        );
    }

    #[test]
    fn room_past_the_content_is_shared_in_proportion_to_it() {
        let d = driver();
        let max = widths(&d, Key::Fit);
        let wide = widths(&d, Key::Wide);
        assert!(
            max[1] > 2.0 * max[0],
            "precondition: the columns' content widths differ: {max:?}"
        );
        let content: f32 = max[0] + max[1] + max[3];
        let room = WIDE - FIXED;
        assert!(
            room > content + 50.0,
            "precondition: room to share: {max:?}"
        );
        assert_near(wide[2], FIXED, "a fixed column keeps its width");
        for column in [0, 1, 3] {
            assert_near(
                wide[column],
                max[column] * room / content,
                &format!("column {column}"),
            );
        }
    }

    #[test]
    fn short_of_room_the_column_that_can_shrink_gives_way() {
        let d = driver();
        let max = widths(&d, Key::Fit);
        let narrow = widths(&d, Key::Narrow);
        assert!(
            max.iter().sum::<f32>() > 300.0 + 20.0,
            "precondition: the table is wider than its room: {max:?}"
        );
        for column in [0, 1, 2] {
            assert_near(narrow[column], max[column], &format!("column {column}"));
        }
        assert_near(narrow.iter().sum(), 300.0, "the table fills its room");
    }
}
