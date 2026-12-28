//! The controls gallery through the full path: every cell's text input is
//! sized by the library and drawn by egui, and the two agree at every width,
//! text size, style and hint the controls offer.

use eggshell_ui::testing::{Driver, Target};
use egui::{Vec2, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/controls_gallery.rs"]
pub(crate) mod controls_gallery;

use crate::support;

use eggshell_examples::common;

use controls_gallery::{
    CellWidth, Control, Interact, Label, Padding, State, TextSize, prepare, view,
};

const WINDOW: Vec2 = vec2(1500.0, 1100.0);

fn driver(state: State) -> Driver<State> {
    let mut d =
        support::prepared_driver(WINDOW, controls_gallery::base_text(), state, view, prepare)
            .build();
    d.frames(4);
    d
}

/// The cells whose rects disagree, with the rects.
fn mismatches(d: &Driver<State>) -> Vec<String> {
    d.app()
        .reports
        .iter()
        .filter(|(_, report)| report.mismatch().is_some())
        .map(|(control, report)| format!("{control:?}: {report:?}"))
        .collect()
}

/// Every checked control reported, none of them with an empty rect.
#[track_caller]
fn assert_all_report(d: &Driver<State>) {
    let reports = &d.app().reports;
    for control in Control::ALL.into_iter() {
        let report = reports
            .get(&control)
            .unwrap_or_else(|| panic!("{control:?} did not draw: {:?}", reports.keys()));
        assert!(
            report.computed.width() > 4.0 && report.computed.height() > 4.0,
            "{control:?} has a real rect: {report:?}"
        );
    }
}

#[test]
fn the_library_sizes_every_widget_as_egui_draws_it() {
    let mut d = driver(State::default());
    let mut cases = 0;
    for width in [90.0, 200.0, 320.0] {
        for text_size in [TextSize::Small, TextSize::Body, TextSize::Large] {
            for padding in [Padding::Tight, Padding::Standard, Padding::Roomy] {
                for interact in [Interact::Small, Interact::Standard, Interact::Tall] {
                    for label in [Label::Short, Label::Long, Label::Wrapping] {
                        let state = &mut d.app_mut();
                        state.cell_width = CellWidth::new(width);
                        (state.text_size, state.padding) = (text_size, padding);
                        (state.interact, state.label) = (interact, label);
                        state.reports.clear();
                        d.frames(3);
                        assert_all_report(&d);
                        assert_eq!(
                            mismatches(&d),
                            Vec::<String>::new(),
                            "{width} {text_size:?} {padding:?} {interact:?} {label:?}"
                        );
                        cases += 1;
                    }
                }
            }
        }
    }
    assert_eq!(cases, 3 * 81);
}

#[test]
fn a_hint_and_empty_fields_are_sized_too() {
    let state = State {
        single: String::new(),
        multi: String::new(),
        field_multi: String::new(),
        ..State::default()
    };
    let d = driver(state);
    assert_all_report(&d);
    assert_eq!(mismatches(&d), Vec::<String>::new());
}

#[test]
fn the_estimate_can_be_wrong_and_the_gallery_says_so() {
    use controls_gallery::Report;
    use egui::Rect;
    let computed = Rect::from_min_size(egui::pos2(10.0, 10.0), vec2(80.0, 20.0));
    let within = Report {
        computed,
        drawn: Rect::from_min_size(computed.min, vec2(80.9, 20.5)),
    };
    let beyond = Report {
        computed,
        drawn: Rect::from_min_size(computed.min, vec2(83.0, 20.0)),
    };
    assert_eq!(within.mismatch(), None);
    assert_eq!(beyond.mismatch(), Some(vec2(3.0, 0.0)));
}

#[test]
fn dragging_a_cells_handle_changes_every_cells_width() {
    let mut d = driver(State::default());
    let stage = |d: &Driver<State>| {
        d.rect(Target::suffix(&format!("/{:?}", Control::Edit)))
            .width()
    };
    let before = stage(&d);
    let handle = d.rect(Target::suffix(&format!(
        "/(\"handle\", {:?})",
        Control::Edit
    )));
    d.drag(handle.center(), handle.center() + vec2(60.0, 0.0));

    let after = stage(&d);
    assert!(after > before + 40.0, "{before} -> {after}");
    assert_eq!(
        f32::from(d.app().cell_width),
        200.0 + 60.0,
        "the drag moved the width by what the pointer did"
    );
    assert_eq!(mismatches(&d), Vec::<String>::new());
}

#[test]
fn a_choice_changes_the_hint_and_the_fields_follow() {
    let mut d = driver(State {
        multi: String::new(),
        ..State::default()
    });
    let height = |d: &Driver<State>| {
        d.rect(Target::suffix(&format!("/{:?}", Control::EditMulti)))
            .height()
    };
    let before = height(&d);
    d.click(Target::suffix("/\"label\"/2"));
    d.frames(3);
    assert_eq!(d.app().label, Label::Wrapping);
    assert!(
        height(&d) > before,
        "a hint that wraps makes the empty field taller"
    );
    assert_eq!(mismatches(&d), Vec::<String>::new());
}

#[test]
fn the_section_select_spans_the_aside_and_the_keyboard_picks_the_next_section() {
    use controls_gallery::Section;
    let mut d = driver(State::default());
    let section = d.rect(Target::suffix("/\"section\""));
    let base = d.rect(Target::suffix("/\"base\""));
    assert!(
        (section.left() - base.left()).abs() < 0.01
            && (section.width() - base.width()).abs() < 0.01,
        "the section select is as wide as the base select: {section:?}, {base:?}"
    );

    d.click(Target::suffix("/\"section\"")).frames(5);
    let list = d.rect(Target::suffix("(\"section\", List)/Box"));
    assert!(
        egui::Rect::from_min_size(egui::Pos2::ZERO, WINDOW).contains_rect(list),
        "the list {list:?} opens inside the window"
    );
    for (_, label) in Section::ALL {
        assert!(
            d.harness().query_all_by_label(label).count() > 0,
            "the list offers {label:?}"
        );
    }
    d.press(egui::Key::ArrowDown).frames(4);
    d.press(egui::Key::Enter).frames(8);
    assert_eq!(d.app().section, Section::Buttons);
}

#[test]
fn only_the_cells_section_shows_the_cell_controls() {
    use controls_gallery::Section;
    for (section, shown) in [
        (Section::Cells, true),
        (Section::Buttons, false),
        (Section::Choices, false),
        (Section::Values, false),
        (Section::Overlays, false),
    ] {
        let d = driver(State {
            section,
            ..State::default()
        });
        for path in [
            "/\"text_size\"",
            "/\"padding\"",
            "/\"interact\"",
            "/\"label\"",
        ] {
            let present = support::nodes(&d).into_iter().any(|(p, _)| p == path);
            assert_eq!(present, shown, "{path} in {section:?}");
        }
        assert_eq!(
            d.harness()
                .query_all_by_label("Cell width (points)")
                .count()
                > 0,
            shown,
            "the width slider in {section:?}"
        );
        assert!(d.rect(Target::suffix("/\"section\"")).height() > 0.0);
        assert_eq!(
            d.harness()
                .query_all_by_label_contains("Blue: the rect")
                .count()
                > 0,
            shown,
            "the legend in {section:?}"
        );
    }
}

/// The name column of every row in `d`'s section: the leftmost boxes as wide
/// as it, since a control can be as wide too.
fn name_cells(d: &Driver<State>) -> Vec<egui::Rect> {
    let width = controls_gallery::NAME_COLUMN * 4.0;
    let wide: Vec<egui::Rect> = support::nodes(d)
        .into_iter()
        .map(|(_, rect)| rect)
        .filter(|rect| (rect.width() - width).abs() < 0.01)
        .collect();
    let left = wide
        .iter()
        .map(|rect| rect.left())
        .fold(f32::INFINITY, f32::min);
    wide.into_iter()
        .filter(|rect| (rect.left() - left).abs() < 0.01)
        .collect()
}

#[test]
fn every_row_name_fits_on_one_line() {
    use controls_gallery::Section;
    let line = controls_gallery::base_text().spec.line_height;
    for &style in eggshell_ui::theme::ShadcnStyle::ALL {
        for section in [
            Section::Buttons,
            Section::Choices,
            Section::Values,
            Section::Disclosure,
            Section::Navigation,
            Section::Overlays,
            Section::Data,
            Section::Forms,
            Section::Cards,
        ] {
            let mut d = driver(State {
                section,
                ..State::default()
            });
            common::set_style(d.ctx(), style);
            d.frames(4);
            let names = name_cells(&d);
            assert!(
                names.len() >= 3,
                "precondition: the {section:?} rows have name cells: {names:?}"
            );
            for name in names {
                assert!(
                    name.height() <= line + 0.01,
                    "{style:?} {section:?}: a name wraps in {name:?}"
                );
            }
        }
    }
}

/// A control's tooltip opens over the control and not beside it, where egui
/// still counts the pointer as near enough to hover it.
#[test]
fn a_controls_tooltip_opens_over_it_and_not_in_the_row_beside_it() {
    let mut d = driver(State {
        section: controls_gallery::Section::Choices,
        ..State::default()
    });
    let control = "/Choices/\"segmented\"";
    let track = d.rect(Target::suffix(control));
    let beside = egui::pos2(track.max.x + 4.0, track.center().y);
    let parts: Vec<_> = support::nodes(&d)
        .into_iter()
        .filter(|(path, _)| path.starts_with(control))
        .map(|(_, rect)| rect)
        .collect();
    assert!(parts.len() > 1, "precondition: the control and its cells");
    assert!(
        parts.iter().all(|rect| !rect.contains(beside)),
        "precondition: the point is outside every node of the control"
    );
    let open = |d: &Driver<State>| {
        support::nodes(d)
            .into_iter()
            .any(|(path, _)| path.contains("Tooltip("))
    };
    d.hover(beside).frames(37);
    assert!(!open(&d), "nothing opens beside the control");
    d.hover(egui::pos2(track.max.x - 4.0, track.center().y))
        .frames(37);
    assert!(open(&d), "its tooltip opens over it");
}

/// The gallery as the example shows it: on the page's scroll container.
fn on_page(b: &mut eggshell_ui::Builder<'_, '_, State>, state: &State) {
    common::page(b, |b| view(b, state));
}

/// A finger held at `at` for `hold` steps, then lifted, through the events
/// eframe web sends on a phone: `pointerdown` runs a frame of its own, then
/// `touchstart` presses again, and a resting finger still reports small
/// moves. What egui reported as selected once the finger lifted.
fn long_press_on_the_web<S>(
    h: &mut egui_kittest::Harness<'_, S>,
    at: egui::Pos2,
    hold: usize,
) -> Vec<String> {
    use egui::{Event, OutputCommand, TouchDeviceId, TouchId, TouchPhase};
    let touch = |phase, pos| Event::Touch {
        device_id: TouchDeviceId(0),
        id: TouchId(0),
        phase,
        pos,
        force: None,
    };
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    h.input_mut().events.push(button(true));
    h.step();
    h.input_mut()
        .events
        .extend([button(true), touch(TouchPhase::Start, at)]);
    h.step();
    for step in 0..hold {
        if step % 10 == 5 {
            let jitter = at + egui::vec2(1.0, 1.0);
            h.input_mut()
                .events
                .extend([Event::PointerMoved(jitter), touch(TouchPhase::Move, jitter)]);
        }
        h.step();
    }
    h.input_mut().events.extend([
        button(false),
        Event::PointerGone,
        touch(TouchPhase::End, at),
    ]);
    let mut settled = Vec::new();
    for _ in 0..4 {
        h.step();
        settled.extend(h.output().platform_output.commands.iter().filter_map(
            |command| match command {
                OutputCommand::TextSelectionSettled(text) => Some(text.clone()),
                _ => None,
            },
        ));
    }
    settled
}

/// A finger held on the gallery's plain text selects the word under it, as
/// on any page: on a phone, through the events eframe web sends.
#[test]
fn a_long_press_on_the_gallerys_text_selects_a_word() {
    for (window, text) in [
        (vec2(390.0, 844.0), "Section"),
        (vec2(390.0, 844.0), "widget::TextEdit"),
        (WINDOW, "widget::TextEdit"),
        (WINDOW, "Some text"),
        (WINDOW, "Grows with its content, up to a cap"),
    ] {
        let mut d = support::prepared_driver(
            window,
            controls_gallery::base_text(),
            State::default(),
            on_page,
            prepare,
        )
        .build();
        d.frames(4);
        let at = {
            let painted = d.painted();
            let painted = painted.expect(text);
            let rect = painted.rect();
            egui::pos2(rect.left() + 8.0, rect.top() + 8.0)
        };
        let settled = long_press_on_the_web(d.harness_mut(), at, 60);
        let word = text.split([':', ' ']).next().unwrap_or(text).to_owned();
        assert_eq!(settled, [word], "{text} in a {window:?} window");
    }
}

/// The texts painted in the last step, with where they show.
fn painted_texts(h: &egui_kittest::Harness<'_>) -> Vec<(String, egui::Rect)> {
    fn collect(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<(String, egui::Rect)>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, clip, out)),
            egui::Shape::Text(text) => out.push((
                text.galley.text().to_owned(),
                text.galley
                    .rect
                    .translate(text.pos.to_vec2())
                    .intersect(clip),
            )),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &h.output().shapes {
        collect(&clipped.shape, clipped.clip_rect, &mut out);
    }
    out
}

