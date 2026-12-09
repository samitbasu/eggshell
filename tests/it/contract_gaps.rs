//! The contract gaps of issues #42 and #43: text placed in taller boxes, icon
//! cells and buttons, caller classes merged over the styled ones, text roles,
//! toggle variants and node-opacity disabling. Pointer and
//! key input goes through kittest's real events.

use eggshell_ui::prelude::*;
use std::sync::Arc;

use eggshell_ui::contract::{Size, Themed, Variant};
use eggshell_ui::owned::{
    Enablement,
    button::Face,
    choice::Choice,
    segmented::{self, Cell},
    tabs,
};
use eggshell_ui::sheet::When;
use eggshell_ui::theme::{Shadcn, ShadcnStyle, Tokens, size};
use eggshell_ui::{Aria, Builder, Icon, Style, TextSpec, TextStyle, Weight, tw};
use egui::TextureId;
use egui::epaint::Shape;
use egui::{Color32, FontFamily, Rect, Role, Theme, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use eggshell_ui::testing::{Driver, Focused, Target};

use crate::support::{self, box_at, rect_of, shapes, text_color};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum Mode {
    #[default]
    Light,
    Dark,
    System,
}

const MODES: [(Mode, &str); 3] = [
    (Mode::Light, "Light"),
    (Mode::Dark, "Dark"),
    (Mode::System, "System"),
];

const ARMED: Variant = Variant("armed");

struct App {
    style: Style,
    mode: Mode,
    height: f32,
    font: f32,
    on: bool,
    clicks: u32,
    texture: Option<egui::TextureHandle>,
}

fn spec(size: f32) -> TextSpec {
    TextSpec {
        size,
        line_height: (size * 1.25).round(),
        family: FontFamily::Proportional,
        weight: Weight::Normal,
    }
}

impl App {
    fn icon(&self) -> Icon {
        let id = self
            .texture
            .as_ref()
            .map_or(egui::TextureId::default(), |texture| texture.id());
        Icon::new(egui::ImageSource::Texture(egui::load::SizedTexture::new(
            id,
            vec2(4.0, 4.0),
        )))
    }
}

type Harn = Driver<App>;

fn harness_with(
    theme: Theme,
    shadcn: ShadcnStyle,
    edit: impl FnOnce(&mut Style),
    view: support::View<App>,
) -> Harn {
    let style = Shadcn::for_theme(theme, shadcn).style();
    drive(theme, shadcn, style, edit, view)
}

/// [`harness_with`] on the preset's sections without its generated looks:
/// what a section's contract draws.
fn sections_with(
    theme: Theme,
    shadcn: ShadcnStyle,
    edit: impl FnOnce(&mut Style),
    view: support::View<App>,
) -> Harn {
    let style = support::sections_of(Shadcn::for_theme(theme, shadcn).style());
    drive(theme, shadcn, style, edit, view)
}

fn drive(
    theme: Theme,
    shadcn: ShadcnStyle,
    mut style: Style,
    edit: impl FnOnce(&mut Style),
    view: support::View<App>,
) -> Harn {
    edit(&mut style);
    let tokens = Tokens::for_theme(theme, shadcn);
    let app = App {
        style: style.clone(),
        mode: Mode::default(),
        height: 40.0,
        font: 14.0,
        on: false,
        clicks: 0,
        texture: None,
    };
    let mut d = support::driver(
        vec2(520.0, 400.0),
        TextStyle::new(tokens.text_role(), tokens.foreground),
        app,
        view,
    )
    .style(&eggshell_ui::SharedStyle::new(Themed::both(Arc::new(
        style,
    ))))
    .build();
    d.ctx().set_theme(theme);
    let texture = d.ctx().load_texture(
        "icon",
        egui::ColorImage::filled([4, 4], Color32::WHITE),
        egui::TextureOptions::NEAREST,
    );
    d.app_mut().texture = Some(texture);
    d.frames(14);
    d
}

fn harness(theme: Theme, view: support::View<App>) -> Harn {
    harness_with(theme, ShadcnStyle::Vega, |_| {}, view)
}

const COMBINATIONS: [(Theme, ShadcnStyle); 16] = [
    (Theme::Light, ShadcnStyle::Vega),
    (Theme::Dark, ShadcnStyle::Vega),
    (Theme::Light, ShadcnStyle::Nova),
    (Theme::Dark, ShadcnStyle::Nova),
    (Theme::Light, ShadcnStyle::Maia),
    (Theme::Dark, ShadcnStyle::Maia),
    (Theme::Light, ShadcnStyle::Lyra),
    (Theme::Dark, ShadcnStyle::Lyra),
    (Theme::Light, ShadcnStyle::Mira),
    (Theme::Dark, ShadcnStyle::Mira),
    (Theme::Light, ShadcnStyle::Luma),
    (Theme::Dark, ShadcnStyle::Luma),
    (Theme::Light, ShadcnStyle::Sera),
    (Theme::Dark, ShadcnStyle::Sera),
    (Theme::Light, ShadcnStyle::Rhea),
    (Theme::Dark, ShadcnStyle::Rhea),
];

/// The height `style`'s sheet gives a tab list: `h-8` in Mira, whose
/// controls are `h-7`, and the controls' height in the other styles.
fn tab_list_height(style: &Style) -> f32 {
    style
        .sheet
        .resolve(
            tabs::Part::List,
            &[eggshell_ui::sheet::Key::Size(Size::DEFAULT)],
            &style.tokens,
        )
        .style_at(style.tokens.spacing)
        .size
        .height
        .into_option()
        .expect("a tab list's height is a length")
}

fn cell_path(mode: Mode) -> String {
    format!("/\"seg\"/{}", mode as usize)
}

/// The box a text was painted in, if one was painted inside `inside`.
fn text_box(d: &Harn, inside: Rect, text: &str) -> Rect {
    shapes(d)
        .into_iter()
        .find_map(|shape| match shape {
            Shape::Text(t)
                if support::painted_as(t.galley.text(), text)
                    && inside.expand(1.0).contains(t.pos) =>
            {
                Some(Rect::from_min_size(
                    t.pos + t.galley.rect.min.to_vec2(),
                    t.galley.rect.size(),
                ))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no text {text:?} in {inside:?}"))
}

/// The tint and box of the image painted inside `inside`.
fn icon_in(d: &Harn, inside: Rect) -> (Color32, Rect) {
    shapes(d)
        .into_iter()
        .find_map(|shape| match shape {
            Shape::Mesh(mesh)
                if mesh.texture_id != TextureId::default()
                    && inside.expand(0.5).contains_rect(mesh.calc_bounds()) =>
            {
                Some((mesh.vertices[0].color, mesh.calc_bounds()))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no image in {inside:?}"))
}

/// A wrapping control whose track has a definite width.
fn wide_wrapping(b: &mut Builder<'_, '_, App>, app: &App) {
    b.segmented("seg", app.mode, MODES)
        .wrapping()
        .classes(tw().w_px(300.0))
        .on_change(|app: &mut App, mode| app.mode = mode);
}

#[test]
fn a_wrapping_lists_cells_keep_their_content_width_in_a_wide_track() {
    let d = harness_with(Theme::Light, ShadcnStyle::Vega, |_| {}, wide_wrapping);
    let width = |mode| d.rect(Target::suffix(&cell_path(mode))).width();
    let (dark, system) = (width(Mode::Dark), width(Mode::System));
    assert!(
        system > dark + 4.0,
        "each cell grows from its label's width: Dark {dark}, System {system}"
    );
}

// ----- #42: text in a box taller than it -----

/// ```html
/// <div class="flex items-center w-fit p-[3px] rounded-lg bg-muted" style="height: <h>">
///   <span class="grow flex items-center justify-center text-center h-full">Light</span> …
/// </div>
/// ```
fn centred_cells(b: &mut Builder<'_, '_, App>, app: &App) {
    b.segmented("seg", app.mode, MODES)
        .classes(tw().h_px(app.height))
        .cells(tw().role(spec(app.font)))
        .on_change(|app: &mut App, mode| app.mode = mode);
}

#[test]
fn a_segmented_label_is_centred_in_a_cell_taller_than_it_at_any_height_and_size() {
    for (theme, shadcn) in COMBINATIONS {
        let mut d = harness_with(theme, shadcn, |_| {}, centred_cells);
        for height in [64.0, 77.0, 120.0] {
            for font in [11.0, 14.0, 20.0, 28.0] {
                d.app_mut().height = height;
                d.app_mut().font = font;
                d.frames(4);
                for (mode, label) in MODES {
                    let cell = d.rect(Target::suffix(&cell_path(mode)));
                    let text = text_box(&d, cell, label);
                    assert!(
                        cell.height() > text.height() + 8.0,
                        "precondition: the cell is taller than its text ({cell:?}, {text:?})"
                    );
                    assert!(
                        (text.center().y - cell.center().y).abs() <= 0.75,
                        "{theme:?} {shadcn:?} height {height} font {font} {label}: \
                         text centre {}, cell centre {}",
                        text.center().y,
                        cell.center().y,
                    );
                }
            }
        }
    }
}

/// ```html
/// <div class="flex flex-col gap-2">
///   <span class="h-24">top</span>
///   <span class="flex items-center h-24">middle</span>
///   <span class="flex flex-col justify-center h-24">column</span>
///   <span class="flex items-end h-24">bottom</span>
///   <span class="flex flex-col-reverse justify-end h-24">reversed</span>
/// </div>
/// ```
fn alignments(b: &mut Builder<'_, '_, App>, app: &App) {
    let h = app.height;
    b.div(tw().flex().flex_col().gap(2.0).role(spec(app.font)), |b| {
        b.span("top", tw().h_px(h), "top");
        b.span("middle", tw().flex().items_center().h_px(h), "middle");
        b.span(
            "column",
            tw().flex().flex_col().justify_center().h_px(h),
            "column",
        );
        b.span("bottom", tw().flex().items_end().h_px(h), "bottom");
        b.span(
            "reversed",
            tw().flex().flex_col_reverse().justify_end().h_px(h),
            "reversed",
        );
        b.span("grid", tw().grid().items_center().h_px(h), "grid");
        b.span("baseline", tw().flex().items_baseline().h_px(h), "baseline");
    });
}

#[test]
fn a_text_leaf_places_its_line_by_its_own_vertical_alignment() {
    let mut d = harness(Theme::Light, alignments);
    for height in [30.0, 64.0, 100.0] {
        for font in [12.0, 16.0, 24.0] {
            d.app_mut().height = height;
            d.app_mut().font = font;
            d.frames(4);
            for (name, expected) in [
                ("top", 0.0),
                ("middle", 0.5),
                ("column", 0.5),
                ("bottom", 1.0),
                ("reversed", 0.0),
                ("grid", 0.5),
                ("baseline", 0.0),
            ] {
                let leaf = d.rect(Target::suffix(&format!("/\"{name}\"")));
                let text = text_box(&d, leaf, name);
                assert!(
                    leaf.height() >= text.height(),
                    "precondition: {name} fits its text at height {height}, font {font}"
                );
                let spare = leaf.height() - text.height();
                let at = text.min.y - leaf.min.y;
                assert!(
                    (at - spare * expected).abs() <= 0.75,
                    "{name} at height {height}, font {font}: text {at} down of {spare} spare"
                );
            }
        }
    }
}

// ----- #43 item 1 and 4: icon cells and the gap between cells -----

/// ```html
/// <div class="flex items-center w-fit h-9 p-[3px] gap-[2px] rounded-lg bg-muted">
///   <span class="grow flex items-center justify-center gap-[6px] px-2 py-1 rounded-md"><svg class="size-4"/>Light</span> …
/// </div>
/// ```
fn icon_cells(b: &mut Builder<'_, '_, App>, app: &App) {
    let options = [
        Choice::new(Mode::Light, "Light").icon(app.icon()),
        Choice::new(Mode::Dark, "Dark").icon(app.icon()),
        Choice::new(Mode::System, "System"),
    ];
    b.segmented("seg", app.mode, options)
        .on_change(|app: &mut App, mode| app.mode = mode);
}

#[test]
fn an_icon_cell_has_the_styled_icon_gap_label_and_the_cells_text_colour() {
    for (theme, shadcn) in COMBINATIONS {
        let d = harness_with(
            theme,
            shadcn,
            |style| {
                style
                    .sheet
                    .as_app()
                    .rule(tabs::Part::List, |t| t.gap_x_px(3.0))
                    .rule(tabs::Part::Trigger, |t| {
                        t.gap_px(7.0)
                            .descendants(eggshell_ui::Match::glyph(), |g| g.size_px(18.0))
                    });
            },
            icon_cells,
        );
        let cells = MODES.map(|(mode, _)| d.rect(Target::suffix(&cell_path(mode))));
        for pair in cells.windows(2) {
            assert!(
                (pair[1].min.x - pair[0].max.x - 3.0).abs() < 0.01,
                "{theme:?} {shadcn:?}: the column gap separates the cells ({pair:?})"
            );
        }
        for (index, (mode, label)) in MODES.into_iter().enumerate() {
            let cell = cells[index];
            let text = text_box(&d, cell, label);
            let ink = text_color(&d, cell, label);
            if mode == Mode::System {
                assert!(
                    shapes(&d).into_iter().all(|shape| !matches!(
                        shape,
                        Shape::Mesh(mesh) if cell.contains_rect(mesh.calc_bounds())
                    )),
                    "a cell without an icon draws none"
                );
                continue;
            }
            let (tint, icon) = icon_in(&d, cell);
            assert_eq!(icon.size(), vec2(18.0, 18.0), "icon_size");
            assert!(
                (text.min.x - icon.max.x - 7.0).abs() < 0.75,
                "{theme:?} {shadcn:?} {label}: icon_gap ({icon:?} then {text:?})"
            );
            assert_eq!(tint, ink, "{theme:?} {shadcn:?} {label}: tint");
            assert!(
                (icon.center().y - cell.center().y).abs() <= 0.75,
                "the icon is centred in the cell"
            );
        }
        let (_, unselected_before) = icon_in(&d, cells[1]);
        assert!(unselected_before.width() > 0.0);
    }
}

#[test]
fn an_icon_follows_the_hover_colour_and_clicking_the_cell_chooses_it() {
    let mut d = sections_with(
        Theme::Light,
        ShadcnStyle::Vega,
        |style| {
            style.sheet.rule_when(
                tabs::Part::Trigger,
                When::always().not_aria(Aria::Selected),
                |t| t.hover(|p| p.text(Color32::from_rgb(200, 30, 30))),
            );
        },
        icon_cells,
    );
    let dark = cell_path(Mode::Dark);
    d.hover(Target::suffix(&dark));
    d.frames(12);
    let (tint, _) = icon_in(&d, d.rect(Target::suffix(&dark)));
    assert_eq!(tint, Color32::from_rgb(200, 30, 30), "tinted by hover text");
    d.click(Target::suffix(&dark));
    d.frames(2);
    assert_eq!(d.app().mode, Mode::Dark);
    let label = d
        .harness()
        .get_by_role_and_label(Role::RadioButton, "Dark")
        .accesskit_node()
        .toggled();
    assert_eq!(
        label,
        Some(egui::accesskit::Toggled::True),
        "the icon cell is a chosen radio button named by its label"
    );
}

// ----- #43 item 2: caller classes over the styled ones -----

fn merged_segmented(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div(tw().w_px(400.0), |b| {
        b.segmented("seg", app.mode, MODES)
            .classes(tw().w_full())
            .cells(tw().flex_1())
            .on_change(|app: &mut App, mode| app.mode = mode);
    });
}

#[test]
fn track_and_cell_classes_merge_over_the_styled_ones_and_keep_the_style() {
    for (theme, shadcn) in COMBINATIONS {
        let mut d = harness_with(theme, shadcn, |_| {}, merged_segmented);
        let height = tab_list_height(&d.app().style);
        let track = d.rect(Target::suffix("/\"seg\""));
        assert_eq!(track.width(), 400.0, "w_full replaced w_fit");
        assert_eq!(track.height(), height, "the styled height stays");
        let cells = MODES.map(|(mode, _)| d.rect(Target::suffix(&cell_path(mode))));
        let widths: Vec<_> = cells.iter().map(|cell| cell.width()).collect();
        assert!(
            widths.windows(2).all(|w| (w[0] - w[1]).abs() < 0.01),
            "flex-1 shares the track equally: {widths:?}"
        );
        assert!(widths[0] > 100.0, "precondition: the cells are wide");
        let keys = tabs::Part::trigger_keys(
            Size::DEFAULT,
            segmented::Rows::One,
            Cell::Pressed,
            Enablement::Enabled,
        );
        let style = &d.app().style;
        let fill = support::part_at(style, tabs::Part::Trigger, &keys)
            .paint_classes()
            .background;
        assert_eq!(Some(box_at(&d, cells[0]).fill), fill, "styled paint");
        for (mode, label) in MODES {
            let cell = d.rect(Target::suffix(&cell_path(mode)));
            let text = text_box(&d, cell, label);
            assert!(
                (text.center().x - cell.center().x).abs() <= 0.75,
                "{theme:?} {shadcn:?} {label}: centred across a wide cell"
            );
        }
        d.click(Target::suffix(&cell_path(Mode::System)));
        d.frames(2);
        assert_eq!(d.app().mode, Mode::System, "still interactive");
    }
}

/// One of every owned widget, each with a caller width.
fn classed(b: &mut Builder<'_, '_, App>, _: &App) {
    let wide = || tw().w_px(321.0);
    b.div(tw().flex().flex_col().items_start().gap(2.0), |b| {
        b.button("button", "Save").classes(wide()).add();
        b.checkbox("checkbox", "Agree", false)
            .classes(wide())
            .on_change(|_: &mut App, _| {});
        b.radio_group("radio", Mode::Light, MODES)
            .classes(wide())
            .on_change(|_: &mut App, _| {});
        b.switch("switch", "Alerts", false)
            .classes(wide())
            .on_change(|_: &mut App, _| {});
        b.slider("slider", 0.5, 0.0..=1.0)
            .named("Volume")
            .classes(wide())
            .on_change(|_: &mut App, _| {});
        b.select("select", Mode::Light, MODES)
            .named("Mode")
            .classes(wide())
            .on_change(|_: &mut App, _| {});
        b.number_field("number_field", 1.0, 0.0..=9.0)
            .named("Count")
            .classes(wide())
            .on_change(|_: &mut App, _| {});
        b.segmented("segmented", Mode::Light, MODES)
            .classes(wide())
            .on_change(|_: &mut App, _| {});
    });
}

#[test]
fn every_owned_widget_takes_caller_classes_over_its_own() {
    for (theme, shadcn) in COMBINATIONS {
        let d = harness_with(theme, shadcn, |_| {}, classed);
        let style = &d.app().style;
        for path in [
            "/\"button\"",
            "/\"checkbox\"/<div>",
            "/\"radio\"",
            "/\"switch\"/<div>",
            "/\"slider\"/Track",
            "/\"select\"",
            "/\"number_field\"",
            "/\"segmented\"",
        ] {
            assert_eq!(rect_of(&d, path).width(), 321.0, "{path}");
        }
        let height = |path| d.rect(Target::suffix(path)).height();
        assert_eq!(
            height("/\"button\""),
            support::button::height(style, Size::DEFAULT)
        );
        assert_eq!(
            height("/\"select\""),
            style.select.sizes.get(Size::DEFAULT).height
        );
        assert_eq!(height("/\"number_field\""), style.tokens.control_height());
        assert_eq!(height("/\"segmented\""), tab_list_height(style));
    }
}

// ----- #43 item 5: a text role per widget section -----

fn roles(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div(tw().flex().flex_col().items_start().gap(2.0), |b| {
        b.button("button", "Save").add();
        b.segmented("seg", app.mode, MODES)
            .on_change(|_: &mut App, _| {});
        b.select("select", Mode::Light, MODES)
            .named("Mode")
            .on_change(|_: &mut App, _| {});
        b.checkbox("check", "Agree", false)
            .on_change(|_: &mut App, _| {});
    });
}

fn size_of_text(d: &Harn, inside: &str, text: &str) -> f32 {
    shapes(d)
        .into_iter()
        .find_map(|shape| match shape {
            Shape::Text(t)
                if support::painted_as(t.galley.text(), text)
                    && d.rect(Target::suffix(inside)).expand(1.0).contains(t.pos) =>
            {
                Some(t.galley.job.sections[0].format.font_id.size)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no text {text:?} in {inside}"))
}

#[test]
fn a_widget_section_has_its_own_text_role_that_defaults_to_the_styles() {
    for (theme, shadcn) in COMBINATIONS {
        let plain = harness_with(theme, shadcn, |_| {}, roles);
        let base = plain.app().style.text.size;
        // Sera's select trigger and checkbox label are `text-sm` beside its
        // `text-xs` controls (`style-sera.css` 995, 781).
        let sm = if shadcn == ShadcnStyle::Sera {
            plain.app().style.tokens.text.sm.size
        } else {
            base
        };
        for (path, text, size) in [
            ("/\"button\"", "Save", base),
            ("/\"seg\"/0", "Light", base),
            ("/\"select\"", "Light", sm),
            ("/\"check\"/<div>", "Agree", sm),
        ] {
            assert_eq!(size_of_text(&plain, path, text), size, "{path}: default");
        }
        let d = harness_with(
            theme,
            shadcn,
            |style| {
                style.sheet.as_app().rule_when(
                    eggshell_ui::owned::button::Part::Root,
                    eggshell_ui::sheet::When::always(),
                    |t| t.role(spec(21.0)),
                );
                style
                    .sheet
                    .rule(tabs::Part::Trigger, |t| t.role(spec(17.0)));
                style
                    .sheet
                    .rule(eggshell_ui::owned::select::Part::Trigger, |t| {
                        t.role(spec(19.0))
                    });
                let mut checkbox = style.checkbox.clone();
                checkbox.text = Some(spec(23.0));
                style.checkbox = checkbox;
            },
            roles,
        );
        for (path, text, size) in [
            ("/\"button\"", "Save", 21.0),
            ("/\"seg\"/0", "Light", 17.0),
            ("/\"select\"", "Light", 19.0),
            ("/\"check\"/<div>", "Agree", 23.0),
        ] {
            assert_eq!(size_of_text(&d, path, text), size, "{path}");
        }
        assert_ne!(
            base, 21.0,
            "precondition: the roles differ from the default"
        );
    }
}

// ----- #43 item 8: toggle looks keyed by variant -----

/// The fill and text colour a default toggle has at rest on a page in
/// `style`, off or on.
fn toggle_look(style: &Style, on: bool) -> (Color32, Color32) {
    use eggshell_ui::sheet::Key;
    let mut keys = vec![Key::Variant(Variant::DEFAULT), Key::Size(Size::DEFAULT)];
    if on {
        keys.push(Key::Aria(Aria::Pressed));
    }
    let classes = support::part_at(style, eggshell_ui::owned::toggle::Part::Root, &keys);
    (
        classes
            .paint_classes()
            .background
            .unwrap_or(Color32::TRANSPARENT),
        match support::ink(style, &classes) {
            // shadcn's toggle sets no text colour: it inherits the page's.
            Color32::PLACEHOLDER => style.tokens.foreground,
            ink => ink,
        },
    )
}

fn toggles(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div(tw().flex().flex_col().items_start().gap(2.0), |b| {
        b.toggle("plain", "Plain", app.on)
            .on_change(|app: &mut App, on| app.on = on);
        b.toggle("tool", "Tool", app.on)
            .variant(ARMED)
            .on_change(|app: &mut App, on| app.on = on);
    });
}

#[test]
fn a_toggle_takes_its_off_and_on_looks_from_its_variant_and_keeps_toggling() {
    for theme in [Theme::Light, Theme::Dark] {
        let mut d = harness_with(
            theme,
            ShadcnStyle::Vega,
            |style| {
                let toggle = eggshell_ui::owned::toggle::Part::Root;
                let armed = When::always().variant(ARMED);
                style.sheet.as_app().rule_when(toggle, armed, |t| {
                    t.bg(Color32::from_rgb(40, 40, 40)).text(Color32::GRAY)
                });
                style
                    .sheet
                    .rule_when(toggle, armed.aria(Aria::Pressed), |t| {
                        let green = Color32::from_rgb(10, 120, 60);
                        t.bg(green)
                            .text(Color32::WHITE)
                            .hover(|p| p.bg(green).text(Color32::WHITE))
                    });
            },
            toggles,
        );
        let style = d.app().style.clone();
        let plain = d.rect(Target::suffix("/\"plain\""));
        let tool = d.rect(Target::suffix("/\"tool\""));
        assert_eq!(
            box_at(&d, plain).fill,
            toggle_look(&style, false).0,
            "the default variant is the old toggle"
        );
        assert_eq!(box_at(&d, tool).fill, Color32::from_rgb(40, 40, 40));
        d.click(Target::suffix("/\"tool\""));
        d.frames(14);
        assert!(d.app().on, "a toggle variant still toggles");
        assert_eq!(box_at(&d, tool).fill, Color32::from_rgb(10, 120, 60));
        assert_eq!(box_at(&d, plain).fill, toggle_look(&style, true).0);
        assert_eq!(
            text_color(&d, tool, "Tool"),
            Color32::WHITE,
            "the variant's text colour"
        );
        for name in ["Plain", "Tool"] {
            assert_eq!(
                d.harness()
                    .get_by_role_and_label(Role::Button, name)
                    .accesskit_node()
                    .toggled(),
                Some(egui::accesskit::Toggled::True),
                "{name} reports its pressed state"
            );
        }
    }
}

// ----- #43 item 9: disabled as node opacity -----

// ----- #43 item 10: icon buttons -----

fn icon_buttons(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div(tw().flex().gap(2.0).items_center(), |b| {
        b.button("icon", (app.icon(), "Search"))
            .size(size::ICON)
            .variant(eggshell_ui::theme::variant::GHOST)
            .on_click(|app: &mut App| app.clicks += 1);
        b.button("labelled", "Add")
            .icon(app.icon())
            .on_click(|app: &mut App| app.clicks += 10);
        b.toggle("toggle", (app.icon(), "Pin"), app.on)
            .size(size::ICON)
            .on_change(|app: &mut App, on| app.on = on);
    });
}

#[test]
fn an_icon_button_is_a_glyph_in_the_size_and_named_for_assistive_technology() {
    for (theme, shadcn) in COMBINATIONS {
        let mut d = harness_with(theme, shadcn, |_| {}, icon_buttons);
        let style = d.app().style.clone();
        let side = support::button::height(&style, size::ICON);
        let button = d.rect(Target::suffix("/\"icon\""));
        assert_eq!(
            button.size(),
            vec2(side, side),
            "{theme:?} {shadcn:?}: a square control, size-9 or size-8"
        );
        let (tint, glyph) = icon_in(&d, button);
        let glyph_side = if matches!(shadcn, ShadcnStyle::Mira | ShadcnStyle::Sera) {
            14.0
        } else {
            16.0
        };
        assert_eq!(
            glyph.size(),
            vec2(glyph_side, glyph_side),
            "[&_svg]:size-4, size-3.5 in Mira and Sera (style-mira.css:202, style-sera.css:146)"
        );
        assert!(glyph.center().distance(button.center()) <= 0.75, "centred");
        let ghost = support::button::look(theme, eggshell_ui::theme::variant::GHOST);
        assert_eq!(tint, ghost.text);

        d.hover(Target::suffix("/\"icon\""));
        d.frames(14);
        let (hovered, _) = icon_in(&d, button);
        assert_eq!(hovered, ghost.hover_text, "tinted per state");

        let labelled = d.rect(Target::suffix("/\"labelled\""));
        let (_, glyph) = icon_in(&d, labelled);
        assert_eq!(glyph.size(), vec2(glyph_side, glyph_side));
        let text = text_box(&d, labelled, "Add");
        let gap = if shadcn == ShadcnStyle::Mira {
            4.0
        } else {
            6.0
        };
        assert!(
            (text.min.x - glyph.max.x - gap).abs() < 0.75,
            "icon, then gap-1.5 (gap-1 in Mira, style-mira.css:186), then the label"
        );

        d.click(Target::suffix("/\"icon\""));
        d.click(Target::suffix("/\"toggle\""));
        d.frames(2);
        assert_eq!(d.app().clicks, 1);
        assert!(d.app().on);
        let _ = d.harness().get_by_role_and_label(Role::Button, "Search");
        assert_eq!(
            d.harness()
                .get_by_role_and_label(Role::Button, "Pin")
                .accesskit_node()
                .toggled(),
            Some(egui::accesskit::Toggled::True)
        );
    }
}

/// The name assistive technology reads for the button drawn at `path`.
fn read_name(d: &Harn, path: &str) -> String {
    let centre = d.rect(Target::suffix(path)).center();
    let mut found = d
        .harness()
        .query_all_by_role(Role::Button)
        .filter(|node| node.rect().contains(centre));
    let node = found.next();
    assert!(node.is_some(), "an accessible button at {path}");
    assert!(found.next().is_none(), "one accessible button at {path}");
    node.and_then(|node| node.accesskit_node().label())
        .unwrap_or_default()
}

#[test]
fn an_icon_faces_name_is_what_assistive_technology_reads() {
    let d = harness(Theme::Light, icon_buttons);
    assert_eq!(read_name(&d, "/\"icon\""), "Search", "an icon button");
    assert_eq!(read_name(&d, "/\"toggle\""), "Pin", "an icon toggle");
    assert_eq!(read_name(&d, "/\"labelled\""), "Add", "a text face");
}

fn icon_dropdown(b: &mut Builder<'_, '_, App>, app: &App) {
    b.dropdown_menu("more", (app.icon(), "More")).items(|m| {
        m.item("copy", "Copy")
            .on_click(|app: &mut App| app.clicks += 1)
    });
}

#[test]
fn an_icon_dropdowns_name_names_its_trigger_and_its_menu() {
    let mut d = harness(Theme::Light, icon_dropdown);
    assert_eq!(read_name(&d, "/\"more\""), "More", "the trigger");
    d.click(Target::suffix("/\"more\""));
    d.frames(4);
    let menu = d.harness().get_by_role(Role::Menu);
    assert_eq!(
        menu.accesskit_node().label().as_deref(),
        Some("More"),
        "the menu"
    );
}

fn renamed_faces(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div(tw().flex().gap(2.0).items_center(), |b| {
        b.button("role", "Viewer").named("Role").add();
        b.toggle("bold", "B", app.on)
            .named("Bold")
            .on_change(|app: &mut App, on| app.on = on);
        b.dropdown_menu("levels", "···")
            .named("The levels between")
            .items(|m| {
                m.item("docs", "Docs")
                    .on_click(|app: &mut App| app.clicks += 1)
            });
    });
}

#[test]
fn a_text_face_with_a_name_is_read_by_the_name_and_shows_the_text() {
    let d = harness(Theme::Light, renamed_faces);
    for (path, text, name) in [
        ("/\"role\"", "Viewer", "Role"),
        ("/\"bold\"", "B", "Bold"),
        ("/\"levels\"", "···", "The levels between"),
    ] {
        let rect = d.rect(Target::suffix(path));
        let _ = text_box(&d, rect, text);
        assert_eq!(read_name(&d, path), name, "{path}");
    }
}

#[test]
fn a_renamed_dropdown_names_its_trigger_and_its_menu() {
    let mut d = harness(Theme::Light, renamed_faces);
    d.click(Target::suffix("/\"levels\""));
    d.frames(4);
    let menu = d.harness().get_by_role(Role::Menu);
    assert_eq!(
        menu.accesskit_node().label().as_deref(),
        Some("The levels between"),
        "the menu"
    );
    assert_eq!(
        read_name(&d, "/\"levels\""),
        "The levels between",
        "the trigger"
    );
}

fn overridden_names(b: &mut Builder<'_, '_, App>, app: &App) {
    let named = || eggshell_ui::owned::button::Options::new().named("From options");
    b.div(tw().flex().gap(2.0).items_center(), |b| {
        b.button("icon", (app.icon(), "Search")).named("Find").add();
        b.button("empty", Face::Empty("Card".into()))
            .named("Open the card")
            .add();
        b.button("options", "Text").with_options(named()).add();
        b.button("after", "Text")
            .with_options(named())
            .named("From the chain")
            .add();
        b.button("before", "Text")
            .named("From the chain")
            .with_options(named())
            .add();
        b.toggle_item(
            &eggshell_ui::owned::toggle_group::Group::new("group", 0u8),
            1,
            "One",
        )
        .named("The first")
        .add();
    });
}

#[test]
fn named_overrides_whatever_name_the_face_gives() {
    let d = harness(Theme::Light, overridden_names);
    assert_eq!(read_name(&d, "/\"icon\""), "Find", "an icon face's tuple");
    assert_eq!(
        read_name(&d, "/\"empty\""),
        "Open the card",
        "an empty face"
    );
    assert_eq!(read_name(&d, "/\"options\""), "From options", "options");
    assert_eq!(
        read_name(&d, "/\"after\""),
        "From the chain",
        "set after options"
    );
    assert_eq!(
        read_name(&d, "/\"before\""),
        "From options",
        "options set after"
    );
    let member = d.harness().get_by_label("The first");
    assert_eq!(
        member.accesskit_node().role(),
        Role::RadioButton,
        "a group member"
    );
}

fn texture_icon() -> Icon {
    Icon::new(egui::ImageSource::Texture(egui::load::SizedTexture::new(
        egui::TextureId::default(),
        vec2(4.0, 4.0),
    )))
}

fn named_icons(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div(tw().flex().gap(2.0), |b| {
        b.button("tuple", (app.icon(), "Search")).add();
        b.button("named", app.icon()).named("Search").add();
        b.toggle("toggle", app.icon(), app.on)
            .named("Pin")
            .on_change(|app: &mut App, on| app.on = on);
    });
}

#[cfg(debug_assertions)]
#[test]
fn a_bare_icon_face_is_reported_unnamed() {
    let mut headless = eggshell_ui::testing::Headless::new(vec2(200.0, 100.0));
    headless.layout(&(), |b: &mut Builder<'_, '_, ()>, _| {
        b.button("bare", texture_icon()).add();
    });
    let report =
        eggshell_ui::testing::assert_reported(headless.ctx(), eggshell_ui::Problem::Unnamed);
    assert!(report.message.contains("\"bare\""), "{}", report.message);
}

#[test]
fn an_icon_named_by_its_tuple_or_by_named_is_not_reported() {
    let d = harness(Theme::Light, named_icons);
    assert_eq!(read_name(&d, "/\"named\""), "Search");
}

#[cfg(debug_assertions)]
#[test]
fn a_button_with_neither_label_nor_name_is_reported() {
    let mut headless = eggshell_ui::testing::Headless::new(vec2(200.0, 100.0));
    headless.layout(&(), |b: &mut Builder<'_, '_, ()>, _| {
        b.button("nameless", "").add();
    });
    let report =
        eggshell_ui::testing::assert_reported(headless.ctx(), eggshell_ui::Problem::Unnamed);
    assert!(
        report.message.contains("no label and no name"),
        "{}",
        report.message
    );
}

#[test]
fn a_button_with_an_empty_label_and_a_name_is_not_reported() {
    let _d = harness(Theme::Light, |b, _| {
        b.button("named", Face::Empty("Named".into())).add()
    });
}

/// ```html
/// <button aria-pressed="false"><img> Pin</button>
/// ```
fn icon_toggle(b: &mut Builder<'_, '_, App>, app: &App) {
    b.toggle("toggle", "Pin", app.on)
        .icon(app.icon())
        .on_change(|app: &mut App, on| app.on = on);
}

#[test]
fn a_toggle_paints_its_icon_before_its_label_in_its_on_and_off_looks() {
    for (theme, shadcn) in COMBINATIONS {
        let mut d = harness_with(theme, shadcn, |_| {}, icon_toggle);
        let style = d.app().style.clone();
        let toggle = d.rect(Target::suffix("/\"toggle\""));
        let root = support::part_at(
            &style,
            eggshell_ui::owned::toggle::Part::Root,
            &[
                eggshell_ui::sheet::Key::Variant(Variant::DEFAULT),
                eggshell_ui::sheet::Key::Size(Size::DEFAULT),
            ],
        );
        let gap = root
            .style_at(style.tokens.spacing)
            .gap
            .width
            .into_raw()
            .value();
        // `size-4`, Sera's `size-3.5` (style-sera.css:1330).
        let glyph_side = style.tokens.points(if shadcn == ShadcnStyle::Sera {
            3.5
        } else {
            4.0
        });
        let (tint, glyph) = icon_in(&d, toggle);
        assert_eq!(glyph.size(), vec2(glyph_side, glyph_side));
        let text = text_box(&d, toggle, "Pin");
        assert!(
            (text.min.x - glyph.max.x - gap).abs() < 0.75,
            "{theme:?} {shadcn:?}: icon, then the toggle's gap, then the label"
        );
        let off = toggle_look(&style, false);
        assert_eq!(tint, off.1, "{theme:?} {shadcn:?}: tinted off");

        d.click(Target::suffix("/\"toggle\""));
        d.hover(egui::pos2(510.0, 390.0));
        d.frames(14);
        assert!(d.app().on, "the click toggled it");
        let on = toggle_look(&style, true);
        assert_eq!(box_at(&d, toggle).fill, on.0, "drawn in the on look");
        let (tint, _) = icon_in(&d, toggle);
        assert_eq!(tint, on.1, "{theme:?} {shadcn:?}: tinted on");
        assert_eq!(
            d.harness()
                .get_by_role_and_label(Role::Button, "Pin")
                .accesskit_node()
                .toggled(),
            Some(egui::accesskit::Toggled::True)
        );
    }
}

fn family_of(d: &Harn, text: &str) -> egui::FontFamily {
    shapes(d)
        .into_iter()
        .find_map(|shape| match shape {
            Shape::Text(shape) if support::painted_as(shape.galley.text(), text) => {
                Some(shape.galley.job.sections[0].format.font_id.family.clone())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{text:?} was painted"))
}

fn geist(weight: Weight) -> FontFamily {
    FontFamily::Name(format!("Geist/{}", weight.number()).into())
}

fn plain_segmented(b: &mut Builder<'_, '_, App>, app: &App) {
    b.segmented("seg", app.mode, MODES)
        .on_change(|app: &mut App, mode| app.mode = mode);
}

#[test]
fn the_selected_cell_draws_its_own_weight_and_the_others_keep_the_base() {
    let family = |selected_weight| {
        let d = sections_with(
            Theme::Light,
            ShadcnStyle::Vega,
            |style| {
                let text = TextSpec {
                    weight: Weight::Medium,
                    ..style.text.clone()
                };
                style
                    .sheet
                    .rule(tabs::Part::Trigger, move |t| t.role(text.clone()));
                if let Some(weight) = selected_weight {
                    style.sheet.rule_when(
                        tabs::Part::Trigger,
                        When::always().aria(Aria::Selected),
                        move |t| t.font_weight(weight),
                    );
                }
            },
            plain_segmented,
        );
        (
            family_of(&d, "Light"),
            family_of(&d, "Dark"),
            family_of(&d, "System"),
        )
    };
    let base = family(None);
    assert_eq!(
        base,
        (
            geist(Weight::Medium),
            geist(Weight::Medium),
            geist(Weight::Medium)
        ),
        "precondition: with no selected weight every cell draws the base"
    );
    assert_eq!(
        family(Some(Weight::SemiBold)),
        (
            geist(Weight::SemiBold),
            geist(Weight::Medium),
            geist(Weight::Medium)
        ),
        "Light is the selected cell"
    );
}

fn underlined_field(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div(tw().w_px(200.0), |b| {
        b.text_field("field", "Text")
            .named("Field")
            .on_change(|_: &mut App, _| {});
    });
}

/// The colour of the one-point rule painted along `field`'s top or bottom
/// edge, if one is.
fn rule_along(d: &Harn, field: Rect, bottom: bool) -> Option<Color32> {
    let edge = if bottom {
        field.max.y
    } else {
        field.min.y + 1.0
    };
    shapes(d).into_iter().find_map(|shape| match shape {
        Shape::Rect(r)
            if (r.rect.height() - 1.0).abs() < 0.01
                && (r.rect.max.y - edge).abs() < 0.01
                && r.rect.width() > field.width() / 2.0
                && field.expand(1.0).contains_rect(r.rect) =>
        {
            Some(r.fill)
        }
        _ => None,
    })
}

/// shadcn's Sera field: `border-transparent border-b-input
/// focus-visible:border-b-ring` (`style-sera.css` 669), a rule under the
/// text that takes the ring colour with focus, and none over it.
#[test]
fn a_sera_field_is_an_underline_that_takes_the_ring_colour_with_focus() {
    for theme in [Theme::Light, Theme::Dark] {
        let mut d = harness_with(theme, ShadcnStyle::Sera, |_| {}, underlined_field);
        let tokens = d.app().style.tokens.clone();
        assert_ne!(tokens.input, tokens.ring, "precondition");
        let field = d.rect(Target::suffix("/\"field\""));
        assert_eq!(rule_along(&d, field, true), Some(tokens.input), "{theme:?}");
        assert_eq!(rule_along(&d, field, false), None, "{theme:?}");
        d.click(Target::suffix("/\"field\""));
        d.frames(14);
        assert_eq!(rule_along(&d, field, true), Some(tokens.ring), "{theme:?}");
        assert_eq!(rule_along(&d, field, false), None, "{theme:?}");
        let boxed = shapes(&d).into_iter().any(|shape| {
            matches!(shape, Shape::Rect(r)
                if r.stroke.width > 0.0
                    && r.stroke.color.a() > 0
                    && r.rect.expand(1.0).contains_rect(field.shrink(1.0))
                    && field.expand(1.0).contains_rect(r.rect))
        });
        assert!(
            !boxed,
            "{theme:?}: egui strokes no box round the focused field"
        );
    }
}

fn number_field(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div(tw().w_px(200.0), |b| {
        b.number_field("number", 3.0, 0.0..=10.0)
            .named("Count")
            .on_change(|_: &mut App, _| {});
    });
}

/// A double click selects a number field's value, which stays painted in
/// every style, Sera's underlined field too.
#[test]
fn a_focused_number_field_still_paints_its_value() {
    for (theme, shadcn) in COMBINATIONS {
        let mut d = harness_with(theme, shadcn, |_| {}, number_field);
        let field = d.rect(Target::suffix("/\"number\""));
        let fill = d.app().style.selection.focused.fill;
        assert!(
            !support::selection_painted(&d, field, "3", fill),
            "precondition: {theme:?} {shadcn:?} starts unselected"
        );
        d.double_click(Target::suffix("/\"number\""));
        d.frames(14);
        assert!(
            support::selection_painted(&d, field, "3", fill),
            "precondition: {theme:?} {shadcn:?} selects the value"
        );
        assert!(
            text_color(&d, field, "3").a() > 0,
            "{theme:?} {shadcn:?}: the selected value is painted"
        );
    }
}

const NAME: &str = "Ada Lovelace";
const FOCUS_BORDER: Color32 = Color32::from_rgb(230, 30, 30);

fn text_field(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div(tw().w_px(200.0), |b| {
        b.text_field("text", NAME)
            .named("Name")
            .on_change(|_: &mut App, _| {});
    });
}

/// The field `text_field` draws, focused, its text all selected.
fn selected_field(
    theme: Theme,
    shadcn: ShadcnStyle,
    edit: impl FnOnce(&mut Style),
) -> (Harn, Rect) {
    let mut d = harness_with(theme, shadcn, edit, text_field);
    let target = Target::suffix("/\"text\"");
    let field = d.rect(target.clone());
    d.click(target);
    d.frames(2);
    d.select_all();
    d.frames(4);
    assert!(
        matches!(
            d.focused(),
            Some(Focused::Widget { within: Some(path) } | Focused::Node(path)) if path.ends_with("\"text\"")
        ),
        "precondition: {theme:?} {shadcn:?}: the field is focused, not {:?}",
        d.focused()
    );
    let fill = d.app().style.selection.focused.fill;
    assert!(
        support::selection_painted(&d, field, NAME, fill),
        "precondition: {theme:?} {shadcn:?}: the text is selected"
    );
    (d, field)
}

/// A field's input rule with every colour told apart: text, rest border and
/// focus border.
fn told_apart(style: &mut Style) {
    style
        .sheet
        .as_app()
        .rule(eggshell_ui::owned::input::Part::Root, |t| {
            t.border(2.0)
                .border_color(Color32::from_rgb(20, 20, 20))
                .text(Color32::from_rgb(30, 30, 30))
                .focus(|p| p.border_color(FOCUS_BORDER))
        });
}

/// The colour `text_field`'s text is painted in, unfocused.
fn unselected(theme: Theme, shadcn: ShadcnStyle, edit: impl FnOnce(&mut Style)) -> Color32 {
    let d = harness_with(theme, shadcn, edit, text_field);
    text_color(&d, d.rect(Target::suffix("/\"text\"")), NAME)
}

/// Selected text in a field keeps the field's text colour (#596), not the
/// focus border's, which egui would paint it in.
#[test]
fn selected_field_text_keeps_the_fields_colour() {
    let own = unselected(Theme::Light, ShadcnStyle::Vega, told_apart);
    let (d, field) = selected_field(Theme::Light, ShadcnStyle::Vega, told_apart);
    let selected = text_color(&d, field, NAME);
    assert_ne!(selected, FOCUS_BORDER);
    assert_eq!(selected, own);
    for (theme, shadcn) in COMBINATIONS {
        let own = unselected(theme, shadcn, |_| {});
        let (d, field) = selected_field(theme, shadcn, |_| {});
        assert_eq!(text_color(&d, field, NAME), own, "{theme:?} {shadcn:?}");
    }
}

/// A focused field with a selection is still outlined in its focus border
/// colour, not its text's.
#[test]
fn a_focused_field_keeps_its_focus_border() {
    let (d, field) = selected_field(Theme::Light, ShadcnStyle::Vega, told_apart);
    assert_eq!(
        box_at(&d, field).stroke,
        egui::Stroke::new(2.0, FOCUS_BORDER)
    );
}