/// A finger held on the gallery's labels selects the word under it on a
/// phone that runs the gallery's passes a quarter second apart, through the
/// app as the example runs it (theme bar, page). egui counts a release as a
/// click only within `max_click_duration` of its press, which the deadline
/// and the passes of the replay outlast there.
#[test]
fn a_long_press_selects_a_word_on_a_phone_slow_to_lay_out_the_gallery() {
    const SLOW: f32 = 0.25;
    assert!(
        f64::from(0.5 + 2.0 * SLOW) > egui::InputOptions::default().max_click_duration,
        "precondition: the deadline and two passes outlast a click"
    );
    for (section, text) in [
        (controls_gallery::Section::Values, "slider"),
        (controls_gallery::Section::Values, "Section"),
        (controls_gallery::Section::Cells, "Cell width (points)"),
        (controls_gallery::Section::Cells, "Some text"),
    ] {
        let mut h = egui_kittest::Harness::builder()
            .with_size(vec2(390.0, 844.0))
            .with_step_dt(SLOW)
            .build_ui(common::Run::new().prepare(prepare).frame(
                State {
                    section,
                    ..State::default()
                },
                view,
            ));
        h.run_steps(4);
        let rect = painted_texts(&h)
            .into_iter()
            .find(|(painted, _)| painted == text)
            .unwrap_or_else(|| panic!("{text} is painted"))
            .1;
        assert!(rect.width() > 8.0, "precondition: {text} shows: {rect:?}");
        let settled =
            long_press_on_the_web(&mut h, egui::pos2(rect.left() + 6.0, rect.center().y), 8);
        let word = text.split(' ').next().unwrap_or(text).to_owned();
        assert_eq!(settled, [word], "{text} in {section:?}");
    }
}

/// A finger held on the gallery's labels selects the word under it after
/// an earlier touch, on a phone held sideways: there the page is taller
/// than the window, and once egui has seen a touch the page's scroll
/// container takes every touch press's drag.
#[test]
fn a_long_press_selects_a_word_after_a_tap_on_a_page_that_scrolls() {
    let window = vec2(844.0, 390.0);
    for (step, text) in [1.0 / 60.0, 0.25]
        .into_iter()
        .flat_map(|step| ["radio group", "segmented", "checkbox"].map(|text| (step, text)))
    {
        let mut h = egui_kittest::Harness::builder()
            .with_size(window)
            .with_step_dt(step)
            .build_ui(common::Run::new().prepare(prepare).frame(
                State {
                    section: controls_gallery::Section::Choices,
                    ..State::default()
                },
                view,
            ));
        h.run_steps(4);
        let shown = |h: &egui_kittest::Harness<'_>, text: &str| {
            painted_texts(h)
                .into_iter()
                .find(|(painted, rect)| painted == text && rect.height() > 8.0)
                .map(|(_, rect)| rect)
        };
        assert!(
            shown(&h, "choice, refused").is_none(),
            "precondition: the page runs past the window"
        );
        let tapped = shown(&h, "checkbox").expect("checkbox shows");
        long_press_on_the_web(&mut h, tapped.center(), 0);
        h.run_steps(20);
        let rect = shown(&h, text).unwrap_or_else(|| panic!("{text} shows"));
        let hold = (2.0 / step).ceil() as usize;
        let settled =
            long_press_on_the_web(&mut h, egui::pos2(rect.left() + 6.0, rect.center().y), hold);
        let word = text.split(' ').next().unwrap_or(text).to_owned();
        assert_eq!(settled, [word], "{text}, passes {step} s apart");
    }
}

/// The rows of the sections that show the extras' widgets, by name, each
/// with the key of the node its control adds.
const WIDGET_ROWS: [(controls_gallery::Section, &[(&str, &str)]); 6] = {
    use controls_gallery::Section;
    [
        (
            Section::Disclosure,
            &[
                ("accordion", "accordion"),
                ("collapsible", "section"),
                ("disclosure", "disclosure"),
            ],
        ),
        (
            Section::Navigation,
            &[
                ("tabs", "tabs"),
                ("tabs, icons", "tabs-icons"),
                ("toggle group", "tools"),
                ("menubar", "menubar"),
                ("navigation menu", "navigation"),
            ],
        ),
        (
            Section::Overlays,
            &[
                ("dialog", "dialog"),
                ("alert dialog", "alert-dialog"),
                ("sheet", "sheet"),
                ("popover", "popover"),
                ("dropdown menu", "dropdown-menu"),
                ("context menu", "context-menu"),
                ("command palette", "command-palette"),
                ("combobox", "combobox"),
                ("autosuggest", "autosuggest"),
                ("hover card", "hover-card"),
                ("toast", "toast"),
                ("notice", "notice"),
            ],
        ),
        (
            Section::Data,
            &[
                ("table", "table"),
                ("separator", "separator"),
                ("splitter", "splitter"),
                ("markdown", "markdown"),
                ("kbd", "kbd"),
            ],
        ),
        (
            Section::Forms,
            &[
                ("form section", "form-section"),
                ("field, leading icon", "field-leading"),
                ("field, trailing icon", "field-trailing"),
            ],
        ),
        (
            Section::Cards,
            &[
                ("radio cards", "radio-cards"),
                ("checkbox card", "checkbox-card"),
                ("switch card", "switch-card"),
            ],
        ),
    ]
};

/// The first node, outermost, whose path names `key`.
fn node_keyed(d: &Driver<State>, key: &str) -> Option<(String, egui::Rect)> {
    let quoted = format!("\"{key}\"");
    support::nodes(d)
        .into_iter()
        .find(|(path, _)| path.contains(&quoted))
}

#[test]
fn each_widget_section_shows_a_row_for_each_of_its_controls() {
    for (section, rows) in WIDGET_ROWS {
        let d = driver(State {
            section,
            ..State::default()
        });
        for &(name, key) in rows {
            assert!(
                d.harness().query_all_by_label(name).count() > 0,
                "{section:?} names the row {name:?}"
            );
            let (path, rect) =
                node_keyed(&d, key).unwrap_or_else(|| panic!("{section:?} shows {key:?}"));
            assert!(
                rect.width() > 4.0 && rect.height() > 4.0,
                "{path} has a real rect: {rect:?}"
            );
        }
    }
}

/// How a test opens the overlay of a gallery control.
#[derive(Clone, Copy, Debug)]
enum Opens {
    Click,
    /// A click near the control's leading edge: the menu bar's first menu.
    ClickStart,
    /// A click near the control's trailing edge: the combobox's chevron.
    ClickEnd,
    SecondaryClick,
    /// The pointer at rest on the control for a hover card's delay.
    Rest,
    /// The pointer at rest near the leading edge: the navigation menu's
    /// first trigger.
    RestStart,
    /// A click into the control, then some typing.
    Type(&'static str),
}

/// Each overlay of the gallery: its section, the key of the control that
/// opens it, how, and a part of the path of a node of the open overlay.
const OVERLAYS: [(controls_gallery::Section, &str, Opens, &str); 14] = {
    use controls_gallery::Section::{Navigation, Overlays};
    [
        (Overlays, "dialog", Opens::Click, "\"dialog-content\"/<Box>"),
        (
            Overlays,
            "alert-dialog",
            Opens::Click,
            "\"alert-dialog-content\"/<Box>",
        ),
        (Overlays, "sheet", Opens::Click, "\"sheet-content\"/<Box>"),
        (
            Overlays,
            "popover",
            Opens::Click,
            "\"popover-content\"/<Box>",
        ),
        (
            Overlays,
            "dropdown-menu",
            Opens::Click,
            "\"dropdown-menu\"/<Menu>/<Box>",
        ),
        (
            Overlays,
            "context-menu",
            Opens::SecondaryClick,
            "<ContextMenu>/<Box>",
        ),
        (
            Overlays,
            "command-palette",
            Opens::Click,
            "\"command-palette-content\"/<Dialog>/<Box>",
        ),
        (
            Overlays,
            "combobox",
            Opens::ClickEnd,
            "\"combobox\")), Popover)/Box",
        ),
        (
            Overlays,
            "autosuggest",
            Opens::Type("Be"),
            "\"autosuggest\")), Suggestions)/Box",
        ),
        (
            Overlays,
            "hover-card",
            Opens::Rest,
            "\"hover-card\"/<\"Card\">/<\"Box\">",
        ),
        (
            Overlays,
            "toast",
            Opens::Click,
            "\"toast-stack\"/\"stack\"/NoticeId(1)",
        ),
        (
            Overlays,
            "notice",
            Opens::Click,
            "\"notice-stack\"/\"stack\"/NoticeId(1)",
        ),
        (
            Navigation,
            "menubar",
            Opens::ClickStart,
            "\"file\"/<Menu>/<Box>",
        ),
        (
            Navigation,
            "navigation",
            Opens::RestStart,
            "\"started\"/<Panel>",
        ),
    ]
};

#[test]
fn each_overlay_opens_from_its_control() {
    for (section, key, opens, marker) in OVERLAYS {
        let mut d = driver(State {
            section,
            ..State::default()
        });
        let open = |d: &Driver<State>| {
            support::nodes(d)
                .into_iter()
                .any(|(path, _)| path.contains(marker))
        };
        assert!(!open(&d), "precondition: {key}'s overlay is closed");
        let (_, at) = node_keyed(&d, key).unwrap_or_else(|| panic!("the control {key}"));
        let start = egui::pos2(at.left() + 15.0, at.center().y);
        match opens {
            Opens::Click => d.click(at.center()),
            Opens::ClickStart => d.click(start),
            Opens::ClickEnd => d.click(egui::pos2(at.right() - 8.0, at.center().y)),
            Opens::SecondaryClick => d.click_with(
                at.center(),
                egui::PointerButton::Secondary,
                egui::Modifiers::NONE,
            ),
            Opens::Rest => d
                .hover(at.center())
                .advance(std::time::Duration::from_millis(900)),
            Opens::RestStart => d
                .hover(start)
                .advance(std::time::Duration::from_millis(500)),
            Opens::Type(text) => d.click(at.center()).type_text(text),
        };
        d.frames(10);
        assert!(open(&d), "{key}'s overlay opens ({opens:?})");
    }
}

#[test]
fn the_sidebar_sections_search_field_takes_the_focus_and_keeps_what_is_typed() {
    let state = || State {
        section: controls_gallery::Section::Sidebars,
        ..State::default()
    };
    let field = || Target::role(egui::Role::TextInput, "Search the docs");
    let typed = |d: &mut Driver<State>| {
        d.type_text("rout").frames(3);
        assert_eq!(
            d.app().sidebars.search,
            "rout",
            "the field keeps what is typed"
        );
        assert!(d.painted().shows("rout"), "and shows it");
    };
    let mut d = driver(state());
    d.click(field()).frames(3);
    typed(&mut d);

    let mut d = driver(state());
    let point = d.rect(field()).center();
    d.event(egui::Event::Touch {
        device_id: egui::TouchDeviceId(0),
        id: egui::TouchId(0),
        phase: egui::TouchPhase::Start,
        pos: point,
        force: None,
    });
    d.click(point).frames(3);
    typed(&mut d);

    let mut d = driver(state());
    let field_path = "\"search\"/Field";
    for _ in 0..12 {
        let on = matches!(d.focused(), Some(eggshell_ui::testing::Focused::Widget { within: Some(path) }) if path.ends_with(field_path));
        if on {
            break;
        }
        d.press(egui::Key::Tab).frames(2);
    }
    typed(&mut d);
}

#[test]
fn the_sidebar_parts_outline_item_becomes_current_and_add_counts() {
    let mut d = driver(State {
        section: controls_gallery::Section::Sidebars,
        ..State::default()
    });
    let current = |d: &Driver<State>, name: &str| {
        d.harness()
            .get_by_role_and_label(egui::Role::Button, name)
            .accesskit_node()
            .aria_current()
            .is_some()
    };
    assert!(current(&d, "Default"), "precondition: Default is current");
    assert!(!current(&d, "Outline"));
    d.click(Target::role(egui::Role::Button, "Outline"))
        .frames(3);
    assert_eq!(d.app().sidebars.parts, "Outline");
    assert!(current(&d, "Outline"), "a click makes Outline current");
    assert!(!current(&d, "Default"));
    assert!(d.painted().shows("3"), "precondition: Small counts 3");
    d.click(Target::role(egui::Role::Button, "Add")).frames(3);
    assert!(d.painted().shows("4"), "Add adds to Small's count");
}
