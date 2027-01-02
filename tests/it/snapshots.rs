//! Golden images of the kaolin layouts, rendered by wgpu through kittest.
//!
//! Run them with `cargo xtask snapshots`, which selects a deterministic
//! software renderer; see the README for reviewing and updating goldens.

use eggshell_ui::prelude::*;
use eggshell_ui::theme::Shadcn;
use std::sync::Once;

use eggshell_ui::theme::{ShadcnStyle, Tokens};
use eggshell_ui::{Builder, LayoutState, TextStyle, tw};
use egui::{Color32, ImageSource, TextureHandle, TextureOptions, Vec2, load::SizedTexture};
use egui_kittest::Harness;

use eggshell_examples::common;

#[path = "../../examples/kaolin/layouts.rs"]
mod layouts;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/button.rs"]
mod button;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/kaolin/main.rs"]
mod kaolin_gallery;

#[allow(dead_code, reason = "the example's main and controls are not run here")]
#[path = "../../examples/custom_background.rs"]
mod custom_background;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/button_children.rs"]
mod button_children;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/choice_cards.rs"]
mod choice_cards;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/toggle_group.rs"]
mod toggle_group;

#[path = "../../examples/rich_text.rs"]
mod rich_text;

#[path = "../../examples/markdown.rs"]
mod markdown;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/typeset/main.rs"]
mod typeset;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/command_palette.rs"]
mod command_palette;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/dialog.rs"]
mod dialog;

use eggshell_examples::menu;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/accordion.rs"]
mod accordion_example;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/clipboard.rs"]
mod clipboard_example;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/control_sizes.rs"]
mod control_sizes_example;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/field_icons.rs"]
mod field_icons_example;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/file_tree.rs"]
mod file_tree_example;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/form_sections.rs"]
mod form_sections_example;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/icons.rs"]
mod icons_example;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/list_nav.rs"]
mod list_nav_example;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/menubar.rs"]
mod menubar_example;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/slider_header.rs"]
mod slider_header_example;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/swatch_picker.rs"]
mod swatch_picker;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/table.rs"]
mod table_example;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/chat_shell/main.rs"]
mod chat_shell;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/controls_gallery.rs"]
mod controls_gallery;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/form.rs"]
mod form;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/signup_form.rs"]
mod signup_form;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/flex_demos.rs"]
mod flex_demos;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/flex_example.rs"]
mod flex_example;

#[allow(dead_code, reason = "the example's main and controls are not run here")]
#[path = "../../examples/flex.rs"]
mod flex;

#[allow(dead_code, reason = "the example's main and controls are not run here")]
#[path = "../../examples/flex_grid.rs"]
mod flex_grid;

#[allow(dead_code, reason = "the example's main and controls are not run here")]
#[path = "../../examples/flex_wrap.rs"]
mod flex_wrap;

#[allow(dead_code, reason = "the example's main and controls are not run here")]
#[path = "../../examples/flexbox_guide.rs"]
mod flexbox_guide;

#[allow(dead_code, reason = "the example's main and controls are not run here")]
#[path = "../../examples/grow.rs"]
mod grow;

#[allow(dead_code, reason = "the example's main and controls are not run here")]
#[path = "../../examples/holy_grail.rs"]
mod holy_grail;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/known_gaps.rs"]
mod known_gaps;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/sidebar.rs"]
mod sidebar;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/todo.rs"]
mod todo;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/dnd_gallery.rs"]
mod dnd_gallery;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/scroll.rs"]
mod scroll_example;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/overflow.rs"]
mod overflow;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/long_list.rs"]
mod long_list;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/virtual_grid.rs"]
mod virtual_grid;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/virtual_list_example.rs"]
mod virtual_list_example;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/virtual_list_stable_id.rs"]
mod virtual_list_stable_id;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/stargazers.rs"]
mod stargazers;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/chat.rs"]
mod chat;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/flex_scroll.rs"]
mod flex_scroll;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/image_gallery.rs"]
mod image_gallery;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/notify.rs"]
mod notify_example;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/crate_ui.rs"]
mod crate_ui;

mod pop_out_window;

use crate::support;

const SIZE: Vec2 = Vec2::new(800.0, 600.0);

fn report_renderer() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let state = egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            Default::default(),
        );
        let info = state.adapter.get_info();
        println!("snapshot renderer: {info:?}");
        assert!(
            eggshell_ui::testing::screenshot::is_lavapipe(&info),
            "the goldens are rendered on Mesa lavapipe; `cargo xtask snapshots` selects it"
        );
    });
}

/// Draws `layout` over an 800 x 600 screen and compares it with the golden `name`.
fn snapshot(name: &str, layout: impl for<'f> Fn(&mut Builder<'_, 'f, ()>, ImageSource<'static>)) {
    snapshot_ink(name, (Color32::BLACK, egui::Theme::Dark), layout);
}

/// [`snapshot`] for the kaolin layouts, whose text is the light theme's foreground.
fn kaolin_snapshot(
    name: &str,
    layout: impl for<'f> Fn(&mut Builder<'_, 'f, ()>, ImageSource<'static>),
) {
    snapshot_ink(
        name,
        (
            Shadcn::new(ShadcnStyle::Vega)
                .tokens(egui::Theme::Light)
                .foreground,
            egui::Theme::Light,
        ),
        layout,
    );
}

fn snapshot_ink(
    name: &str,
    (ink, theme): (Color32, egui::Theme),
    layout: impl for<'f> Fn(&mut Builder<'_, 'f, ()>, ImageSource<'static>),
) {
    report_renderer();
    let mut state = LayoutState::new(&eggshell_ui::SharedLook::new(crate::support::shadcn()))
        .with_base_text(TextStyle::new(layouts::BODY, ink));
    let mut logo: Option<TextureHandle> = None;
    let mut harness = Harness::builder()
        .with_size(SIZE)
        .with_theme(theme)
        .build_ui(|ui| {
            eggshell_ui::testing::pin_scroll_bars(ui.ctx());
            let logo = logo.get_or_insert_with(|| {
                ui.ctx()
                    .load_texture("logo", layouts::logo_image(), TextureOptions::NEAREST)
            });
            let source = ImageSource::Texture(SizedTexture::from_handle(logo));
            let area = ui.max_rect();
            state
                .build(ui.ctx(), |b| layout(b, source))
                .layout(area)
                .draw(&mut (), ui);
        });
    harness.snapshot(name);
}

/// A layout that ignores the logo.
fn plain(
    layout: impl for<'f> Fn(&mut Builder<'_, 'f, ()>) + 'static,
) -> impl for<'f> Fn(&mut Builder<'_, 'f, ()>, ImageSource<'static>) {
    move |b, _| layout(b)
}

#[test]
fn kaolin_hello_world() {
    kaolin_snapshot("kaolin_hello_world", plain(layouts::hello_world));
}

#[test]
fn kaolin_directions() {
    kaolin_snapshot("kaolin_directions", plain(layouts::directions));
}

#[test]
fn kaolin_sizing() {
    kaolin_snapshot("kaolin_sizing", plain(layouts::sizing));
}

#[test]
fn kaolin_styling() {
    snapshot("kaolin_styling", plain(layouts::styling));
}

#[test]
fn kaolin_responsive() {
    kaolin_snapshot("kaolin_responsive", plain(layouts::responsive));
}

#[test]
fn kaolin_multi_column() {
    kaolin_snapshot("kaolin_multi_column", plain(layouts::multi_column));
}

#[test]
fn kaolin_text_wrapping() {
    kaolin_snapshot("kaolin_text_wrapping", plain(layouts::text_wrapping));
}

#[test]
fn kaolin_proportional_growth() {
    kaolin_snapshot(
        "kaolin_proportional_growth",
        plain(layouts::proportional_growth),
    );
}

#[test]
fn kaolin_nested() {
    kaolin_snapshot("kaolin_nested", plain(layouts::nested));
}

#[test]
fn kaolin_embedded_layout() {
    snapshot("kaolin_embedded_layout", layouts::embedded_layout);
}

/// An absolute overlay stacked by `z` inside a `relative` container, with
/// the chrome clipped by its parent.
///
/// ```html
/// <div class="relative size-full bg-[#dcdcdc] overflow-hidden">
///   <div class="absolute inset-4 bg-white rounded-lg border border-[#a0a0a0]"></div>
///   <div class="absolute top-8 left-8 w-[240px] h-[120px] z-20 bg-[#00008b] rounded-lg text-white p-2 ring-2 ring-black">z-20</div>
///   <div class="absolute top-16 left-16 w-[240px] h-[120px] z-10 bg-[#a0a0a0] rounded-lg p-2 text-right">z-10</div>
///   <div class="absolute -right-8 bottom-4 w-[200px] h-[80px] bg-[#606060] opacity-50"></div>
/// </div>
/// ```
#[test]
fn chrome_stacked_by_z() {
    snapshot(
        "chrome_stacked_by_z",
        plain(|b| {
            b.div(
                tw().relative()
                    .size_full()
                    .bg(Color32::LIGHT_GRAY)
                    .overflow_hidden(),
                |b| {
                    b.div(
                        tw().absolute()
                            .inset(4.0)
                            .bg(Color32::WHITE)
                            .rounded_lg()
                            .border(1.0)
                            .border_color(Color32::GRAY),
                        |_| {},
                    );
                    b.div(
                        tw().absolute()
                            .top(8.0)
                            .left(8.0)
                            .w_px(240.0)
                            .h_px(120.0)
                            .z(20)
                            .bg(Color32::DARK_BLUE)
                            .rounded_lg()
                            .text_color(Color32::WHITE)
                            .p(2.0)
                            .ring(2.0)
                            .ring_color(Color32::BLACK),
                        |b| b.text(tw(), "z-20"),
                    );
                    b.div(
                        tw().absolute()
                            .top(16.0)
                            .left(16.0)
                            .w_px(240.0)
                            .h_px(120.0)
                            .z(10)
                            .bg(Color32::GRAY)
                            .rounded_lg()
                            .p(2.0)
                            .text_right(),
                        |b| b.text(tw(), "z-10"),
                    );
                    b.div(
                        tw().absolute()
                            .right_px(-32.0)
                            .bottom(4.0)
                            .w_px(200.0)
                            .h_px(80.0)
                            .bg(Color32::DARK_GRAY)
                            .opacity(eggshell_ui::Opacity::new(0.5)),
                        |_| {},
                    );
                },
            );
        }),
    );
}

/// Translucent rounded cards with a deep offset shadow over a light ground:
/// the shadow must reach around the rounded corners (#52).
#[test]
fn glass_card_shadows() {
    let shadow = egui::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(90),
    };
    snapshot(
        "glass_card_shadows",
        plain(move |b| {
            b.div(
                tw().size_full()
                    .bg(Color32::from_rgb(236, 238, 242))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(12.0),
                |b| {
                    for radius in [6.0, 14.0, 28.0] {
                        b.div(
                            tw().w_px(180.0)
                                .h_px(120.0)
                                .rounded_px(radius)
                                .bg(Color32::from_white_alpha(150))
                                .shadow(shadow),
                            |_| {},
                        );
                    }
                },
            );
        }),
    );
}

#[test]
fn port_flex() {
    light_snapshot("port_flex", SIZE, (), flex::view);
}

#[test]
fn port_flex_wrap() {
    snapshot_controlled(
        "port_flex_wrap",
        flex_wrap::State::default(),
        flex_wrap::view,
    );
}

#[test]
fn port_flex_grid() {
    snapshot_controlled(
        "port_flex_grid",
        flex_grid::State::default(),
        flex_grid::view,
    );
}

#[test]
fn port_grow() {
    snapshot_controlled("port_grow", grow::State::default(), grow::view);
}

#[test]
fn port_holy_grail() {
    light_snapshot("port_holy_grail", SIZE, (), holy_grail::view);
}

fn guide(name: &str, title: &str, choice: usize) {
    snapshot_controlled(
        name,
        flexbox_guide::State::showing(title, choice),
        flexbox_guide::view,
    );
}

#[test]
fn flexbox_guide_centering() {
    guide("flexbox_guide_centering", "Perfect centering", 0);
}

#[test]
fn flexbox_guide_six_items() {
    guide(
        "flexbox_guide_six_items",
        "Six items, evenly distributed",
        0,
    );
}

#[test]
fn flexbox_guide_align_content_stretch() {
    guide("flexbox_guide_align_content_stretch", "align-content", 6);
}

#[test]
fn flexbox_guide_justify_space_evenly() {
    guide("flexbox_guide_justify_space_evenly", "justify-content", 5);
}

/// An example with its controls panel beside an 800 x 600 demo.
fn snapshot_controlled<A>(name: &str, app: A, view: support::View<A>) {
    snapshot_app(
        name,
        Vec2::new(1040.0, 600.0),
        app,
        TextStyle::new(layouts::BODY, Color32::BLACK),
        view,
        None,
    );
}

/// Draws an interactive example of `size` in the light theme the examples
/// run in, with the pointer at `pointer` (in the layout's coordinates, 8
/// points in from the window's corner), and compares it with the golden `name`.
fn snapshot_app<A>(
    name: &str,
    size: Vec2,
    app: A,
    base_text: TextStyle,
    view: support::View<A>,
    pointer: Option<egui::Pos2>,
) {
    snapshot_themed(
        name,
        size,
        (app, view, base_text),
        pointer,
        (egui::Theme::Light, |_, _| {}),
    );
}

/// [`snapshot_app`] in `theme`, which stock widgets draw themselves in.
fn snapshot_themed<A>(
    name: &str,
    size: Vec2,
    app: (A, support::View<A>, TextStyle),
    pointer: Option<egui::Pos2>,
    prepare: (egui::Theme, fn(&egui::Context, &A)),
) {
    snapshot_themed_in(ShadcnStyle::Vega, name, size, app, pointer, prepare);
}

/// A harness for a golden of `view` in `style` and `theme`, settled.
fn themed_harness<A>(
    style: ShadcnStyle,
    size: Vec2,
    (app, view, base_text): (A, support::View<A>, TextStyle),
    (theme, prepare): (egui::Theme, fn(&egui::Context, &A)),
) -> Harness<'static, support::Rig<A>> {
    report_renderer();
    let mut harness = support::harness_prepared(size, base_text, app, view, prepare);
    common::set_style(&harness.ctx, style);
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(2);
    harness
}

/// [`snapshot_themed`] with the examples switched to `style`.
fn snapshot_themed_in<A>(
    style: ShadcnStyle,
    name: &str,
    size: Vec2,
    (app, view, base_text): (A, support::View<A>, TextStyle),
    pointer: Option<egui::Pos2>,
    (theme, prepare): (egui::Theme, fn(&egui::Context, &A)),
) {
    let mut harness = themed_harness(style, size, (app, view, base_text), (theme, prepare));
    if let Some(pointer) = pointer {
        harness.hover_at(pointer);
        harness.run_steps(12);
    }
    harness.snapshot(name);
}

/// Paragraphs of spans: weights, italics, links, and inline code whose tint
/// follows it across a wrap.
#[test]
fn rich_text_light() {
    rich_text_in("rich_text_light", egui::Theme::Light);
}

#[test]
fn rich_text_dark() {
    rich_text_in("rich_text_dark", egui::Theme::Dark);
}

fn rich_text_in(name: &str, theme: egui::Theme) {
    snapshot_themed(
        name,
        Vec2::new(460.0, 280.0),
        (
            rich_text::State::default(),
            rich_text::view,
            common::base_text(theme),
        ),
        None,
        (theme, |_, _| {}),
    );
}

/// The Markdown test page: every construct the widget shows, and the ones
/// it shows as their source.
#[test]
fn markdown_light() {
    markdown_in("markdown_light", egui::Theme::Light);
}

#[test]
fn markdown_dark() {
    markdown_in("markdown_dark", egui::Theme::Dark);
}

fn markdown_in(name: &str, theme: egui::Theme) {
    snapshot_themed(
        name,
        Vec2::new(720.0, 1840.0),
        (
            markdown::State::default(),
            markdown::view,
            common::base_text(theme),
        ),
        None,
        (theme, |_, _| {}),
    );
}

/// shadcn/typeset's fixtures at its defaults, for the look to be compared
/// with shadcn's own.
#[test]
fn typeset_article_light() {
    typeset_of("typeset_article_light", typeset::Fixture::Article, 2900.0);
}

#[test]
fn typeset_docs_light() {
    typeset_of("typeset_docs_light", typeset::Fixture::Docs, 5600.0);
}

#[test]
fn typeset_changelog_light() {
    typeset_of(
        "typeset_changelog_light",
        typeset::Fixture::Changelog,
        1480.0,
    );
}

fn typeset_of(name: &str, fixture: typeset::Fixture, height: f32) {
    typeset_at(name, fixture, Vec2::new(720.0, height));
}

/// shadcn's docs fixture in a viewport of 48rem and wider, where typeset
/// sets the body at its plain size, not the narrow ×1.125 of the others.
#[test]
fn typeset_docs_wide_light() {
    typeset_at(
        "typeset_docs_wide_light",
        typeset::Fixture::Docs,
        Vec2::new(800.0, 5600.0),
    );
}

fn typeset_at(name: &str, fixture: typeset::Fixture, size: Vec2) {
    let theme = egui::Theme::Light;
    snapshot_themed(
        name,
        size,
        (
            typeset::State { fixture },
            typeset::view,
            common::base_text(theme),
        ),
        None,
        (theme, |_, _| {}),
    );
}

/// Icon toggles whose active one shows a `.children(..)` accent bar.
#[test]
fn button_children_light() {
    button_children_in("button_children_light", egui::Theme::Light);
}

#[test]
fn button_children_dark() {
    button_children_in("button_children_dark", egui::Theme::Dark);
}

fn button_children_in(name: &str, theme: egui::Theme) {
    snapshot_themed(
        name,
        Vec2::new(200.0, 80.0),
        (
            button_children::State::default(),
            button_children::view,
            TextStyle::new(
                layouts::BODY,
                Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
            ),
        ),
        None,
        (theme, |_, _| {}),
    );
}

/// A tool cluster and a card picker, each one `toggle_group::Group`.
#[test]
fn toggle_group_light() {
    toggle_group_in("toggle_group_light", egui::Theme::Light);
}

#[test]
fn toggle_group_dark() {
    toggle_group_in("toggle_group_dark", egui::Theme::Dark);
}

fn toggle_group_in(name: &str, theme: egui::Theme) {
    snapshot_themed(
        name,
        Vec2::new(380.0, 420.0),
        (
            toggle_group::State::default(),
            toggle_group::view,
            TextStyle::new(
                layouts::BODY,
                Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
            ),
        ),
        None,
        (theme, |_, _| {}),
    );
}

#[test]
fn choice_cards_light() {
    choice_cards_in("choice_cards_light", egui::Theme::Light);
}

#[test]
fn choice_cards_dark() {
    choice_cards_in("choice_cards_dark", egui::Theme::Dark);
}

fn choice_cards_in(name: &str, theme: egui::Theme) {
    snapshot_themed(
        name,
        Vec2::new(420.0, 560.0),
        (
            choice_cards::State::default(),
            choice_cards::view,
            TextStyle::new(
                layouts::BODY,
                Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
            ),
        ),
        None,
        (theme, |_, _| {}),
    );
}

#[test]
fn splitter_grip_light() {
    splitter_grip_in("splitter_grip_light", egui::Theme::Light);
}

#[test]
fn splitter_grip_dark() {
    splitter_grip_in("splitter_grip_dark", egui::Theme::Dark);
}

/// shadcn's `ResizableHandle withHandle`, between side-by-side panes and
/// between stacked ones.
///
/// ```html
/// <ResizablePanelGroup orientation="horizontal" class="rounded-lg border">
///   <ResizablePanel defaultSize="120px" /><ResizableHandle withHandle />
///   <ResizablePanel>
///     <ResizablePanelGroup orientation="vertical">
///       <ResizablePanel defaultSize="80px" /><ResizableHandle withHandle />
///       <ResizablePanel />
///     </ResizablePanelGroup>
///   </ResizablePanel>
/// </ResizablePanelGroup>
/// ```
fn splitter_grip_in(name: &str, theme: egui::Theme) {
    use eggshell_ui::owned::splitter::PaneSize;
    fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
        b.div(tw().p(4.0).size_full(), |b| {
            b.div(tw().flex().size_full(), |b| {
                b.div(tw().w_px(120.0).shrink_0(), |_| {});
                b.splitter("left")
                    .before(PaneSize::new(120.0))
                    .with_handle()
                    .named("Left")
                    .on_resize(|_: &mut (), _| {});
                b.div(tw().flex().flex_col().flex_1(), |b| {
                    b.div(tw().h_px(80.0).shrink_0(), |_| {});
                    b.splitter("top")
                        .before(PaneSize::new(80.0))
                        .with_handle()
                        .named("Top")
                        .on_resize(|_: &mut (), _| {});
                    b.div(tw().flex_1(), |_| {});
                });
            });
        });
    }
    snapshot_themed(
        name,
        Vec2::new(320.0, 200.0),
        (
            (),
            view,
            TextStyle::new(
                layouts::BODY,
                Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
            ),
        ),
        None,
        (theme, |_, _| {}),
    );
}

/// The todo list with the pointer over the second row: its highlight, and the
/// Remove action revealed by group hover.
#[test]
fn todo_row_hovered() {
    todo_hovered("todo_row_hovered", egui::Theme::Light);
}

#[test]
fn todo_row_hovered_dark() {
    todo_hovered("todo_row_hovered_dark", egui::Theme::Dark);
}

fn todo_hovered(name: &str, theme: egui::Theme) {
    snapshot_themed(
        name,
        Vec2::new(520.0, 260.0),
        (
            todo::State::default(),
            todo::view,
            TextStyle::new(
                layouts::BODY,
                Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
            ),
        ),
        Some(egui::pos2(200.0, 88.0)),
        (theme, |_, _| {}),
    );
}

/// The todo list with the layout debug overlay on and the pointer over the
/// second row: every node's hairline, the hovered node's path and rect, and
/// the frame-timing readout. The readout's numbers are measured, so its box is
/// masked (magenta): the golden pins where it sits and how much room it takes.
#[test]
fn debug_overlay_todo() {
    report_renderer();
    let theme = egui::Theme::Light;
    let mut harness = support::harness_prepared(
        Vec2::new(520.0, 260.0),
        TextStyle::new(
            layouts::BODY,
            Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
        ),
        todo::State::default(),
        todo::view,
        |ctx, _| eggshell_ui::DebugOverlay::set(ctx, eggshell_ui::DebugOverlay::Outlines),
    );
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(2);
    harness.hover_at(egui::pos2(200.0, 88.0));
    harness.run_steps(12);
    fn readout(shape: &egui::Shape) -> Option<egui::Rect> {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().find_map(readout),
            egui::Shape::Text(text) if text.galley.text().contains("fps") => {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => None,
        }
    }
    let readout = harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| readout(&clipped.shape))
        .expect("the overlay draws the readout");
    harness.mask(readout.expand2(egui::vec2(4.0, 2.0)));
    harness.snapshot("debug_overlay_todo");
}

/// Every box of the demo, with the pointer over the `ext clickable` button.
#[test]
fn port_custom_background() {
    snapshot_app(
        "port_custom_background",
        Vec2::new(1640.0, 700.0),
        custom_background::State::default(),
        TextStyle::new(layouts::BODY, Color32::BLACK),
        custom_background::view,
        Some(egui::pos2(1150.0, 490.0)),
    );
}

/// The selectable button selected, the counting button under the pointer.
#[test]
fn port_button() {
    port_button_in("port_button", egui::Theme::Light);
}

#[test]
fn port_button_dark() {
    port_button_in("port_button_dark", egui::Theme::Dark);
}

fn port_button_in(name: &str, theme: egui::Theme) {
    snapshot_themed(
        name,
        Vec2::new(640.0, 520.0),
        (
            button::State {
                clicks: 3,
                selected: true,
            },
            button::view,
            TextStyle::new(
                layouts::BODY,
                Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
            ),
        ),
        Some(egui::pos2(440.0, 120.0)),
        (theme, |_, _| {}),
    );
}

/// Grid selected, a crate pill under the pointer.
#[test]
fn port_sidebar() {
    let state = sidebar::State {
        route: sidebar::Route::Example("Grid"),
    };
    snapshot_app(
        "port_sidebar",
        Vec2::new(640.0, 760.0),
        state,
        TextStyle::new(layouts::BODY, Color32::BLACK),
        sidebar::view,
        Some(egui::pos2(60.0, 560.0)),
    );
}

/// The chat shell showing `theme`, with `edit` applied to the app.
fn chat_shell_in(
    name: &str,
    theme: egui::Theme,
    edit: impl FnOnce(&mut chat_shell::state::App),
    pointer: Option<egui::Pos2>,
) {
    let mut app = chat_shell::state::App::default();
    edit(&mut app);
    let base = chat_shell::theme::Theme::new(theme).base_text();
    snapshot_themed(
        name,
        Vec2::new(1200.0, 760.0),
        (app, chat_shell::view::view, base),
        pointer,
        (theme, chat_shell::view::prepare),
    );
}

#[test]
fn chat_shell_splitter_hot_light() {
    chat_shell_splitter_hot("chat_shell_splitter_hot_light", egui::Theme::Light);
}

#[test]
fn chat_shell_splitter_hot_dark() {
    chat_shell_splitter_hot("chat_shell_splitter_hot_dark", egui::Theme::Dark);
}

/// The chat shell with the pointer on the sidebar's splitter: the shell
/// draws with `Refinements::eggshell()`, so the splitter shows its band
/// and `primary` line.
fn chat_shell_splitter_hot(name: &str, theme: egui::Theme) {
    let base = chat_shell::theme::Theme::new(theme).base_text();
    let mut harness = themed_harness(
        ShadcnStyle::Vega,
        Vec2::new(1200.0, 760.0),
        (
            chat_shell::state::App::default(),
            chat_shell::view::view,
            base,
        ),
        (theme, chat_shell::view::prepare),
    );
    let splitter = harness
        .state()
        .nodes
        .iter()
        .map(|(path, _)| path.clone())
        .find(|path| path.ends_with("Splitter(Sidebar)"))
        .expect("the sidebar's splitter");
    support::hover_node(&mut harness, &splitter);
    harness.run_steps(12);
    harness.snapshot(name);
}

/// The chat shell in the light theme with the pointer over a recent session.
#[test]
fn chat_shell_light() {
    chat_shell_in(
        "chat_shell_light",
        egui::Theme::Light,
        |_| {},
        Some(egui::pos2(120.0, 400.0)),
    );
}

/// The chat shell in the dark theme with the pointer over a recent session.
#[test]
fn chat_shell_dark() {
    chat_shell_in(
        "chat_shell_dark",
        egui::Theme::Dark,
        |_| {},
        Some(egui::pos2(120.0, 400.0)),
    );
}

/// The chat shell with a six-line draft, the thorough mode and the second
/// model: the composer has grown and the conversation has made room.
#[test]
fn chat_shell_composer_grown() {
    chat_shell_in(
        "chat_shell_composer_grown",
        egui::Theme::Dark,
        |app| {
            app.draft =
                "First line\nSecond line\nThird line\nFourth line\nFifth line\nSixth line".into();
            app.mode = chat_shell::state::Mode::Thorough;
            app.model = 1;
        },
        None,
    );
}

fn eleven_lines(app: &mut chat_shell::state::App) {
    app.draft = (1..=11)
        .map(|line| format!("Line number {line} of a long draft"))
        .collect::<Vec<_>>()
        .join("\n");
}

/// The chat shell with an eleven-line draft, past the composer's cap: the
/// text scrolls, and the fade at its edge blends into the composer's surface.
#[test]
fn chat_shell_composer_scrolling() {
    chat_shell_in(
        "chat_shell_composer_scrolling",
        egui::Theme::Dark,
        eleven_lines,
        None,
    );
}

/// [`chat_shell_composer_scrolling`] in the light theme, where the surface the
/// fade blends into is a different colour.
#[test]
fn chat_shell_composer_scrolling_light() {
    chat_shell_in(
        "chat_shell_composer_scrolling_light",
        egui::Theme::Light,
        eleven_lines,
        None,
    );
}

/// The controls gallery with every cell `width` points wide: the golden, and
/// the assertion that no widget's rect differs from the library's.
fn gallery(name: &str, width: f32) {
    gallery_in(name, width, egui::Theme::Light);
}

fn gallery_in(name: &str, width: f32, theme: egui::Theme) {
    gallery_styled(ShadcnStyle::Vega, name, width, theme);
}

fn gallery_styled(style: ShadcnStyle, name: &str, width: f32, theme: egui::Theme) {
    report_renderer();
    let state = controls_gallery::State {
        cell_width: controls_gallery::CellWidth::new(width),
        ..Default::default()
    };
    let mut harness = support::harness_prepared(
        Vec2::new(1400.0, 800.0),
        common::base_text_styled(theme, style),
        state,
        controls_gallery::view,
        controls_gallery::prepare,
    );
    common::set_style(&harness.ctx, style);
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(4);
    let reports = &harness.state().app.reports;
    assert!(
        controls_gallery::Control::ALL
            .iter()
            .all(|control| reports.contains_key(control)),
        "precondition: every checked cell drew: {:?}",
        reports.keys()
    );
    let mismatched: Vec<_> = reports
        .iter()
        .filter(|(_, report)| report.mismatch().is_some())
        .collect();
    assert!(mismatched.is_empty(), "{mismatched:?}");
    harness.snapshot(name);
}

#[test]
fn controls_gallery_narrow() {
    gallery("controls_gallery_narrow", 110.0);
}

#[test]
fn controls_gallery_default() {
    gallery("controls_gallery_default", 200.0);
}

#[test]
fn controls_gallery_dark() {
    gallery_in("controls_gallery_dark", 200.0, egui::Theme::Dark);
}

/// One owned section at the size the example opens with: the golden, and the
/// assertion that everything in it fits the window.
fn owned_section(name: &str, section: controls_gallery::Section, theme: egui::Theme) {
    owned_section_after(name, section, theme, |_| {});
}

/// [`owned_section`] after `act` has driven the harness.
fn owned_section_after(
    name: &str,
    section: controls_gallery::Section,
    theme: egui::Theme,
    act: impl FnOnce(&mut Harness<'static, support::Rig<controls_gallery::State>>),
) {
    owned_section_in(ShadcnStyle::Vega, name, section, theme, act);
}

fn owned_section_in(
    style: ShadcnStyle,
    name: &str,
    section: controls_gallery::Section,
    theme: egui::Theme,
    act: impl FnOnce(&mut Harness<'static, support::Rig<controls_gallery::State>>),
) {
    report_renderer();
    let state = controls_gallery::State {
        section,
        ..Default::default()
    };
    let mut harness = support::harness_prepared(
        controls_gallery::WINDOW,
        common::base_text_styled(theme, style),
        state,
        controls_gallery::view,
        controls_gallery::prepare,
    );
    common::set_style(&harness.ctx, style);
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(12);
    act(&mut harness);
    let bottom = harness
        .state()
        .nodes
        .iter()
        .map(|(_, rect)| rect.bottom())
        .fold(0.0, f32::max);
    // Sera's `h-10` buttons outgrow the window, as they do in shadcn's
    // reference at the same size (#566).
    let fits = bottom <= controls_gallery::WINDOW.y
        || (style == ShadcnStyle::Sera && section == controls_gallery::Section::Buttons);
    assert!(
        bottom > 100.0 && fits,
        "{name} reaches {bottom} in a {} high window",
        controls_gallery::WINDOW.y
    );
    harness.snapshot(name);
}

macro_rules! owned_section_goldens {
    ($($light:ident, $dark:ident: $section:ident;)*) => {$(
        #[test]
        fn $light() {
            owned_section(stringify!($light), controls_gallery::Section::$section, egui::Theme::Light);
        }

        #[test]
        fn $dark() {
            owned_section(stringify!($dark), controls_gallery::Section::$section, egui::Theme::Dark);
        }
    )*};
}

owned_section_goldens! {
    controls_gallery_buttons_light, controls_gallery_buttons_dark: Buttons;
    controls_gallery_choices_light, controls_gallery_choices_dark: Choices;
    controls_gallery_values_light, controls_gallery_values_dark: Values;
    controls_gallery_labels_light, controls_gallery_labels_dark: Labels;
    controls_gallery_disclosure_light, controls_gallery_disclosure_dark: Disclosure;
    controls_gallery_navigation_light, controls_gallery_navigation_dark: Navigation;
    controls_gallery_overlays_light, controls_gallery_overlays_dark: Overlays;
    controls_gallery_data_light, controls_gallery_data_dark: Data;
    controls_gallery_forms_light, controls_gallery_forms_dark: Forms;
    controls_gallery_cards_light, controls_gallery_cards_dark: Cards;
    controls_gallery_splitters_light, controls_gallery_splitters_dark: Splitters;
    controls_gallery_button_groups_light, controls_gallery_button_groups_dark: ButtonGroups;
    controls_gallery_sidebars_light, controls_gallery_sidebars_dark: Sidebars;
    controls_gallery_sidebars_collapsed_light, controls_gallery_sidebars_collapsed_dark: SidebarsCollapsed;
}

/// How a splitters golden drives the gallery's splitter section.
#[derive(Clone, Copy)]
struct SplitterShot {
    /// The pane content's segmented cell to click, if not the default.
    content: Option<&'static str>,
    grip: bool,
    /// Scroll each pane's text down this far.
    scrolled: Option<f32>,
}

macro_rules! splitter_goldens {
    ($($light:ident, $dark:ident: $shot:expr;)*) => {$(
        #[test]
        fn $light() {
            splitters_shot(stringify!($light), egui::Theme::Light, $shot);
        }

        #[test]
        fn $dark() {
            splitters_shot(stringify!($dark), egui::Theme::Dark, $shot);
        }
    )*};
}

splitter_goldens! {
    controls_gallery_splitters_grip_light, controls_gallery_splitters_grip_dark:
        SplitterShot { content: None, grip: true, scrolled: None };
    controls_gallery_splitters_text_light, controls_gallery_splitters_text_dark:
        SplitterShot { content: Some("Scrolling text"), grip: false, scrolled: None };
    controls_gallery_splitters_text_grip_light, controls_gallery_splitters_text_grip_dark:
        SplitterShot { content: Some("Scrolling text"), grip: true, scrolled: None };
    controls_gallery_splitters_text_scrolled_light, controls_gallery_splitters_text_scrolled_dark:
        SplitterShot { content: Some("Scrolling text"), grip: false, scrolled: Some(400.0) };
    controls_gallery_splitters_colors_light, controls_gallery_splitters_colors_dark:
        SplitterShot { content: Some("Colors"), grip: false, scrolled: None };
    controls_gallery_splitters_colors_grip_light, controls_gallery_splitters_colors_grip_dark:
        SplitterShot { content: Some("Colors"), grip: true, scrolled: None };
}

/// The gallery's splitters after `shot`'s clicks and scrolls, with the
/// pointer away and not drawn.
fn splitters_shot(name: &str, theme: egui::Theme, shot: SplitterShot) {
    owned_section_after(
        name,
        controls_gallery::Section::Splitters,
        theme,
        |harness| {
            let path_ending =
                |harness: &Harness<'static, support::Rig<controls_gallery::State>>, end: &str| {
                    harness
                        .state()
                        .nodes
                        .iter()
                        .map(|(path, _)| path.clone())
                        .find(|path| path.ends_with(end))
                        .unwrap_or_else(|| panic!("a node ending {end}"))
                };
            if let Some(label) = shot.content {
                use egui_kittest::kittest::Queryable as _;
                harness.get_by_label(label).click();
                harness.run_steps(6);
            }
            if shot.grip {
                let grip = path_ending(harness, "\"grip\"/Box");
                support::click_node(harness, &grip);
                harness.run_steps(6);
                let shown = harness
                    .state()
                    .nodes
                    .iter()
                    .filter(|(path, _)| path.ends_with("\"line\"/\"grip\""))
                    .count();
                assert_eq!(shown, 2, "a grip on each splitter");
            }
            if let Some(by) = shot.scrolled {
                for pane in ["One", "Two", "Three"] {
                    let path = path_ending(harness, &format!("\"{pane}\""));
                    let id = support::id_of(harness, &path);
                    support::shell(harness).scroll_by(id, Vec2::new(0.0, by));
                }
                harness.run_steps(6);
            }
            harness.hover_at(egui::pos2(1200.0, 700.0));
            harness.set_render_cursor(false);
            harness.run_steps(6);
        },
    );
}

/// The sidebar section with the pointer on a project of the inset sidebar:
/// its item fills and its action, shown on hover, appears.
#[test]
fn controls_gallery_sidebars_hovered_light() {
    sidebars_hovered(
        "controls_gallery_sidebars_hovered_light",
        egui::Theme::Light,
    );
}

#[test]
fn controls_gallery_sidebars_hovered_dark() {
    sidebars_hovered("controls_gallery_sidebars_hovered_dark", egui::Theme::Dark);
}

fn sidebars_hovered(name: &str, theme: egui::Theme) {
    owned_section_after(
        name,
        controls_gallery::Section::Sidebars,
        theme,
        |harness| {
            let end = "\"projects\"/\"Design Engineering\"/\"Design Engineering\"";
            let rect = harness
                .state()
                .nodes
                .iter()
                .find(|(path, _)| path.ends_with(end))
                .map(|(_, rect)| *rect)
                .expect("the project's button");
            harness.hover_at(rect.center());
            harness.set_render_cursor(false);
            harness.run_steps(6);
        },
    );
}

/// The collapsed sidebar section with the pointer on an icon of the inset
/// sidebar, collapsed to its icons: the icon fills and its tooltip shows
/// beside it.
#[test]
fn controls_gallery_sidebars_collapsed_tooltip_light() {
    sidebars_collapsed_pointed(
        "controls_gallery_sidebars_collapsed_tooltip_light",
        egui::Theme::Light,
        Pointed::Icon,
    );
}

#[test]
fn controls_gallery_sidebars_collapsed_tooltip_dark() {
    sidebars_collapsed_pointed(
        "controls_gallery_sidebars_collapsed_tooltip_dark",
        egui::Theme::Dark,
        Pointed::Icon,
    );
}

/// The sidebar section with the pointer on the docs sidebar's rail: its
/// line shows.
#[test]
fn controls_gallery_sidebars_rail_hovered_light() {
    sidebars_collapsed_pointed(
        "controls_gallery_sidebars_rail_hovered_light",
        egui::Theme::Light,
        Pointed::Rail,
    );
}

#[test]
fn controls_gallery_sidebars_rail_hovered_dark() {
    sidebars_collapsed_pointed(
        "controls_gallery_sidebars_rail_hovered_dark",
        egui::Theme::Dark,
        Pointed::Rail,
    );
}

/// The collapsed sidebar section with the pointer on the docs sidebar's
/// rail, which stays at the frame's edge: it fills and its line shows.
#[test]
fn controls_gallery_sidebars_collapsed_rail_hovered_light() {
    sidebars_collapsed_pointed(
        "controls_gallery_sidebars_collapsed_rail_hovered_light",
        egui::Theme::Light,
        Pointed::ClosedRail,
    );
}

#[test]
fn controls_gallery_sidebars_collapsed_rail_hovered_dark() {
    sidebars_collapsed_pointed(
        "controls_gallery_sidebars_collapsed_rail_hovered_dark",
        egui::Theme::Dark,
        Pointed::ClosedRail,
    );
}

/// What a sidebar golden points at.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pointed {
    /// An icon of the collapsed section's inset sidebar.
    Icon,
    /// The rail of the open section's docs sidebar.
    Rail,
    /// The rail of the collapsed section's docs sidebar, at the frame's
    /// edge.
    ClosedRail,
}

fn sidebars_collapsed_pointed(name: &str, theme: egui::Theme, pointed: Pointed) {
    let (section, end) = match pointed {
        Pointed::Icon => (
            controls_gallery::Section::SidebarsCollapsed,
            "\"projects\"/\"Design Engineering\"/\"Design Engineering\"",
        ),
        Pointed::Rail => (
            controls_gallery::Section::Sidebars,
            "\"docs\"/<Sidebar(Left)>/<Rail>",
        ),
        Pointed::ClosedRail => (
            controls_gallery::Section::SidebarsCollapsed,
            "\"docs\"/<Sidebar(Left)>/<Rail>",
        ),
    };
    owned_section_after(name, section, theme, |harness| {
        let rect = harness
            .state()
            .nodes
            .iter()
            .find(|(path, _)| path.ends_with(end))
            .map(|(_, rect)| *rect)
            .unwrap_or_else(|| panic!("a node ending {end}"));
        let at = match pointed {
            // Half the rail of a sidebar closed off its edge is outside the
            // frame.
            Pointed::ClosedRail => rect.right_center() - egui::vec2(4.0, 0.0),
            Pointed::Icon | Pointed::Rail => rect.center(),
        };
        harness.hover_at(at);
        harness.set_render_cursor(false);
        harness.run_steps(120);
        if pointed == Pointed::Icon {
            assert!(
                harness
                    .state()
                    .nodes
                    .iter()
                    .any(|(path, _)| path.contains("Tooltip(")),
                "the icon's tooltip shows"
            );
        }
    });
}

/// The enabled number field with its field focused: the ring surrounds the field.
fn focused_number_field(name: &str, theme: egui::Theme) {
    owned_section_after(name, controls_gallery::Section::Values, theme, |harness| {
        let field = harness
            .state()
            .nodes
            .iter()
            .map(|(path, _)| path.clone())
            .find(|path| path.ends_with(r#"("number_field", Enabled)"#))
            .expect("the number field");
        support::click_node(harness, &field);
        harness.run_steps(12);
        let rect = support::rect_of(harness, &field);
        assert!(
            support::ring_at(harness, rect).is_some(),
            "the focused number field is ringed"
        );
    });
}

#[test]
fn controls_gallery_number_field_focused_light() {
    focused_number_field(
        "controls_gallery_number_field_focused_light",
        egui::Theme::Light,
    );
}

#[test]
fn controls_gallery_number_field_focused_dark() {
    focused_number_field(
        "controls_gallery_number_field_focused_dark",
        egui::Theme::Dark,
    );
}

/// The values section with the enabled select's list open: the chosen
/// option marked, the first highlighted.
fn select_open(name: &str, theme: egui::Theme) {
    owned_section_after(name, controls_gallery::Section::Values, theme, |harness| {
        let trigger = harness
            .state()
            .nodes
            .iter()
            .map(|(path, _)| path.clone())
            .find(|path| path.ends_with("(\"select\", Enabled)"))
            .expect("the enabled select");
        support::click_node(harness, &trigger);
        harness.run_steps(12);
        let first = harness
            .state()
            .nodes
            .iter()
            .any(|(path, _)| path.contains("List") && path.ends_with("/Box/Group/Option(0)"));
        assert!(first, "the list is open");
    });
}

#[test]
fn controls_gallery_select_open_light() {
    select_open("controls_gallery_select_open_light", egui::Theme::Light);
}

#[test]
fn controls_gallery_select_open_dark() {
    select_open("controls_gallery_select_open_dark", egui::Theme::Dark);
}

/// One select, `top` points down a 360 by 320 window, opened over `chosen`
/// among four options or twenty; with none chosen it shows its placeholder.
struct SelectAt {
    top: f32,
    position: eggshell_ui::owned::select::Position,
    options: usize,
    chosen: Option<usize>,
}

const FRUITS: [&str; 20] = [
    "Apple",
    "Apricot",
    "Banana",
    "Blueberry",
    "Cherry",
    "Date",
    "Fig",
    "Grape",
    "Guava",
    "Kiwi",
    "Lemon",
    "Lime",
    "Mango",
    "Melon",
    "Orange",
    "Papaya",
    "Peach",
    "Pear",
    "Plum",
    "Quince",
];

fn select_at_view(b: &mut Builder<'_, '_, SelectAt>, app: &SelectAt) {
    b.div(tw().flex().flex_col().pl_px(90.0).pt_px(app.top), |s| {
        let options = FRUITS.into_iter().take(app.options).enumerate();
        s.select("pick", app.chosen, options)
            .placeholder("Pick a fruit")
            .position(app.position)
            .named("Fruit")
            .classes(tw().w_px(180.0))
            .on_change(|_: &mut SelectAt, _| {});
    });
}

fn select_at(name: &str, app: SelectAt) {
    let mut harness = select_harness(app, egui::Theme::Light);
    let trigger = harness
        .state()
        .nodes
        .iter()
        .map(|(path, _)| path.clone())
        .find(|path| path.ends_with(r#""pick""#))
        .expect("the select");
    support::click_node(&mut harness, &trigger);
    harness.run_steps(12);
    let open = harness
        .state()
        .nodes
        .iter()
        .any(|(path, _)| path.contains("List") && path.contains("/Option(0)"));
    assert!(open, "the list is open");
    harness.snapshot(name);
}

fn select_harness(app: SelectAt, theme: egui::Theme) -> Harness<'static, support::Rig<SelectAt>> {
    themed_harness(
        ShadcnStyle::Vega,
        Vec2::new(360.0, 320.0),
        (app, select_at_view, common::base_text(theme)),
        (theme, |_, _| {}),
    )
}

/// Nothing chosen: the trigger shows the placeholder in the muted colour.
fn select_placeholder(name: &str, theme: egui::Theme) {
    let app = SelectAt {
        top: 140.0,
        position: eggshell_ui::owned::select::Position::ItemAligned,
        options: 4,
        chosen: None,
    };
    let mut harness = select_harness(app, theme);
    harness.snapshot(name);
}

#[test]
fn select_placeholder_light() {
    select_placeholder("select_placeholder_light", egui::Theme::Light);
}

#[test]
fn select_placeholder_dark() {
    select_placeholder("select_placeholder_dark", egui::Theme::Dark);
}

/// Item-aligned with nothing chosen: the first option over the placeholder.
#[test]
fn select_item_aligned_placeholder_light() {
    select_at(
        "select_item_aligned_placeholder_light",
        SelectAt {
            top: 140.0,
            position: eggshell_ui::owned::select::Position::ItemAligned,
            options: 4,
            chosen: None,
        },
    );
}

/// Item-aligned, in the middle: the chosen option over the trigger's value.
#[test]
fn select_item_aligned_middle_light() {
    select_at(
        "select_item_aligned_middle_light",
        SelectAt {
            top: 140.0,
            position: eggshell_ui::owned::select::Position::ItemAligned,
            options: 4,
            chosen: Some(2),
        },
    );
}

/// Item-aligned, near the top: the last of four options pins the list to the
/// top margin, below the trigger.
#[test]
fn select_item_aligned_top_light() {
    select_at(
        "select_item_aligned_top_light",
        SelectAt {
            top: 8.0,
            position: eggshell_ui::owned::select::Position::ItemAligned,
            options: 4,
            chosen: Some(3),
        },
    );
}

/// Item-aligned, near the bottom: the first of four options pins the list to
/// the bottom margin, above the trigger.
#[test]
fn select_item_aligned_bottom_light() {
    select_at(
        "select_item_aligned_bottom_light",
        SelectAt {
            top: 264.0,
            position: eggshell_ui::owned::select::Position::ItemAligned,
            options: 4,
            chosen: Some(0),
        },
    );
}

/// Item-aligned, a long list near the top: scrolled to the chosen option,
/// which sits under the scroll-up button, with the scroll-down button below.
#[test]
fn select_item_aligned_long_light() {
    select_at(
        "select_item_aligned_long_light",
        SelectAt {
            top: 8.0,
            position: eggshell_ui::owned::select::Position::ItemAligned,
            options: 20,
            chosen: Some(6),
        },
    );
}

/// Popper, near the top: below the trigger, 4 points off it.
#[test]
fn select_popper_top_light() {
    select_at(
        "select_popper_top_light",
        SelectAt {
            top: 8.0,
            position: eggshell_ui::owned::select::Position::Popper,
            options: 4,
            chosen: Some(2),
        },
    );
}

/// Popper, near the bottom: flipped above the trigger.
#[test]
fn select_popper_bottom_light() {
    select_at(
        "select_popper_bottom_light",
        SelectAt {
            top: 264.0,
            position: eggshell_ui::owned::select::Position::Popper,
            options: 4,
            chosen: Some(2),
        },
    );
}

/// Popper, a long list: cut to the room inside the 10-point margin, with
/// the scroll buttons.
#[test]
fn select_popper_long_light() {
    select_at(
        "select_popper_long_light",
        SelectAt {
            top: 120.0,
            position: eggshell_ui::owned::select::Position::Popper,
            options: 20,
            chosen: Some(0),
        },
    );
}

/// How a gallery golden opens the overlay of a control.
#[derive(Clone, Copy)]
enum Opens {
    Click,
    /// Near the control's leading edge: the menu bar's first menu.
    ClickStart,
    /// Near the control's trailing edge: the combobox's chevron.
    ClickEnd,
    SecondaryClick,
    /// The pointer at rest on the control for a hover card's delay.
    Rest,
    /// At rest near the leading edge: the navigation menu's first trigger.
    RestStart,
    /// A click into the control, then some typing.
    Type(&'static str),
}

/// The section with the overlay of its control keyed `key` open: `marker`
/// is part of the path of a node of the open overlay.
fn overlay_open(
    name: &str,
    section: controls_gallery::Section,
    (key, opens, marker): (&str, Opens, &str),
    theme: egui::Theme,
) {
    owned_section_after(name, section, theme, |harness| {
        let quoted = format!("\"{key}\"");
        let at = harness
            .state()
            .nodes
            .iter()
            .find(|(path, _)| path.contains(&quoted))
            .map(|(_, rect)| *rect)
            .unwrap_or_else(|| panic!("the control {key}"));
        let open = |harness: &Harness<'static, support::Rig<controls_gallery::State>>| {
            harness
                .state()
                .nodes
                .iter()
                .any(|(path, _)| path.contains(marker))
        };
        assert!(!open(harness), "precondition: {marker} is closed");
        let start = egui::pos2(at.left() + 15.0, at.center().y);
        let click = |harness: &mut Harness<'static, support::Rig<controls_gallery::State>>,
                     at: egui::Pos2,
                     button: egui::PointerButton| {
            support::hover_over(harness, at);
            for pressed in [true, false] {
                harness.event(egui::Event::PointerButton {
                    pos: at,
                    button,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
                harness.step();
            }
        };
        match opens {
            Opens::Click => click(harness, at.center(), egui::PointerButton::Primary),
            Opens::ClickStart => click(harness, start, egui::PointerButton::Primary),
            Opens::ClickEnd => click(
                harness,
                egui::pos2(at.right() - 8.0, at.center().y),
                egui::PointerButton::Primary,
            ),
            Opens::SecondaryClick => click(harness, at.center(), egui::PointerButton::Secondary),
            Opens::Rest => {
                support::hover_over(harness, at.center());
                harness.run_steps(60);
            }
            Opens::RestStart => {
                support::hover_over(harness, start);
                harness.run_steps(40);
            }
            Opens::Type(text) => {
                click(harness, at.center(), egui::PointerButton::Primary);
                harness.event(egui::Event::Text(text.to_owned()));
                harness.step();
            }
        }
        harness.run_steps(30);
        assert!(open(harness), "{marker} opens");
    });
}

macro_rules! overlay_goldens {
    ($($light:ident, $dark:ident: $section:ident, $key:literal, $opens:expr, $marker:literal;)*) => {$(
        #[test]
        fn $light() {
            overlay_open(
                stringify!($light),
                controls_gallery::Section::$section,
                ($key, $opens, $marker),
                egui::Theme::Light,
            );
        }

        #[test]
        fn $dark() {
            overlay_open(
                stringify!($dark),
                controls_gallery::Section::$section,
                ($key, $opens, $marker),
                egui::Theme::Dark,
            );
        }
    )*};
}

overlay_goldens! {
    controls_gallery_dialog_open_light, controls_gallery_dialog_open_dark:
        Overlays, "dialog", Opens::Click, "\"dialog-content\"/<Box>";
    controls_gallery_alert_dialog_open_light, controls_gallery_alert_dialog_open_dark:
        Overlays, "alert-dialog", Opens::Click, "\"alert-dialog-content\"/<Box>";
    controls_gallery_sheet_open_light, controls_gallery_sheet_open_dark:
        Overlays, "sheet", Opens::Click, "\"sheet-content\"/<Box>";
    controls_gallery_popover_open_light, controls_gallery_popover_open_dark:
        Overlays, "popover", Opens::Click, "\"popover-content\"/<Box>";
    controls_gallery_dropdown_menu_open_light, controls_gallery_dropdown_menu_open_dark:
        Overlays, "dropdown-menu", Opens::Click, "\"dropdown-menu\"/<Menu>/<Box>";
    controls_gallery_context_menu_open_light, controls_gallery_context_menu_open_dark:
        Overlays, "context-menu", Opens::SecondaryClick, "<ContextMenu>/<Box>";
    controls_gallery_command_palette_open_light, controls_gallery_command_palette_open_dark:
        Overlays, "command-palette", Opens::Click, "\"command-palette-content\"/<Dialog>/<Box>";
    controls_gallery_combobox_open_light, controls_gallery_combobox_open_dark:
        Overlays, "combobox", Opens::ClickEnd, "\"combobox\")), Popover)/Box";
    controls_gallery_autosuggest_open_light, controls_gallery_autosuggest_open_dark:
        Overlays, "autosuggest", Opens::Type("Be"), "\"autosuggest\")), Suggestions)/Box";
    controls_gallery_hover_card_open_light, controls_gallery_hover_card_open_dark:
        Overlays, "hover-card", Opens::Rest, "\"hover-card\"/<\"Card\">/<\"Box\">";
    controls_gallery_toast_open_light, controls_gallery_toast_open_dark:
        Overlays, "toast", Opens::Click, "\"toast-stack\"/\"stack\"/NoticeId(1)";
    controls_gallery_notice_open_light, controls_gallery_notice_open_dark:
        Overlays, "notice", Opens::Click, "\"notice-stack\"/\"stack\"/NoticeId(1)";
    controls_gallery_menubar_open_light, controls_gallery_menubar_open_dark:
        Navigation, "menubar", Opens::ClickStart, "\"file\"/<Menu>/<Box>";
    controls_gallery_navigation_menu_open_light, controls_gallery_navigation_menu_open_dark:
        Navigation, "navigation", Opens::RestStart, "\"started\"/<Panel>";
}

#[test]
fn controls_gallery_wide() {
    gallery("controls_gallery_wide", 300.0);
}

/// The form part-way through: a name, the push switch on, the beta switch and
/// region select inert, two marks on, another accent, and Save inert for want
/// of an email.
#[test]
fn form() {
    let state = form::State {
        name: "Ada Lovelace".into(),
        push_alerts: true,
        language: 1,
        theme: form::Theme::Dark,
        marks: vec![form::Mark::Bold, form::Mark::Underline],
        accent: form::SWATCHES[4],
        ..Default::default()
    };
    snapshot_themed(
        "form",
        Vec2::new(760.0, 900.0),
        (
            state,
            form::view,
            TextStyle::new(layouts::BODY, Color32::BLACK),
        ),
        None,
        (egui::Theme::Light, form::prepare),
    );
}

#[test]
fn form_dark() {
    form_styled(ShadcnStyle::Vega, "form_dark", egui::Theme::Dark);
}

/// A toggle of the default and of the outline variant, off and on.
///
/// ```html
/// <div class="flex flex-col gap-3 p-4 size-full bg-background text-foreground">
///   <div class="flex gap-2"><button data-variant="default">Off</button><button aria-pressed="true">On</button></div>
///   <div class="flex gap-2"><button data-variant="outline">Off</button><button data-variant="outline" aria-pressed="true">On</button></div>
/// </div>
/// ```
fn toggle_variants(b: &mut Builder<'_, '_, ()>, _: &()) {
    use eggshell_ui::contract::Variant;
    use eggshell_ui::owned::toggle::variant;
    let t = common::tokens(b.ctx());
    b.div(
        tw().flex()
            .flex_col()
            .gap(3.0)
            .p(4.0)
            .size_full()
            .bg(t.background)
            .text_color(t.foreground),
        |b| {
            for kind in [Variant::DEFAULT, variant::OUTLINE] {
                b.div(tw().flex().gap(2.0), |b| {
                    for (on, label) in [(false, "Off"), (true, "On")] {
                        b.toggle((kind.0, on), label, on)
                            .variant(kind)
                            .on_change(|_: &mut (), _| {});
                    }
                });
            }
        },
    );
}

/// The toggle variants in `style` and `theme`.
fn toggle_variants_in(style: ShadcnStyle, name: &str, theme: egui::Theme) {
    snapshot_themed_in(
        style,
        name,
        Vec2::new(200.0, 120.0),
        ((), toggle_variants, common::base_text_styled(theme, style)),
        None,
        (theme, |_, _| {}),
    );
}

#[test]
fn toggle_variants_light() {
    toggle_variants_in(
        ShadcnStyle::Vega,
        "toggle_variants_light",
        egui::Theme::Light,
    );
}

#[test]
fn toggle_variants_dark() {
    toggle_variants_in(ShadcnStyle::Vega, "toggle_variants_dark", egui::Theme::Dark);
}

fn signup_snapshot(name: &str, size: Vec2, state: signup_form::State) {
    snapshot_themed(
        name,
        size,
        (
            state,
            signup_form::view,
            TextStyle::new(layouts::BODY, Color32::BLACK),
        ),
        None,
        (egui::Theme::Light, signup_form::prepare),
    );
}

fn light_snapshot<A>(name: &str, size: Vec2, app: A, view: support::View<A>) {
    snapshot_app(
        name,
        size,
        app,
        TextStyle::new(layouts::BODY, Color32::BLACK),
        view,
        None,
    );
}

/// The demos laid out horizontally, items at their natural size.
#[test]
fn flex_demos_horizontal() {
    light_snapshot(
        "flex_demos_horizontal",
        Vec2::new(1280.0, 700.0),
        flex_demos::State::default(),
        flex_demos::view,
    );
}

/// The demos laid out vertically, with every item growing and the content of
/// the stretched items at the bottom right.
#[test]
fn flex_demos_vertical_grow() {
    light_snapshot(
        "flex_demos_vertical_grow",
        Vec2::new(1280.0, 900.0),
        flex_demos::State {
            direction: flex_demos::Direction::Vertical,
            grow: true,
            anchor: 8,
        },
        flex_demos::view,
    );
}

#[test]
fn flex_example() {
    light_snapshot(
        "flex_example",
        Vec2::new(900.0, 700.0),
        flex_example::State::default(),
        flex_example::view,
    );
}

#[test]
fn signup_form_empty() {
    signup_snapshot(
        "signup_form_empty",
        Vec2::new(640.0, 760.0),
        signup_form::State::default(),
    );
}

/// Submit pressed with a short name, a mismatched password and no consent:
/// every error shows.
#[test]
fn signup_form_rejected() {
    signup_snapshot(
        "signup_form_rejected",
        Vec2::new(640.0, 900.0),
        signup_form::State {
            fields: signup_form::Fields {
                first_name: "A".into(),
                email: "ada@example".into(),
                password: "hunter2".into(),
                age: 17.0,
                ..Default::default()
            },
            progress: signup_form::Progress::Rejected,
        },
    );
}

/// The shadow half of `known_gaps` (#12): CSS's layered negative-spread
/// shadows above, `shadow(..)` clamped below. The weights half depends on the
/// fonts installed on the machine, so it has no golden.
#[test]
fn known_gaps_shadows() {
    known_gaps_in("known_gaps_shadows", egui::Theme::Light);
}

/// The shadow stage stays light, so the comparison still reads.
#[test]
fn known_gaps_shadows_dark() {
    known_gaps_in("known_gaps_shadows_dark", egui::Theme::Dark);
}

fn known_gaps_in(name: &str, theme: egui::Theme) {
    snapshot_themed(
        name,
        Vec2::new(1100.0, 560.0),
        (
            (),
            |b, _| known_gaps::shadows(b),
            known_gaps::base_text(theme),
        ),
        None,
        (theme, |_, _| {}),
    );
}

fn kaolin_window(
    b: &mut Builder<'_, '_, kaolin_gallery::Gallery>,
    gallery: &kaolin_gallery::Gallery,
) {
    kaolin_gallery::window(b, gallery.selected, ImageSource::Uri("bytes://logo".into()));
}

/// The gallery's sidebar and stage, with Directions selected.
#[test]
fn kaolin_gallery_light() {
    kaolin_gallery_in("kaolin_gallery_light", egui::Theme::Light);
}

#[test]
fn kaolin_gallery_dark() {
    kaolin_gallery_in("kaolin_gallery_dark", egui::Theme::Dark);
}

fn kaolin_gallery_in(name: &str, theme: egui::Theme) {
    snapshot_themed(
        name,
        Vec2::new(900.0, 560.0),
        (
            kaolin_gallery::Gallery { selected: 1 },
            kaolin_window,
            TextStyle::new(
                layouts::BODY,
                Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
            ),
        ),
        None,
        (theme, |_, _| {}),
    );
}

/// The controls gallery's sections, light and dark, in a style.
macro_rules! styled_sections {
    ($style:ident: $($light:ident, $dark:ident: $section:ident;)*) => {$(
        #[test]
        fn $light() {
            owned_section_in(ShadcnStyle::$style, stringify!($light), controls_gallery::Section::$section, egui::Theme::Light, |_| {});
        }

        #[test]
        fn $dark() {
            owned_section_in(ShadcnStyle::$style, stringify!($dark), controls_gallery::Section::$section, egui::Theme::Dark, |_| {});
        }
    )*};
}

/// The form example in `style`.
fn form_styled(style: ShadcnStyle, name: &str, theme: egui::Theme) {
    let state = form::State {
        name: "Ada Lovelace".into(),
        push_alerts: true,
        language: 1,
        theme: form::Theme::Dark,
        marks: vec![form::Mark::Bold, form::Mark::Underline],
        accent: form::SWATCHES[4],
        ..Default::default()
    };
    snapshot_themed_in(
        style,
        name,
        Vec2::new(760.0, 900.0),
        (state, form::view, common::base_text_styled(theme, style)),
        None,
        (theme, form::prepare),
    );
}

/// The chat shell in `style`.
fn chat_shell_styled(style: ShadcnStyle, name: &str, theme: egui::Theme) {
    let base = chat_shell::theme::Theme::new(theme).base_text();
    snapshot_themed_in(
        style,
        name,
        Vec2::new(1200.0, 760.0),
        (
            chat_shell::state::App::default(),
            chat_shell::view::view,
            base,
        ),
        None,
        (theme, chat_shell::view::prepare),
    );
}

/// shadcn's Lyra: square, compact, `text-xs`, a 1 pt ring. The same layouts
/// as the Vega goldens, switched with no code change.
mod lyra {
    use super::*;

    styled_sections! { Lyra:
        controls_gallery_lyra_buttons_light, controls_gallery_lyra_buttons_dark: Buttons;
        controls_gallery_lyra_choices_light, controls_gallery_lyra_choices_dark: Choices;
        controls_gallery_lyra_values_light, controls_gallery_lyra_values_dark: Values;
        controls_gallery_lyra_labels_light, controls_gallery_lyra_labels_dark: Labels;
        controls_gallery_lyra_button_groups_light, controls_gallery_lyra_button_groups_dark: ButtonGroups;
        controls_gallery_lyra_sidebars_light, controls_gallery_lyra_sidebars_dark: Sidebars;
        controls_gallery_lyra_sidebars_collapsed_light, controls_gallery_lyra_sidebars_collapsed_dark: SidebarsCollapsed;
    }

    /// The text edits of the cells section, whose computed and drawn rects
    /// must agree under Lyra.
    #[test]
    fn controls_gallery_lyra_cells() {
        gallery_styled(
            ShadcnStyle::Lyra,
            "controls_gallery_lyra_cells",
            200.0,
            egui::Theme::Light,
        );
    }

    #[test]
    fn controls_gallery_lyra_cells_dark() {
        gallery_styled(
            ShadcnStyle::Lyra,
            "controls_gallery_lyra_cells_dark",
            200.0,
            egui::Theme::Dark,
        );
    }

    #[test]
    fn form_lyra() {
        form_styled(ShadcnStyle::Lyra, "form_lyra", egui::Theme::Light);
    }

    #[test]
    fn form_lyra_dark() {
        form_styled(ShadcnStyle::Lyra, "form_lyra_dark", egui::Theme::Dark);
    }

    #[test]
    fn toggle_variants_lyra_light() {
        toggle_variants_in(
            ShadcnStyle::Lyra,
            "toggle_variants_lyra_light",
            egui::Theme::Light,
        );
    }

    #[test]
    fn toggle_variants_lyra_dark() {
        toggle_variants_in(
            ShadcnStyle::Lyra,
            "toggle_variants_lyra_dark",
            egui::Theme::Dark,
        );
    }

    #[test]
    fn chat_shell_lyra_light() {
        chat_shell_styled(
            ShadcnStyle::Lyra,
            "chat_shell_lyra_light",
            egui::Theme::Light,
        );
    }

    #[test]
    fn chat_shell_lyra_dark() {
        chat_shell_styled(ShadcnStyle::Lyra, "chat_shell_lyra_dark", egui::Theme::Dark);
    }
}

/// shadcn's Nova: Vega's text with `h-8` controls, less padding, flat
/// controls and `rounded-lg` corners. The same layouts as the Vega goldens,
/// switched with no code change.
mod nova {
    use super::*;

    styled_sections! { Nova:
        controls_gallery_nova_buttons_light, controls_gallery_nova_buttons_dark: Buttons;
        controls_gallery_nova_choices_light, controls_gallery_nova_choices_dark: Choices;
        controls_gallery_nova_values_light, controls_gallery_nova_values_dark: Values;
        controls_gallery_nova_labels_light, controls_gallery_nova_labels_dark: Labels;
        controls_gallery_nova_button_groups_light, controls_gallery_nova_button_groups_dark: ButtonGroups;
        controls_gallery_nova_sidebars_light, controls_gallery_nova_sidebars_dark: Sidebars;
        controls_gallery_nova_sidebars_collapsed_light, controls_gallery_nova_sidebars_collapsed_dark: SidebarsCollapsed;
    }

    /// The text edits of the cells section, whose computed and drawn rects
    /// must agree under Nova.
    #[test]
    fn controls_gallery_nova_cells() {
        gallery_styled(
            ShadcnStyle::Nova,
            "controls_gallery_nova_cells",
            200.0,
            egui::Theme::Light,
        );
    }

    #[test]
    fn controls_gallery_nova_cells_dark() {
        gallery_styled(
            ShadcnStyle::Nova,
            "controls_gallery_nova_cells_dark",
            200.0,
            egui::Theme::Dark,
        );
    }

    #[test]
    fn form_nova() {
        form_styled(ShadcnStyle::Nova, "form_nova", egui::Theme::Light);
    }

    #[test]
    fn form_nova_dark() {
        form_styled(ShadcnStyle::Nova, "form_nova_dark", egui::Theme::Dark);
    }

    #[test]
    fn toggle_variants_nova_light() {
        toggle_variants_in(
            ShadcnStyle::Nova,
            "toggle_variants_nova_light",
            egui::Theme::Light,
        );
    }

    #[test]
    fn toggle_variants_nova_dark() {
        toggle_variants_in(
            ShadcnStyle::Nova,
            "toggle_variants_nova_dark",
            egui::Theme::Dark,
        );
    }

    #[test]
    fn chat_shell_nova_light() {
        chat_shell_styled(
            ShadcnStyle::Nova,
            "chat_shell_nova_light",
            egui::Theme::Light,
        );
    }

    #[test]
    fn chat_shell_nova_dark() {
        chat_shell_styled(ShadcnStyle::Nova, "chat_shell_nova_dark", egui::Theme::Dark);
    }

    fn menu_long_shortcut(b: &mut Builder<'_, '_, ()>, _: &()) {
        b.div_with_key("Page", tw().flex().items_start().p(4.0), |b| {
            b.dropdown_menu("menu", "File").items(|m| {
                m.item("new", "New").shortcut("Ctrl+N").on_click(|_| {});
                m.item("copy", "Save a Copy…")
                    .shortcut("Ctrl+Shift+S")
                    .on_click(|_| {});
            });
        });
    }

    /// The widest item, a long title with a long shortcut, sets the menu's
    /// width and keeps Nova's `gap-1.5`, shadcn's own (tight) gap.
    #[test]
    fn menu_long_shortcut_nova_light() {
        let (style, theme) = (ShadcnStyle::Nova, egui::Theme::Light);
        let mut h = themed_harness(
            style,
            Vec2::new(260.0, 160.0),
            (
                (),
                menu_long_shortcut,
                common::base_text_styled(theme, style),
            ),
            (theme, |_, _| {}),
        );
        support::click_node(&mut h, r#"/"Page"/"menu""#);
        h.run_steps(20);
        let texts = |item: &str| -> Vec<egui::Rect> {
            let prefix = format!(r#"/"Page"/"menu"/"{item}"/"#);
            let mut rects: Vec<egui::Rect> = support::nodes(&h)
                .into_iter()
                .filter(|(path, _)| path.starts_with(&prefix))
                .map(|(_, rect)| rect)
                .collect();
            rects.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
            rects
        };
        let (new, copy) = (texts("new"), texts("copy"));
        let [title, keys] = copy.as_slice() else {
            panic!("precondition: a title and a shortcut: {copy:?}");
        };
        assert!(
            title.width() > new[0].width() && keys.width() > new[1].width(),
            "precondition: the long title and shortcut are the widest"
        );
        assert!(
            (keys.min.x - title.max.x - 6.0).abs() < 0.01,
            "gap-1.5 between them"
        );
        h.snapshot("menu_long_shortcut_nova_light");
    }
}

/// shadcn's Maia: "rounded, with generous spacing": `h-9` controls on
/// `bg-input/30` fills, flat controls and `rounded-4xl` corners at every
/// size. The same layouts as the Vega goldens, switched with no code change.
mod maia {
    use super::*;

    styled_sections! { Maia:
        controls_gallery_maia_buttons_light, controls_gallery_maia_buttons_dark: Buttons;
        controls_gallery_maia_choices_light, controls_gallery_maia_choices_dark: Choices;
        controls_gallery_maia_values_light, controls_gallery_maia_values_dark: Values;
        controls_gallery_maia_labels_light, controls_gallery_maia_labels_dark: Labels;
        controls_gallery_maia_button_groups_light, controls_gallery_maia_button_groups_dark: ButtonGroups;
        controls_gallery_maia_sidebars_light, controls_gallery_maia_sidebars_dark: Sidebars;
        controls_gallery_maia_sidebars_collapsed_light, controls_gallery_maia_sidebars_collapsed_dark: SidebarsCollapsed;
    }

    /// The text edits of the cells section, whose computed and drawn rects
    /// must agree under Maia.
    #[test]
    fn controls_gallery_maia_cells() {
        gallery_styled(
            ShadcnStyle::Maia,
            "controls_gallery_maia_cells",
            200.0,
            egui::Theme::Light,
        );
    }

    #[test]
    fn controls_gallery_maia_cells_dark() {
        gallery_styled(
            ShadcnStyle::Maia,
            "controls_gallery_maia_cells_dark",
            200.0,
            egui::Theme::Dark,
        );
    }

    #[test]
    fn form_maia() {
        form_styled(ShadcnStyle::Maia, "form_maia", egui::Theme::Light);
    }

    #[test]
    fn form_maia_dark() {
        form_styled(ShadcnStyle::Maia, "form_maia_dark", egui::Theme::Dark);
    }

    #[test]
    fn toggle_variants_maia_light() {
        toggle_variants_in(
            ShadcnStyle::Maia,
            "toggle_variants_maia_light",
            egui::Theme::Light,
        );
    }

    #[test]
    fn toggle_variants_maia_dark() {
        toggle_variants_in(
            ShadcnStyle::Maia,
            "toggle_variants_maia_dark",
            egui::Theme::Dark,
        );
    }

    #[test]
    fn chat_shell_maia_light() {
        chat_shell_styled(
            ShadcnStyle::Maia,
            "chat_shell_maia_light",
            egui::Theme::Light,
        );
    }

    #[test]
    fn chat_shell_maia_dark() {
        chat_shell_styled(ShadcnStyle::Maia, "chat_shell_maia_dark", egui::Theme::Dark);
    }
}

/// shadcn's Mira: "made for compact interfaces": `h-7` controls with
/// `text-xs/relaxed` on `bg-input/20` fills, flat controls and `rounded-md`
/// corners. The same layouts as the Vega goldens, switched with no code change.
mod mira {
    use super::*;

    styled_sections! { Mira:
        controls_gallery_mira_buttons_light, controls_gallery_mira_buttons_dark: Buttons;
        controls_gallery_mira_choices_light, controls_gallery_mira_choices_dark: Choices;
        controls_gallery_mira_values_light, controls_gallery_mira_values_dark: Values;
        controls_gallery_mira_labels_light, controls_gallery_mira_labels_dark: Labels;
        controls_gallery_mira_button_groups_light, controls_gallery_mira_button_groups_dark: ButtonGroups;
        controls_gallery_mira_sidebars_light, controls_gallery_mira_sidebars_dark: Sidebars;
        controls_gallery_mira_sidebars_collapsed_light, controls_gallery_mira_sidebars_collapsed_dark: SidebarsCollapsed;
    }

    /// The text edits of the cells section, whose computed and drawn rects
    /// must agree under Mira.
    #[test]
    fn controls_gallery_mira_cells() {
        gallery_styled(
            ShadcnStyle::Mira,
            "controls_gallery_mira_cells",
            200.0,
            egui::Theme::Light,
        );
    }

    #[test]
    fn controls_gallery_mira_cells_dark() {
        gallery_styled(
            ShadcnStyle::Mira,
            "controls_gallery_mira_cells_dark",
            200.0,
            egui::Theme::Dark,
        );
    }

    #[test]
    fn form_mira() {
        form_styled(ShadcnStyle::Mira, "form_mira", egui::Theme::Light);
    }

    #[test]
    fn form_mira_dark() {
        form_styled(ShadcnStyle::Mira, "form_mira_dark", egui::Theme::Dark);
    }

    #[test]
    fn toggle_variants_mira_light() {
        toggle_variants_in(
            ShadcnStyle::Mira,
            "toggle_variants_mira_light",
            egui::Theme::Light,
        );
    }

    #[test]
    fn toggle_variants_mira_dark() {
        toggle_variants_in(
            ShadcnStyle::Mira,
            "toggle_variants_mira_dark",
            egui::Theme::Dark,
        );
    }

    #[test]
    fn chat_shell_mira_light() {
        chat_shell_styled(
            ShadcnStyle::Mira,
            "chat_shell_mira_light",
            egui::Theme::Light,
        );
    }

    #[test]
    fn chat_shell_mira_dark() {
        chat_shell_styled(ShadcnStyle::Mira, "chat_shell_mira_dark", egui::Theme::Dark);
    }
}

/// shadcn's Luma: "fluid, luminous, and soft": `h-9` controls on
/// `bg-input/50` fills, flat controls and `rounded-4xl` corners. The same layouts as the Vega goldens, switched with no code change.
mod luma {
    use super::*;

    styled_sections! { Luma:
        controls_gallery_luma_buttons_light, controls_gallery_luma_buttons_dark: Buttons;
        controls_gallery_luma_choices_light, controls_gallery_luma_choices_dark: Choices;
        controls_gallery_luma_values_light, controls_gallery_luma_values_dark: Values;
        controls_gallery_luma_labels_light, controls_gallery_luma_labels_dark: Labels;
        controls_gallery_luma_button_groups_light, controls_gallery_luma_button_groups_dark: ButtonGroups;
        controls_gallery_luma_sidebars_light, controls_gallery_luma_sidebars_dark: Sidebars;
        controls_gallery_luma_sidebars_collapsed_light, controls_gallery_luma_sidebars_collapsed_dark: SidebarsCollapsed;
    }

    /// The text edits of the cells section, whose computed and drawn rects
    /// must agree under Luma.
    #[test]
    fn controls_gallery_luma_cells() {
        gallery_styled(
            ShadcnStyle::Luma,
            "controls_gallery_luma_cells",
            200.0,
            egui::Theme::Light,
        );
    }

    #[test]
    fn controls_gallery_luma_cells_dark() {
        gallery_styled(
            ShadcnStyle::Luma,
            "controls_gallery_luma_cells_dark",
            200.0,
            egui::Theme::Dark,
        );
    }

    #[test]
    fn form_luma() {
        form_styled(ShadcnStyle::Luma, "form_luma", egui::Theme::Light);
    }

    #[test]
    fn form_luma_dark() {
        form_styled(ShadcnStyle::Luma, "form_luma_dark", egui::Theme::Dark);
    }

    #[test]
    fn toggle_variants_luma_light() {
        toggle_variants_in(
            ShadcnStyle::Luma,
            "toggle_variants_luma_light",
            egui::Theme::Light,
        );
    }

    #[test]
    fn toggle_variants_luma_dark() {
        toggle_variants_in(
            ShadcnStyle::Luma,
            "toggle_variants_luma_dark",
            egui::Theme::Dark,
        );
    }

    #[test]
    fn chat_shell_luma_light() {
        chat_shell_styled(
            ShadcnStyle::Luma,
            "chat_shell_luma_light",
            egui::Theme::Light,
        );
    }

    #[test]
    fn chat_shell_luma_dark() {
        chat_shell_styled(ShadcnStyle::Luma, "chat_shell_luma_dark", egui::Theme::Dark);
    }
}

/// shadcn's Sera: "editorial and typographic": `h-10` controls with
/// `uppercase` wide-tracked `text-xs font-semibold` labels, underlined fields,
/// flat controls and `rounded-none` corners. The same layouts as the Vega
/// goldens, switched with no code change.
mod sera {
    use super::*;

    styled_sections! { Sera:
        controls_gallery_sera_buttons_light, controls_gallery_sera_buttons_dark: Buttons;
        controls_gallery_sera_choices_light, controls_gallery_sera_choices_dark: Choices;
        controls_gallery_sera_values_light, controls_gallery_sera_values_dark: Values;
        controls_gallery_sera_labels_light, controls_gallery_sera_labels_dark: Labels;
        controls_gallery_sera_button_groups_light, controls_gallery_sera_button_groups_dark: ButtonGroups;
        controls_gallery_sera_sidebars_light, controls_gallery_sera_sidebars_dark: Sidebars;
        controls_gallery_sera_sidebars_collapsed_light, controls_gallery_sera_sidebars_collapsed_dark: SidebarsCollapsed;
    }

    /// The text edits of the cells section, whose computed and drawn rects
    /// must agree under Sera.
    #[test]
    fn controls_gallery_sera_cells() {
        gallery_styled(
            ShadcnStyle::Sera,
            "controls_gallery_sera_cells",
            200.0,
            egui::Theme::Light,
        );
    }

    #[test]
    fn controls_gallery_sera_cells_dark() {
        gallery_styled(
            ShadcnStyle::Sera,
            "controls_gallery_sera_cells_dark",
            200.0,
            egui::Theme::Dark,
        );
    }

    #[test]
    fn form_sera() {
        form_styled(ShadcnStyle::Sera, "form_sera", egui::Theme::Light);
    }

    #[test]
    fn form_sera_dark() {
        form_styled(ShadcnStyle::Sera, "form_sera_dark", egui::Theme::Dark);
    }

    #[test]
    fn toggle_variants_sera_light() {
        toggle_variants_in(
            ShadcnStyle::Sera,
            "toggle_variants_sera_light",
            egui::Theme::Light,
        );
    }

    #[test]
    fn toggle_variants_sera_dark() {
        toggle_variants_in(
            ShadcnStyle::Sera,
            "toggle_variants_sera_dark",
            egui::Theme::Dark,
        );
    }

    #[test]
    fn chat_shell_sera_light() {
        chat_shell_styled(
            ShadcnStyle::Sera,
            "chat_shell_sera_light",
            egui::Theme::Light,
        );
    }

    #[test]
    fn chat_shell_sera_dark() {
        chat_shell_styled(ShadcnStyle::Sera, "chat_shell_sera_dark", egui::Theme::Dark);
    }
}

/// shadcn's Rhea: "like Luma but compact": `h-8` controls on `bg-input/50`
/// fills, flat controls and `rounded-2xl` corners at every size. The same
/// layouts as the Vega goldens, switched with no code change.
mod rhea {
    use super::*;

    styled_sections! { Rhea:
        controls_gallery_rhea_buttons_light, controls_gallery_rhea_buttons_dark: Buttons;
        controls_gallery_rhea_choices_light, controls_gallery_rhea_choices_dark: Choices;
        controls_gallery_rhea_values_light, controls_gallery_rhea_values_dark: Values;
        controls_gallery_rhea_labels_light, controls_gallery_rhea_labels_dark: Labels;
        controls_gallery_rhea_button_groups_light, controls_gallery_rhea_button_groups_dark: ButtonGroups;
        controls_gallery_rhea_sidebars_light, controls_gallery_rhea_sidebars_dark: Sidebars;
        controls_gallery_rhea_sidebars_collapsed_light, controls_gallery_rhea_sidebars_collapsed_dark: SidebarsCollapsed;
    }

    /// The text edits of the cells section, whose computed and drawn rects
    /// must agree under Rhea.
    #[test]
    fn controls_gallery_rhea_cells() {
        gallery_styled(
            ShadcnStyle::Rhea,
            "controls_gallery_rhea_cells",
            200.0,
            egui::Theme::Light,
        );
    }

    #[test]
    fn controls_gallery_rhea_cells_dark() {
        gallery_styled(
            ShadcnStyle::Rhea,
            "controls_gallery_rhea_cells_dark",
            200.0,
            egui::Theme::Dark,
        );
    }

    #[test]
    fn form_rhea() {
        form_styled(ShadcnStyle::Rhea, "form_rhea", egui::Theme::Light);
    }

    #[test]
    fn form_rhea_dark() {
        form_styled(ShadcnStyle::Rhea, "form_rhea_dark", egui::Theme::Dark);
    }

    #[test]
    fn toggle_variants_rhea_light() {
        toggle_variants_in(
            ShadcnStyle::Rhea,
            "toggle_variants_rhea_light",
            egui::Theme::Light,
        );
    }

    #[test]
    fn toggle_variants_rhea_dark() {
        toggle_variants_in(
            ShadcnStyle::Rhea,
            "toggle_variants_rhea_dark",
            egui::Theme::Dark,
        );
    }

    #[test]
    fn chat_shell_rhea_light() {
        chat_shell_styled(
            ShadcnStyle::Rhea,
            "chat_shell_rhea_light",
            egui::Theme::Light,
        );
    }

    #[test]
    fn chat_shell_rhea_dark() {
        chat_shell_styled(ShadcnStyle::Rhea, "chat_shell_rhea_dark", egui::Theme::Dark);
    }
}

/// The telemetry gallery at rest, three columns, at a fixed time so the
/// traces are the same every run.
#[test]
fn dnd_gallery_light() {
    dnd_gallery_in("dnd_gallery_light", egui::Theme::Light);
}

#[test]
fn dnd_gallery_dark() {
    dnd_gallery_in("dnd_gallery_dark", egui::Theme::Dark);
}

fn dnd_gallery_in(name: &str, theme: egui::Theme) {
    report_renderer();
    let mut harness = support::frame_harness(
        Vec2::new(520.0, 400.0),
        common::base_text(theme),
        dnd_gallery::State::default(),
        |ui, app, layout| {
            dnd_gallery::frame(ui, app, layout);
        },
    );
    harness.ctx.set_theme(theme);
    harness.run_steps(6);
    harness.snapshot(name);
}

/// A `with_drag_chip` chip being dragged over the gallery, at 2x.
#[test]
fn dnd_gallery_drag_chip_light() {
    dnd_gallery_chip_in("dnd_gallery_drag_chip_light", egui::Theme::Light);
}

#[test]
fn dnd_gallery_drag_chip_dark() {
    dnd_gallery_chip_in("dnd_gallery_drag_chip_dark", egui::Theme::Dark);
}

fn dnd_gallery_chip_in(name: &str, theme: egui::Theme) {
    report_renderer();
    let mut state = dnd_gallery::State::default();
    state.image = dnd_gallery::Image::Chip;
    let mut harness = support::frame_harness_scaled(
        Vec2::new(520.0, 440.0),
        2.0,
        common::base_text(theme),
        state,
        |ui, app, layout| {
            dnd_gallery::window(
                ui,
                app,
                layout,
                &mut LayoutState::new(&eggshell_ui::SharedLook::new(support::shadcn())),
            );
        },
    );
    harness.ctx.set_theme(theme);
    harness.run_steps(6);
    let ctx = harness.ctx.clone();
    let panel = |key: u32| {
        support::layout_rect(
            &ctx,
            &format!("{}/PanelKey({key})/\"face\"", dnd_gallery::GRID),
        )
    };
    let from = panel(0).center();
    harness.hover_at(from);
    harness.run_steps(3);
    harness.drag_at(from);
    harness.step();
    harness.hover_at(from + egui::vec2(0.0, 8.0));
    harness.step();
    let over = panel(4).center();
    harness.hover_at(over);
    harness.run_steps(24);
    harness.snapshot(name);
}

/// The scroll example at rest: a vertical, a horizontal, a two-way and a
/// nested container.
#[test]
fn scroll_light() {
    scroll_in("scroll_light", egui::Theme::Light, false);
}

#[test]
fn scroll_dark() {
    scroll_in("scroll_dark", egui::Theme::Dark, false);
}

/// Every container of the scroll example scrolled, the nested ones both.
#[test]
fn scroll_scrolled_light() {
    scroll_in("scroll_scrolled_light", egui::Theme::Light, true);
}

fn scroll_in(name: &str, theme: egui::Theme, scrolled: bool) {
    report_renderer();
    let mut harness = support::harness_prepared(
        Vec2::new(1360.0, 640.0),
        common::base_text(theme),
        scroll_example::State::default(),
        scroll_example::view,
        |_, _| {},
    );
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(3);
    if scrolled {
        let id = |path: &str| support::id_of(&harness, path);
        let by =
            |path: &str, x, y| crate::support::shell(&harness).scroll_by(id(path), Vec2::new(x, y));
        by("/Vertical", 0.0, 330.0);
        by("/Horizontal", 260.0, 0.0);
        by("/Both", 150.0, 120.0);
        by("/Nested", 0.0, 90.0);
        by("/Nested/Carousel", 180.0, 0.0);
        by("/Nested/List", 0.0, 150.0);
        harness.run_steps(3);
    }
    harness.snapshot(name);
}

/// The long list: date headers and notes whose tags wrap, at the top and
/// scrolled a long way down, where every row above is still an estimate.
fn long_list_in(name: &str, theme: egui::Theme, scrolled: bool) {
    report_renderer();
    let mut harness = support::harness_prepared(
        Vec2::new(560.0, 640.0),
        common::base_text(theme),
        long_list::State::default(),
        long_list::view,
        |_, _| {},
    );
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(3);
    if scrolled {
        support::shell(&harness)
            .scroll_by(support::id_of(&harness, "/List"), Vec2::new(0.0, 200_000.0));
        harness.run_steps(4);
    }
    harness.snapshot(name);
}

#[test]
fn long_list_light() {
    long_list_in("long_list_light", egui::Theme::Light, false);
}

#[test]
fn long_list_dark() {
    long_list_in("long_list_dark", egui::Theme::Dark, false);
}

#[test]
fn long_list_scrolled_light() {
    long_list_in("long_list_scrolled_light", egui::Theme::Light, true);
}

/// An example ported onto `virtual_list`, at its start, in `theme`.
fn port_in<S: Default + 'static>(
    name: &str,
    size: Vec2,
    theme: egui::Theme,
    view: support::View<S>,
) {
    report_renderer();
    let mut harness = support::harness_prepared(
        size,
        common::base_text(theme),
        S::default(),
        view,
        |_, _| {},
    );
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(4);
    harness.snapshot(name);
}

#[test]
fn virtual_grid_light() {
    port_in(
        "virtual_grid_light",
        Vec2::new(480.0, 400.0),
        egui::Theme::Light,
        virtual_grid::view,
    );
}

#[test]
fn virtual_grid_dark() {
    port_in(
        "virtual_grid_dark",
        Vec2::new(480.0, 400.0),
        egui::Theme::Dark,
        virtual_grid::view,
    );
}

#[test]
fn virtual_list_example_light() {
    port_in(
        "virtual_list_example_light",
        Vec2::new(480.0, 400.0),
        egui::Theme::Light,
        virtual_list_example::view,
    );
}

#[test]
fn virtual_list_example_dark() {
    port_in(
        "virtual_list_example_dark",
        Vec2::new(480.0, 400.0),
        egui::Theme::Dark,
        virtual_list_example::view,
    );
}

#[test]
fn virtual_list_stable_id_light() {
    port_in(
        "virtual_list_stable_id_light",
        Vec2::new(560.0, 400.0),
        egui::Theme::Light,
        virtual_list_stable_id::view,
    );
}

#[test]
fn virtual_list_stable_id_dark() {
    port_in(
        "virtual_list_stable_id_dark",
        Vec2::new(560.0, 400.0),
        egui::Theme::Dark,
        virtual_list_stable_id::view,
    );
}

#[test]
fn stargazers_light() {
    port_in(
        "stargazers_light",
        Vec2::new(480.0, 400.0),
        egui::Theme::Light,
        stargazers::view,
    );
}

#[test]
fn stargazers_dark() {
    port_in(
        "stargazers_dark",
        Vec2::new(480.0, 400.0),
        egui::Theme::Dark,
        stargazers::view,
    );
}

#[test]
fn chat_light() {
    port_in(
        "chat_light",
        Vec2::new(560.0, 560.0),
        egui::Theme::Light,
        chat::view,
    );
}

#[test]
fn chat_dark() {
    port_in(
        "chat_dark",
        Vec2::new(560.0, 560.0),
        egui::Theme::Dark,
        chat::view,
    );
}

/// The overflow demo: visible, clip, hidden and scroll, twenty labels each.
#[test]
fn overflow_light() {
    light_snapshot(
        "overflow_light",
        Vec2::new(620.0, 360.0),
        overflow::State::default(),
        overflow::view,
    );
}

#[test]
fn flex_scroll_light() {
    light_snapshot(
        "flex_scroll_light",
        Vec2::new(900.0, 700.0),
        flex_scroll::flex_example::State::default(),
        flex_scroll::view,
    );
}

#[test]
fn image_gallery_light() {
    light_snapshot(
        "image_gallery_light",
        Vec2::new(900.0, 700.0),
        image_gallery::State::default(),
        image_gallery::view,
    );
}

#[test]
fn crate_ui_light() {
    light_snapshot(
        "crate_ui_light",
        Vec2::new(800.0, 700.0),
        crate_ui::State::default(),
        crate_ui::view,
    );
}

/// The dialog example's modals over its scrolling page: the dialog, a
/// confirmation opened from it, its role menu, and a sheet.
fn dialog_in(name: &str, theme: egui::Theme, state: dialog::State) {
    let state = dialog::State {
        name: "Pedro Duarte".to_owned(),
        ..state
    };
    snapshot_themed(
        name,
        SIZE,
        (
            state,
            dialog::view,
            TextStyle::new(
                layouts::BODY,
                Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
            ),
        ),
        Some(egui::pos2(2.0, 2.0)),
        (theme, |ctx, _| common::use_accent(ctx)),
    );
}

fn open_dialog() -> dialog::State {
    dialog::State {
        dialog: eggshell_ui::overlay::Shown::Open,
        ..dialog::State::default()
    }
}

#[test]
fn dialog_light() {
    dialog_in("dialog_light", egui::Theme::Light, open_dialog());
}

#[test]
fn dialog_dark() {
    dialog_in("dialog_dark", egui::Theme::Dark, open_dialog());
}

fn confirming() -> dialog::State {
    dialog::State {
        confirm: eggshell_ui::overlay::Shown::Open,
        ..open_dialog()
    }
}

#[test]
fn dialog_confirm_light() {
    dialog_in("dialog_confirm_light", egui::Theme::Light, confirming());
}

#[test]
fn dialog_confirm_dark() {
    dialog_in("dialog_confirm_dark", egui::Theme::Dark, confirming());
}

#[test]
fn dialog_role_menu_light() {
    let picking = dialog::State {
        picker: true,
        ..open_dialog()
    };
    dialog_in("dialog_role_menu_light", egui::Theme::Light, picking);
}

fn sheet() -> dialog::State {
    dialog::State {
        sheet: eggshell_ui::overlay::Shown::Open,
        ..dialog::State::default()
    }
}

#[test]
fn sheet_light() {
    dialog_in("sheet_light", egui::Theme::Light, sheet());
}

#[test]
fn sheet_dark() {
    dialog_in("sheet_dark", egui::Theme::Dark, sheet());
}

/// The menu example's dropdown, opened and driven through the real path.
fn menu_after(
    name: &str,
    theme: egui::Theme,
    act: impl FnOnce(&mut Harness<'static, support::Rig<menu::State>>),
) {
    report_renderer();
    let style = ShadcnStyle::Vega;
    let mut harness = support::harness_prepared(
        Vec2::new(420.0, 480.0),
        common::base_text_styled(theme, style),
        menu::State {
            grid: true,
            ..menu::State::default()
        },
        menu::view,
        |ctx, _| common::use_accent(ctx),
    );
    common::set_style(&harness.ctx, style);
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(12);
    act(&mut harness);
    harness.snapshot(name);
}

const TRIGGER: &str = "/Page/Top/PopoverButton";
const ACTIONS: &str = "/Page/Top/PopoverButton/<Menu>/<Box>";

/// Asserts that the node at `path` lies wholly inside the window, for a
/// golden that exists to show it.
fn assert_on_screen<A>(harness: &Harness<'static, support::Rig<A>>, path: &str) {
    let window = harness.ctx.content_rect();
    let rect = harness
        .state()
        .nodes
        .iter()
        .find(|(candidate, _)| candidate == path)
        .unwrap_or_else(|| panic!("no node {path}"))
        .1;
    assert!(
        window.contains_rect(rect),
        "{path} {rect:?} is cut off by the window {window:?}"
    );
}

/// The dropdown with its Arrange submenu open and the pointer on one of its
/// items: shortcuts, a disabled item, headings, a checked box, the chosen
/// radio, the chevron and the destructive item.
fn menu_open(name: &str, theme: egui::Theme) {
    menu_after(name, theme, |harness| {
        support::click_node(harness, "/Page/Top/PopoverButton");
        harness.run_steps(8);
        support::click_node(harness, &format!("{TRIGGER}/Item(Arrange)"));
        harness.run_steps(8);
        let front = format!("{TRIGGER}/Item(Arrange)/Item(Front)");
        support::hover_node(harness, &front);
        harness.run_steps(8);
        assert!(
            harness.state().nodes.iter().any(|(path, _)| *path == front),
            "the submenu is open"
        );
        assert_on_screen(harness, ACTIONS);
    });
}

#[test]
fn menu_open_light() {
    menu_open("menu_open_light", egui::Theme::Light);
}

#[test]
fn menu_open_dark() {
    menu_open("menu_open_dark", egui::Theme::Dark);
}

/// ```html
/// <div class="flex flex-col gap-2 p-4 text-xl">
///   <p class="font-normal">font-normal Settings</p> … one line per weight
/// </div>
/// ```
fn weights(b: &mut Builder<'_, '_, ()>, _: &()) {
    b.div(tw().flex().flex_col().gap(2.0).p(4.0), |b| {
        for (class, weight) in [
            ("font-normal", eggshell_ui::Weight::Normal),
            ("font-medium", eggshell_ui::Weight::Medium),
            ("font-semibold", eggshell_ui::Weight::SemiBold),
            ("font-bold", eggshell_ui::Weight::Bold),
        ] {
            b.text(
                tw().role(common::sized(20.0)).font_weight(weight),
                format!("{class} Settings and preferences"),
            );
        }
    });
}

/// The four weight classes in the shadcn preset's font (#13).
#[test]
fn font_weights_light() {
    report_renderer();
    let theme = egui::Theme::Light;
    let mut harness = support::harness(
        Vec2::new(460.0, 180.0),
        common::base_text(theme),
        (),
        weights,
    );
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(3);
    let bold = eggshell_ui::TextSpec {
        weight: eggshell_ui::Weight::Bold,
        ..common::sized(20.0)
    };
    assert_eq!(
        bold.font_id(&harness.ctx).family,
        egui::FontFamily::Name("Geist/700".into()),
        "precondition: the weights draw Geist's faces"
    );
    harness.snapshot("font_weights_light");
}

/// The destructive item under the pointer.
fn menu_destructive(name: &str, theme: egui::Theme) {
    menu_after(name, theme, |harness| {
        support::click_node(harness, "/Page/Top/PopoverButton");
        harness.run_steps(8);
        support::hover_node(harness, &format!("{TRIGGER}/Item(Delete)"));
        harness.run_steps(8);
        assert_on_screen(harness, &format!("{TRIGGER}/Item(Delete)"));
    });
}

#[test]
fn menu_destructive_light() {
    menu_destructive("menu_destructive_light", egui::Theme::Light);
}

#[test]
fn menu_destructive_dark() {
    menu_destructive("menu_destructive_dark", egui::Theme::Dark);
}

/// The menu example's hand-built list, a popover: it flips above its button,
/// is clamped to the room there and scrolls.
fn menu_list_open(name: &str, theme: egui::Theme) {
    menu_after(name, theme, |harness| {
        support::click_node(harness, "/Page/Bottom/ListButton");
        harness.run_steps(8);
        assert!(
            harness
                .state()
                .nodes
                .iter()
                .any(|(path, _)| path.contains("/List/Menu/Rows")),
            "the list is open"
        );
    });
}

#[test]
fn menu_list_open_light() {
    menu_list_open("menu_list_open_light", egui::Theme::Light);
}

#[test]
fn menu_list_open_dark() {
    menu_list_open("menu_list_open_dark", egui::Theme::Dark);
}

/// A button's tooltip after the pointer has rested on it: shadcn's inverted
/// box with its arrow.
fn tooltip_open(name: &str, theme: egui::Theme) {
    fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
        b.div(tw().flex().justify_center().p(4.0).pt(16.0), |b| {
            b.button("add", "Add to library")
                .tooltip("Add to library")
                .add();
        });
    }
    report_renderer();
    let style = ShadcnStyle::Vega;
    let mut harness = support::harness(
        Vec2::new(240.0, 120.0),
        common::base_text_styled(theme, style),
        (),
        view,
    );
    common::set_style(&harness.ctx, style);
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(8);
    support::hover_node(&mut harness, "/\"add\"");
    support::rest_for_tooltip(&mut harness);
    assert!(
        harness
            .state()
            .nodes
            .iter()
            .any(|(path, _)| path.contains("Tooltip(")),
        "the tooltip is open"
    );
    harness.snapshot(name);
}

#[test]
fn tooltip_open_light() {
    tooltip_open("tooltip_open_light", egui::Theme::Light);
}

#[test]
fn tooltip_open_dark() {
    tooltip_open("tooltip_open_dark", egui::Theme::Dark);
}

/// Frames of the dialog, the sheet and the menu entering and leaving, for
/// review (the motion is the user's choice): `cargo test --features
/// snapshots --test it motion_strips -- --ignored` with `EGGSHELL_MOTION_DIR`
/// naming where the PNGs go, and `VK_ICD_FILENAMES` the software renderer.
mod motion {
    use super::*;
    use eggshell_ui::overlay::Shown;

    fn out() -> std::path::PathBuf {
        let dir = std::env::var("EGGSHELL_MOTION_DIR")
            .expect("EGGSHELL_MOTION_DIR names the output directory");
        std::fs::create_dir_all(&dir).expect("the directory can be made");
        dir.into()
    }

    /// Five frames a quarter of `duration` apart, from 0% to 100%.
    fn frames<A>(harness: &mut Harness<'static, support::Rig<A>>, name: &str) {
        for quarter in 0..5 {
            harness.step();
            let image = harness.render().expect("renders");
            image
                .save(out().join(format!("{name}_{}.png", quarter * 25)))
                .expect("saves");
        }
    }

    fn dialog_harness(
        theme: egui::Theme,
        step_dt: f32,
        state: dialog::State,
    ) -> Harness<'static, support::Rig<dialog::State>> {
        let style = ShadcnStyle::Vega;
        let mut harness = support::harness_stepped(
            SIZE,
            step_dt,
            TextStyle::new(
                layouts::BODY,
                Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
            ),
            dialog::State {
                name: "Pedro Duarte".to_owned(),
                ..state
            },
            dialog::view,
        );
        common::set_style(&harness.ctx, style);
        harness.state_mut().page = support::Page::Themed;
        harness.state_mut().companion = support::Companion::Alone;
        harness.ctx.set_theme(theme);
        harness.run_steps(8);
        harness
    }

    fn modal_strips(
        kind: &str,
        open: fn(&mut dialog::State, eggshell_ui::overlay::Shown),
        enter: f32,
        exit: f32,
    ) {
        report_renderer();
        for (theme, label) in [(egui::Theme::Light, "light"), (egui::Theme::Dark, "dark")] {
            let mut harness = dialog_harness(theme, enter / 4.0, dialog::State::default());
            open(&mut harness.state_mut().app, Shown::Open);
            frames(&mut harness, &format!("{kind}_enter_{label}"));

            let mut harness = dialog_harness(theme, exit / 4.0, dialog::State::default());
            open(&mut harness.state_mut().app, Shown::Open);
            harness.run_steps(40);
            open(&mut harness.state_mut().app, Shown::Closed);
            frames(&mut harness, &format!("{kind}_exit_{label}"));
        }
    }

    #[test]
    #[ignore = "writes review images, see the module comment"]
    fn motion_strips_dialog() {
        modal_strips("dialog", |state, on| state.dialog = on, 0.2, 0.2);
    }

    #[test]
    #[ignore = "writes review images, see the module comment"]
    fn motion_strips_sheet() {
        modal_strips("sheet", |state, on| state.sheet = on, 0.5, 0.3);
    }

    fn menu_harness(theme: egui::Theme) -> Harness<'static, support::Rig<menu::State>> {
        let style = ShadcnStyle::Vega;
        let mut harness = support::harness_stepped(
            Vec2::new(420.0, 480.0),
            0.0375,
            common::base_text_styled(theme, style),
            menu::State {
                grid: true,
                ..menu::State::default()
            },
            menu::view,
        );
        common::set_style(&harness.ctx, style);
        harness.state_mut().page = support::Page::Themed;
        harness.state_mut().companion = support::Companion::Alone;
        harness.ctx.set_theme(theme);
        harness.run_steps(8);
        harness
    }

    #[test]
    #[ignore = "writes review images, see the module comment"]
    fn motion_strips_menu() {
        report_renderer();
        for (theme, label) in [(egui::Theme::Light, "light"), (egui::Theme::Dark, "dark")] {
            let mut harness = menu_harness(theme);
            let at = support::rect_of(&harness, "/Page/Top/PopoverButton").center();
            support::hover_over(&mut harness, at);
            harness.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            });
            harness.step();
            harness.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            });
            harness.step();
            frames(&mut harness, &format!("menu_enter_{label}"));
            harness.run_steps(12);
            harness.key_press(egui::Key::Escape);
            frames(&mut harness, &format!("menu_exit_{label}"));
        }
    }
}

/// The tooltip look candidates, for review (the look is the user's choice):
/// `cargo test --features snapshots --test it tooltip_candidates -- --ignored`
/// with `EGGSHELL_TOOLTIP_DIR` naming where the PNGs go, and
/// `VK_ICD_FILENAMES` the software renderer.
mod tooltip_candidates {
    use super::*;
    use eggshell_ui::Look;
    use eggshell_ui::overlay::Distance;

    fn out() -> std::path::PathBuf {
        let dir = std::env::var("EGGSHELL_TOOLTIP_DIR")
            .expect("EGGSHELL_TOOLTIP_DIR names the output directory");
        std::fs::create_dir_all(&dir).expect("the directory can be made");
        dir.into()
    }

    /// (a) shadcn's TooltipContent: inverted, with its arrow.
    fn inverted_with_arrow(_: &Tokens, _: &mut Look) {}

    /// (b) the same without the arrow.
    fn inverted_without_arrow(_: &Tokens, look: &mut Look) {
        let mut tooltip = look.tooltip.clone();
        tooltip.arrow = None;
        tooltip.gap = Distance::new(4.0);
        look.tooltip = tooltip;
    }

    /// (c) a popover: `bg-popover`, a border and `shadow-md`, no arrow.
    fn popover(tokens: &Tokens, look: &mut Look) {
        let (fill, border, text, shadow) = (
            tokens.popover,
            tokens.border,
            tokens.popover_foreground,
            tokens.shadow_md,
        );
        look.sheet
            .rule(eggshell_ui::owned::tooltip::Part::Content, move |t| {
                t.bg(fill)
                    .border(1.0)
                    .border_color(border)
                    .text_color(text)
                    .shadow(shadow)
            });
        let mut tooltip = look.tooltip.clone();
        tooltip.arrow = None;
        tooltip.gap = Distance::new(4.0);
        look.tooltip = tooltip;
    }

    fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
        b.div(tw().flex().justify_center().p(4.0).pt(16.0), |b| {
            b.button("add", "Add to library")
                .tooltip("Add to library")
                .add();
        });
    }

    fn render(name: &str, theme: egui::Theme, scale: f32, edit: fn(&Tokens, &mut Look)) {
        let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(theme);
        let mut harness = support::harness_at(
            Vec2::new(240.0, 120.0),
            scale,
            TextStyle::new(layouts::BODY, tokens.foreground),
            (),
            view,
        );
        harness
            .state_mut()
            .set_look(support::shadcn_with(|look| edit(&tokens, look)));
        harness.state_mut().page = support::Page::Themed;
        harness.state_mut().companion = support::Companion::Alone;
        harness.ctx.set_theme(theme);
        harness.run_steps(8);
        support::hover_node(&mut harness, "/\"add\"");
        support::rest_for_tooltip(&mut harness);
        let label = if theme == egui::Theme::Light {
            "light"
        } else {
            "dark"
        };
        let suffix = if scale > 1.0 { "@2x" } else { "" };
        harness
            .render()
            .expect("renders")
            .save(out().join(format!("{name}_{label}{suffix}.png")))
            .expect("saves");
    }

    #[test]
    #[ignore = "writes review images, see the module comment"]
    fn tooltip_candidates() {
        report_renderer();
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            for scale in [1.0, 2.0] {
                render("a_inverted_arrow", theme, scale, inverted_with_arrow);
                render("b_inverted_plain", theme, scale, inverted_without_arrow);
                render("c_popover", theme, scale, popover);
            }
        }
    }
}

/// A button's built tooltip, text and a key chip, open beside the page's
/// own key chip.
fn rich_tooltip_view(b: &mut Builder<'_, '_, ()>, _: &()) {
    b.div(
        tw().flex()
            .items_center()
            .justify_center()
            .gap(3.0)
            .p(4.0)
            .pt(16.0),
        |b| {
            b.button("save", "Save")
                .tooltip_with(|s| {
                    s.div(tw().flex().items_center().gap(2.0), |s| {
                        s.text(tw(), "Save");
                        s.kbd("Ctrl+S");
                    });
                })
                .add();
            b.kbd("Ctrl+S");
        },
    );
}

fn rich_tooltip_open(harness: &mut Harness<'static, support::Rig<()>>, theme: egui::Theme) {
    common::set_style(&harness.ctx, ShadcnStyle::Vega);
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(8);
    support::hover_node(harness, "/\"save\"");
    support::rest_for_tooltip(harness);
    assert!(
        harness
            .state()
            .nodes
            .iter()
            .any(|(path, _)| path.contains("Tooltip(")),
        "the tooltip is open"
    );
}

fn rich_tooltip_in(name: &str, theme: egui::Theme) {
    report_renderer();
    let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(theme);
    let mut harness = support::harness_prepared(
        Vec2::new(240.0, 120.0),
        TextStyle::new(layouts::BODY, tokens.foreground),
        (),
        rich_tooltip_view,
        |_, _| {},
    );
    rich_tooltip_open(&mut harness, theme);
    harness.snapshot(name);
}

#[test]
fn rich_tooltip_light() {
    rich_tooltip_in("rich_tooltip_light", egui::Theme::Light);
}

#[test]
fn rich_tooltip_dark() {
    rich_tooltip_in("rich_tooltip_dark", egui::Theme::Dark);
}

/// Candidate looks for a key chip on a tooltip, rendered for review:
/// `cargo test --features snapshots --test it kbd_candidates -- --ignored`
/// with `EGGSHELL_TOOLTIP_DIR` naming where the PNGs go, and
/// `VK_ICD_FILENAMES` the software renderer.
mod kbd_candidates {
    use super::*;
    use eggshell_ui::Look;
    use eggshell_ui::contract::Colors;

    fn out() -> std::path::PathBuf {
        let dir = std::env::var("EGGSHELL_TOOLTIP_DIR")
            .expect("EGGSHELL_TOOLTIP_DIR names the output directory");
        std::fs::create_dir_all(&dir).expect("the directory can be made");
        dir.into()
    }

    /// (a) shadcn's Kbd in a tooltip: `bg-background/20 text-background`,
    /// `/10` in the dark theme.
    fn tinted(_: &Tokens, _: &mut Look) {}

    /// (b) an outline: no fill, a 1 pt `background/40` border.
    fn outlined(tokens: &Tokens, look: &mut Look) {
        look.kbd.tooltip = Colors {
            fill: Color32::TRANSPARENT,
            border: tokens.background.gamma_multiply(0.4),
            text: tokens.background,
        };
        look.kbd.border_width = eggshell_ui::contract::Points::new(1.0);
    }

    /// (c) the page's chip as it is: `bg-muted text-muted-foreground`.
    fn muted(_: &Tokens, look: &mut Look) {
        look.kbd.tooltip = look.kbd.page;
    }

    fn render(name: &str, theme: egui::Theme, scale: f32, edit: fn(&Tokens, &mut Look)) {
        let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(theme);
        let mut harness = support::harness_at(
            Vec2::new(240.0, 120.0),
            scale,
            TextStyle::new(layouts::BODY, tokens.foreground),
            (),
            rich_tooltip_view,
        );
        harness
            .state_mut()
            .set_look(support::shadcn_with(|look| edit(&tokens, look)));
        rich_tooltip_open(&mut harness, theme);
        let label = if theme == egui::Theme::Light {
            "light"
        } else {
            "dark"
        };
        let suffix = if scale > 1.0 { "@2x" } else { "" };
        harness
            .render()
            .expect("renders")
            .save(out().join(format!("kbd_{name}_{label}{suffix}.png")))
            .expect("saves");
    }

    #[test]
    #[ignore = "writes review images, see the module comment"]
    fn kbd_candidates() {
        report_renderer();
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            for scale in [1.0, 2.0] {
                render("a_tinted", theme, scale, tinted);
                render("b_outlined", theme, scale, outlined);
                render("c_muted", theme, scale, muted);
            }
        }
    }
}

/// The slider thumb under the pointer while the keyboard focuses it: the
/// halo is the focus ring's, not the hover ring's.
fn slider_thumb_halo(style: ShadcnStyle, name: &str) {
    struct Volume(f64);
    let view: support::View<Volume> = |b, app| {
        b.div(
            tw().flex().items_center().w_full().h_px(32.0).px(16.0),
            |b| {
                b.slider("volume", app.0, 0.0..=100.0)
                    .named("Volume")
                    .on_change(|app: &mut Volume, v| app.0 = v);
            },
        );
    };
    report_renderer();
    let text = TextStyle::new(layouts::BODY, Color32::BLACK);
    let mut harness =
        support::harness_prepared(Vec2::new(220.0, 48.0), text, Volume(40.0), view, |_, _| {});
    common::set_style(&harness.ctx, style);
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(egui::Theme::Light);
    harness.run_steps(3);
    harness.key_press(egui::Key::Tab);
    harness.run_steps(3);
    let thumb = harness
        .state()
        .nodes
        .iter()
        .find(|(path, _)| path.ends_with("Thumb"))
        .map(|(_, rect)| rect.center())
        .expect("the slider's thumb");
    harness.hover_at(thumb);
    harness.run_steps(12);
    harness.snapshot(name);
}

#[test]
fn slider_thumb_halo_vega() {
    slider_thumb_halo(ShadcnStyle::Vega, "slider_thumb_halo_vega");
}

#[test]
fn slider_thumb_halo_lyra() {
    slider_thumb_halo(ShadcnStyle::Lyra, "slider_thumb_halo_lyra");
}

#[test]
fn slider_thumb_halo_nova() {
    slider_thumb_halo(ShadcnStyle::Nova, "slider_thumb_halo_nova");
}

#[test]
fn slider_thumb_halo_maia() {
    slider_thumb_halo(ShadcnStyle::Maia, "slider_thumb_halo_maia");
}

#[test]
fn slider_thumb_halo_mira() {
    slider_thumb_halo(ShadcnStyle::Mira, "slider_thumb_halo_mira");
}

#[test]
fn slider_thumb_halo_luma() {
    slider_thumb_halo(ShadcnStyle::Luma, "slider_thumb_halo_luma");
}

#[test]
fn slider_thumb_halo_sera() {
    slider_thumb_halo(ShadcnStyle::Sera, "slider_thumb_halo_sera");
}

#[test]
fn slider_thumb_halo_rhea() {
    slider_thumb_halo(ShadcnStyle::Rhea, "slider_thumb_halo_rhea");
}

/// Whether the swatch picker is drawn with its popover open.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Picker {
    Closed,
    Open,
}

/// The swatch picker example with Blue chosen, its popover opened from the
/// keyboard so focus is on the current colour.
fn swatch_picker_in(name: &str, theme: egui::Theme, picker: Picker) {
    report_renderer();
    let mut harness = support::harness_prepared(
        Vec2::new(320.0, 200.0),
        TextStyle::new(
            layouts::BODY,
            Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
        ),
        swatch_picker::State::with(swatch_picker::Choice::Color(8)),
        swatch_picker::view,
        |_, _| {},
    );
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(3);
    if picker == Picker::Open {
        harness.key_press(egui::Key::Tab);
        harness.run_steps(3);
        harness.key_press(egui::Key::Enter);
        harness.run_steps(20);
    }
    harness.snapshot(name);
}

#[test]
fn swatch_picker_closed_light() {
    swatch_picker_in(
        "swatch_picker_closed_light",
        egui::Theme::Light,
        Picker::Closed,
    );
}

#[test]
fn swatch_picker_open_light() {
    swatch_picker_in("swatch_picker_open_light", egui::Theme::Light, Picker::Open);
}

#[test]
fn swatch_picker_closed_dark() {
    swatch_picker_in(
        "swatch_picker_closed_dark",
        egui::Theme::Dark,
        Picker::Closed,
    );
}

#[test]
fn swatch_picker_open_dark() {
    swatch_picker_in("swatch_picker_open_dark", egui::Theme::Dark, Picker::Open);
}

/// The clipboard example before anything is pasted, on a fake clipboard.
fn clipboard_example_in(name: &str, theme: egui::Theme) {
    report_renderer();
    let mut harness = support::harness_prepared(
        Vec2::new(360.0, 140.0),
        TextStyle::new(
            layouts::BODY,
            Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
        ),
        clipboard_example::State::default(),
        clipboard_example::view,
        |_, _| {},
    );
    harness
        .state()
        .layout
        .set_clipboard(Some(std::sync::Arc::new(
            eggshell_ui::testing::FakeClipboard::default(),
        )));
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(3);
    harness.snapshot(name);
}

#[test]
fn clipboard_example_light() {
    clipboard_example_in("clipboard_example_light", egui::Theme::Light);
}

#[test]
fn clipboard_example_dark() {
    clipboard_example_in("clipboard_example_dark", egui::Theme::Dark);
}

/// Every owned control at the default, sm and xs sizes.
fn control_sizes_in(name: &str, theme: egui::Theme) {
    report_renderer();
    let mut harness = support::harness_prepared(
        Vec2::new(640.0, 520.0),
        TextStyle::new(
            layouts::BODY,
            Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
        ),
        (),
        control_sizes_example::view,
        |_, _| {},
    );
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(3);
    harness.snapshot(name);
}

#[test]
fn control_sizes_light() {
    control_sizes_in("control_sizes_light", egui::Theme::Light);
}

#[test]
fn control_sizes_dark() {
    control_sizes_in("control_sizes_dark", egui::Theme::Dark);
}

/// The standard vector icons and three controls, the menu open or shut.
fn icons_in(name: &str, theme: egui::Theme, open_menu: bool) {
    report_renderer();
    let mut harness = support::harness_prepared(
        Vec2::new(620.0, 360.0),
        TextStyle::new(
            layouts::BODY,
            Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
        ),
        (),
        icons_example::view,
        |_, _| {},
    );
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(3);
    if open_menu {
        support::click_node(&mut harness, r#"/"Page"/"context"/"menu""#);
        harness.run_steps(8);
    }
    harness.snapshot(name);
}

#[test]
fn icons_light() {
    icons_in("icons_light", egui::Theme::Light, false);
}

#[test]
fn icons_dark() {
    icons_in("icons_dark", egui::Theme::Dark, false);
}

#[test]
fn icons_menu_light() {
    icons_in("icons_menu_light", egui::Theme::Light, true);
}

#[test]
fn icons_menu_dark() {
    icons_in("icons_menu_dark", egui::Theme::Dark, true);
}

/// Text fields with icons at three sizes, the search field focused or not.
fn field_icons_in(name: &str, theme: egui::Theme, focused: bool) {
    report_renderer();
    let mut harness = support::harness_prepared(
        Vec2::new(320.0, 240.0),
        TextStyle::new(
            layouts::BODY,
            Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
        ),
        field_icons_example::State::default(),
        field_icons_example::view,
        |_, _| {},
    );
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(3);
    if focused {
        support::click_node(&mut harness, r#"/"Page"/"default"/"search"/Field"#);
        harness.run_steps(6);
    }
    harness.snapshot(name);
}

#[test]
fn field_icons_light() {
    field_icons_in("field_icons_light", egui::Theme::Light, false);
}

#[test]
fn field_icons_dark() {
    field_icons_in("field_icons_dark", egui::Theme::Dark, false);
}

#[test]
fn field_icons_focused_light() {
    field_icons_in("field_icons_focused_light", egui::Theme::Light, true);
}

#[test]
fn field_icons_focused_dark() {
    field_icons_in("field_icons_focused_dark", egui::Theme::Dark, true);
}

/// A slider's label and readout above the track, at three sizes.
fn slider_header_in(name: &str, theme: egui::Theme) {
    report_renderer();
    let mut harness = support::harness_prepared(
        Vec2::new(360.0, 260.0),
        TextStyle::new(
            layouts::BODY,
            Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
        ),
        slider_header_example::Levels::default(),
        slider_header_example::view,
        |_, _| {},
    );
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(3);
    harness.snapshot(name);
}

/// Form sections of labelled rows beside every control with a track (#370).
fn form_sections_in(name: &str, theme: egui::Theme) {
    report_renderer();
    let mut harness = support::harness_prepared(
        Vec2::new(460.0, 840.0),
        TextStyle::new(
            layouts::BODY,
            Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
        ),
        form_sections_example::Settings::default(),
        form_sections_example::view,
        |_, _| {},
    );
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(3);
    harness.snapshot(name);
}

#[test]
fn form_sections_light() {
    form_sections_in("form_sections_light", egui::Theme::Light);
}

#[test]
fn form_sections_dark() {
    form_sections_in("form_sections_dark", egui::Theme::Dark);
}

/// The table example: selectable invoices, the same grouped and striped,
/// and a key–value summary of row headers, a digit column and cut notes.
fn table_in(name: &str, theme: egui::Theme) {
    report_renderer();
    let mut harness = support::harness_prepared(
        Vec2::new(820.0, 1160.0),
        TextStyle::new(
            layouts::BODY,
            Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
        ),
        table_example::Invoices::default(),
        table_example::view,
        |_, _| {},
    );
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(3);
    harness.snapshot(name);
}

#[test]
fn table_example_light() {
    table_in("table_example_light", egui::Theme::Light);
}

#[test]
fn table_example_dark() {
    table_in("table_example_dark", egui::Theme::Dark);
}

#[test]
fn slider_header_light() {
    slider_header_in("slider_header_light", egui::Theme::Light);
}

#[test]
fn slider_header_dark() {
    slider_header_in("slider_header_dark", egui::Theme::Dark);
}

/// A virtual listbox with the highlight on its fourth row.
fn list_nav_in(name: &str, theme: egui::Theme) {
    report_renderer();
    let mut harness = support::harness_prepared(
        Vec2::new(300.0, 320.0),
        TextStyle::new(
            layouts::BODY,
            Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
        ),
        list_nav_example::State::default(),
        list_nav_example::view,
        |_, _| {},
    );
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(3);
    support::past_bar(&mut harness);
    harness.key_press(egui::Key::Tab);
    harness.run_steps(4);
    for _ in 0..4 {
        harness.key_press(egui::Key::ArrowDown);
        harness.run_steps(4);
    }
    harness.snapshot(name);
}

#[test]
fn list_nav_light() {
    list_nav_in("list_nav_light", egui::Theme::Light);
}

#[test]
fn list_nav_dark() {
    list_nav_in("list_nav_dark", egui::Theme::Dark);
}

/// The command palette example's combobox with its list open: the
/// combobox's parts, shadcn's under the preset.
fn combobox_open(name: &str, theme: egui::Theme) {
    report_renderer();
    let style = ShadcnStyle::Vega;
    let mut harness = support::harness(
        Vec2::new(800.0, 700.0),
        common::base_text_styled(theme, style),
        command_palette::State::default(),
        command_palette::view,
    );
    common::set_style(&harness.ctx, style);
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(12);
    let chevron = harness
        .state()
        .nodes
        .iter()
        .map(|(path, _)| path.clone())
        .find(|path| path.ends_with("Chevron)"))
        .expect("the combobox's chevron");
    support::click_node(&mut harness, &chevron);
    harness.run_steps(20);
    let open = harness
        .state()
        .nodes
        .iter()
        .any(|(path, _)| path.contains("Popover") && path.contains("Results"));
    assert!(open, "the list is open");
    harness.snapshot(name);
}

#[test]
fn combobox_open_light() {
    combobox_open("combobox_open_light", egui::Theme::Light);
}

#[test]
fn combobox_open_dark() {
    combobox_open("combobox_open_dark", egui::Theme::Dark);
}

/// The command palette example's palette, open with its first command
/// current: the palette's parts, shadcn's under the preset.
fn palette_open(name: &str, theme: egui::Theme) {
    report_renderer();
    let style = ShadcnStyle::Vega;
    let mut harness = support::harness(
        Vec2::new(800.0, 700.0),
        common::base_text_styled(theme, style),
        command_palette::State::default(),
        command_palette::view,
    );
    common::set_style(&harness.ctx, style);
    harness.state_mut().page = support::Page::Themed;
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(theme);
    harness.run_steps(12);
    harness.state_mut().app.palette = true;
    harness.run_steps(20);
    let open = harness
        .state()
        .nodes
        .iter()
        .any(|(path, _)| path.starts_with("/Palette/") && path.ends_with("/Results"));
    assert!(open, "the palette is open");
    harness.snapshot(name);
}

#[test]
fn palette_open_light() {
    palette_open("palette_open_light", egui::Theme::Light);
}

#[test]
fn palette_open_dark() {
    palette_open("palette_open_dark", egui::Theme::Dark);
}

/// Goldens that show the generated sheets' child-influenced rules in effect
/// (`has-`, `group-`, `*:`, `**:`, `[&_svg]`), each with an assertion that
/// the rule drew. The inventory is in PHASE2-AUDIT.md.
mod child_rules {
    use super::*;
    use eggshell_ui::{Icon, icons};

    fn suffix(theme: egui::Theme) -> &'static str {
        match theme {
            egui::Theme::Light => "light",
            egui::Theme::Dark => "dark",
        }
    }

    fn harness<A>(
        size: Vec2,
        (app, view): (A, support::View<A>),
        theme: egui::Theme,
    ) -> Harness<'static, support::Rig<A>> {
        let base = TextStyle::new(
            layouts::BODY,
            Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
        );
        themed_harness(
            ShadcnStyle::Vega,
            size,
            (app, view, base),
            (theme, |_, _| {}),
        )
    }

    /// `**:data-[slot=accordion-trigger-icon]:text-muted-foreground size-4
    /// ml-auto`: the open section's chevron.
    fn accordion_open(theme: egui::Theme) {
        let state = accordion_example::State { open: Some(0) };
        let mut h = harness(
            Vec2::new(380.0, 280.0),
            (state, accordion_example::view),
            theme,
        );
        h.run_steps(12);
        let header = support::rect_of(&h, "/Page/Accordion/0/<Header>");
        let icon = support::rect_of(&h, "/Page/Accordion/0/<icon>");
        assert_eq!(icon.size(), Vec2::splat(16.0), "size-4");
        assert!(
            header.max.x - icon.max.x <= 1.0,
            "ml-auto: at the trigger's end"
        );
        assert_eq!(
            support::glyph_color(&h, icon),
            Shadcn::new(ShadcnStyle::Vega)
                .tokens(theme)
                .muted_foreground,
            "text-muted-foreground"
        );
        h.snapshot(format!("accordion_open_{}", suffix(theme)));
    }

    #[test]
    fn accordion_open_light() {
        accordion_open(egui::Theme::Light);
    }

    #[test]
    fn accordion_open_dark() {
        accordion_open(egui::Theme::Dark);
    }

    fn menu_with_icons(b: &mut Builder<'_, '_, ()>, _: &()) {
        b.div_with_key("Page", tw().p(4.0), |b| {
            b.dropdown_menu("menu", "Actions").items(|m| {
                m.item("search", "Search")
                    .icon(Icon::new(icons::SEARCH))
                    .on_click(|_| {});
                m.item("delete", "Delete")
                    .icon(Icon::new(icons::CLOSE))
                    .destructive()
                    .on_click(|_| {});
            });
        });
    }

    /// `data-[variant=destructive]:*:[svg]:text-destructive`: a destructive
    /// item's icon.
    fn menu_destructive_icon(theme: egui::Theme) {
        let mut h = harness(Vec2::new(260.0, 200.0), ((), menu_with_icons), theme);
        support::click_node(&mut h, r#"/"Page"/"menu""#);
        h.run_steps(8);
        let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(theme);
        let delete = support::rect_of(&h, r#"/"Page"/"menu"/"delete""#);
        let search = support::rect_of(&h, r#"/"Page"/"menu"/"search""#);
        assert_eq!(support::glyph_color(&h, delete), tokens.destructive);
        assert_ne!(support::glyph_color(&h, search), tokens.destructive);
        h.snapshot(format!("menu_destructive_icon_{}", suffix(theme)));
    }

    #[test]
    fn menu_destructive_icon_light() {
        menu_destructive_icon(egui::Theme::Light);
    }

    #[test]
    fn menu_destructive_icon_dark() {
        menu_destructive_icon(egui::Theme::Dark);
    }

    fn badges(b: &mut Builder<'_, '_, ()>, _: &()) {
        b.div_with_key("Page", tw().flex().gap(2.0).p(4.0), |b| {
            b.badge("plain", "Badge").add();
            b.badge("icon", "Search")
                .icon(Icon::new(icons::SEARCH))
                .add();
        });
    }

    /// `has-data-[icon=inline-start]:pl-1.5`, `[&>svg]:size-3!`: a badge with
    /// a leading icon.
    fn badge_icon(theme: egui::Theme) {
        let mut h = harness(Vec2::new(240.0, 60.0), ((), badges), theme);
        let plain = support::rect_of(&h, r#"/"Page"/"plain""#);
        let plain_text = support::rect_of(&h, r#"/"Page"/"plain"/<text>"#);
        let badge = support::rect_of(&h, r#"/"Page"/"icon""#);
        let icon = support::rect_of(&h, r#"/"Page"/"icon"/<icon>"#);
        assert_eq!(icon.size(), Vec2::splat(12.0), "size-3");
        assert_eq!(plain_text.min.x - plain.min.x, 9.0, "px-2 and the border");
        assert_eq!(icon.min.x - badge.min.x, 7.0, "pl-1.5 and the border");
        h.snapshot(format!("badge_icon_{}", suffix(theme)));
    }

    #[test]
    fn badge_icon_light() {
        badge_icon(egui::Theme::Light);
    }

    #[test]
    fn badge_icon_dark() {
        badge_icon(egui::Theme::Dark);
    }

    /// `has-[>[data-slot=field]]:has-[:focus-visible]:border-ring ring-3`: a
    /// choice card whose control has keyboard focus.
    fn choice_card_focused(theme: egui::Theme) {
        let mut h = harness(
            Vec2::new(420.0, 560.0),
            (choice_cards::State::default(), choice_cards::view),
            theme,
        );
        h.key_press(egui::Key::Tab);
        h.run_steps(8);
        let rings: Vec<_> = h
            .state()
            .nodes
            .iter()
            .filter(|(_, rect)| support::ring_at(&h, *rect).is_some())
            .map(|(path, _)| path.clone())
            .collect();
        assert_eq!(rings.len(), 1, "one node is ringed: {rings:?}");
        assert!(
            !rings[0].contains("Circle") && !rings[0].ends_with("/Box"),
            "the card is ringed, not the control in it: {rings:?}"
        );
        h.snapshot(format!("choice_card_focused_{}", suffix(theme)));
    }

    #[test]
    fn choice_card_focused_light() {
        choice_card_focused(egui::Theme::Light);
    }

    #[test]
    fn choice_card_focused_dark() {
        choice_card_focused(egui::Theme::Dark);
    }

    fn invalid_controls(b: &mut Builder<'_, '_, ()>, _: &()) {
        let error = Some("Required");
        b.div_with_key(
            "Page",
            tw().flex().flex_col().gap(3.0).p(4.0).w_px(260.0),
            |s| {
                s.text_field("name", "Ada")
                    .named("Name")
                    .invalid(error)
                    .on_change(|_, _| {});
                s.text_field("search", "")
                    .named("Search")
                    .placeholder("Search")
                    .leading(Icon::new(icons::SEARCH))
                    .invalid(error)
                    .on_change(|_, _| {});
                s.number_field("age", 17.0, 0.0..=150.0)
                    .named("Age")
                    .invalid(error)
                    .on_change(|_, _| {});
                s.select("role", 0, [(0, "Viewer"), (1, "Editor")])
                    .named("Role")
                    .invalid(error)
                    .on_change(|_, _| {});
                s.combobox("fruit", None::<u8>, [(0u8, "Apple".to_owned())])
                    .named("Fruit")
                    .placeholder("Pick a fruit")
                    .invalid(error)
                    .on_change(|_, _| {});
                s.checkbox("terms", "I agree", false)
                    .invalid(error)
                    .on_change(|_, _| {});
                s.radio_group("plan", 0, [(0, "Free"), (1, "Pro")])
                    .named("Plan")
                    .invalid(error)
                    .on_change(|_, _| {});
                s.switch("news", "Newsletter", false)
                    .invalid(error)
                    .on_change(|_, _| {});
            },
        );
    }

    /// Every control `.invalid`: its own `aria-invalid:` rules, and the
    /// input group's and the combobox's `has-[[aria-invalid=true]]`, which
    /// turn the box because its field is invalid. The number field is a field.
    fn invalid_controls_every_control(theme: egui::Theme) {
        let mut h = harness(Vec2::new(300.0, 460.0), ((), invalid_controls), theme);
        let destructive = Shadcn::new(ShadcnStyle::Vega).tokens(theme).destructive;
        let search = support::rect_of(&h, r#"/"Page"/"search""#);
        assert_eq!(
            support::box_at(&h, search).stroke.color,
            destructive,
            "the input group turns by its child"
        );
        // The number field is an input: `dark:aria-invalid:border-destructive/50`.
        let age = support::rect_of(&h, r#"/"Page"/"age""#);
        let field = match theme {
            egui::Theme::Light => destructive,
            egui::Theme::Dark => destructive.gamma_multiply(0.5),
        };
        assert_eq!(
            support::box_at(&h, age).stroke.color,
            field,
            "the number field"
        );
        let combobox = h
            .state()
            .nodes
            .iter()
            .find(|(path, _)| path.ends_with("\"fruit\")), Group)"))
            .map(|(_, rect)| *rect)
            .expect("the combobox's box");
        assert_eq!(support::box_at(&h, combobox).stroke.color, destructive);
        h.snapshot(format!("invalid_controls_{}", suffix(theme)));
    }

    #[test]
    fn invalid_controls_every_control_light() {
        invalid_controls_every_control(egui::Theme::Light);
    }

    #[test]
    fn invalid_controls_every_control_dark() {
        invalid_controls_every_control(egui::Theme::Dark);
    }
}

/// The alert (#372): its five looks and its shapes, in each style and theme.
mod alert {
    use super::*;
    use eggshell_ui::contract::Variant;
    use eggshell_ui::owned::alert::variant;

    const LOOKS: [(&str, Variant); 5] = [
        ("default", Variant::DEFAULT),
        ("destructive", variant::DESTRUCTIVE),
        ("info", variant::INFO),
        ("success", variant::SUCCESS),
        ("warning", variant::WARNING),
    ];

    fn name(what: &str, style: ShadcnStyle, theme: egui::Theme) -> String {
        let style = style.name().to_lowercase();
        let theme = match theme {
            egui::Theme::Light => "light",
            egui::Theme::Dark => "dark",
        };
        format!("alert_{what}_{style}_{theme}")
    }

    fn harness(
        style: ShadcnStyle,
        size: Vec2,
        view: support::View<()>,
        theme: egui::Theme,
    ) -> Harness<'static, support::Rig<()>> {
        let mut h = themed_harness(
            style,
            size,
            ((), view, common::base_text_styled(theme, style)),
            (theme, |_, _| {}),
        );
        h.run_steps(8);
        h
    }

    /// A row per look: the title alone, with a description, and with an
    /// action.
    fn looks_view(b: &mut Builder<'_, '_, ()>, _: &()) {
        b.div_with_key("Page", tw().flex().flex_col().gap(3.0).p(4.0), |b| {
            for (name, look) in LOOKS {
                b.div(tw().flex().items_start().gap(3.0), |b| {
                    let column = tw().w_px(300.0).shrink_0();
                    b.div(column.clone(), |b| {
                        b.alert((name, "title"))
                            .variant(look)
                            .title("Your changes have been saved.")
                            .add();
                    });
                    b.div(column.clone(), |b| {
                        b.alert((name, "described"))
                            .variant(look)
                            .title("Your changes have been saved.")
                            .description("An alert with a title and a description.")
                            .add();
                    });
                    b.div(column, |b| {
                        b.alert((name, "action"))
                            .variant(look)
                            .title("Input clipped on channel 2")
                            .description("Lower the gain, or re-arm.")
                            .action("Re-arm", |button| button.add())
                            .add();
                    });
                });
            }
        });
    }

    fn looks(style: ShadcnStyle, theme: egui::Theme) {
        let mut h = harness(style, Vec2::new(960.0, 460.0), looks_view, theme);
        let nodes = h.state().nodes.clone();
        let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(theme);
        let path = |look: &str, form: &str| format!(r#"/"Page"/("{look}", "{form}")"#);
        let alert = support::rect_of(&h, &path("destructive", "action"));
        let icon = support::rect_of(&h, &format!("{}/<icon>", path("destructive", "action")));
        let button = support::rect_of(
            &h,
            &format!("{}/\"action\"/\"button\"", path("destructive", "action")),
        );
        let side = if style == ShadcnStyle::Mira {
            14.0
        } else {
            16.0
        };
        assert_eq!(
            icon.size(),
            Vec2::splat(side),
            "size-4, size-3.5 in Mira (style-mira.css:50)"
        );
        assert_eq!(
            support::glyph_color(&h, icon),
            tokens.destructive,
            "text-current"
        );
        assert!(
            alert.contains_rect(button),
            "the action is inside the alert"
        );
        assert!(
            nodes
                .iter()
                .all(|(path, _)| !path.starts_with(r#"/"Page"/("default""#)
                    || !path.ends_with("<icon>")),
            "the default look has no icon"
        );
        let bottom = nodes
            .iter()
            .map(|(_, rect)| rect.bottom())
            .fold(0.0, f32::max);
        assert!(bottom < 460.0, "nothing is clipped: {bottom}");
        h.snapshot(name("looks", style, theme));
    }

    /// The banner across the window, then a cut title beside one that fits.
    fn shapes_view(b: &mut Builder<'_, '_, ()>, _: &()) {
        b.div_with_key(
            "Page",
            tw().flex().flex_col().gap(4.0).w_full().py(4.0),
            |b| {
                b.alert("banner")
                    .variant(variant::DESTRUCTIVE)
                    .title("Input clipped on channel 2: lower the gain, or re-arm.")
                    .action("Re-arm", |button| button.add())
                    .classes(tw().rounded_px(0.0).border_x(0.0))
                    .add();
                b.div(tw().flex().items_start().gap(4.0).px(4.0), |b| {
                    for (key, title) in [
                        (
                            "cut",
                            "Input clipped on channel 2: lower the gain, or re-arm.",
                        ),
                        ("fits", "Input clipped on channel 2"),
                    ] {
                        b.div(tw().w_px(300.0).shrink_0(), |b| {
                            b.alert(key)
                                .variant(variant::WARNING)
                                .title(title)
                                .truncate()
                                .add();
                        });
                    }
                });
            },
        );
    }

    fn shapes(style: ShadcnStyle, theme: egui::Theme) {
        let mut h = harness(style, Vec2::new(680.0, 160.0), shapes_view, theme);
        let page = support::rect_of(&h, r#"/"Page""#);
        let banner = support::rect_of(&h, r#"/"Page"/"banner""#);
        assert_eq!(
            banner.x_range(),
            page.x_range(),
            "the banner spans the page"
        );
        let elided: Vec<bool> = support::shapes(&h)
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::Text(text)
                    if text.galley.text().starts_with("Input clipped on channel 2") =>
                {
                    Some(text.galley.elided)
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            elided,
            [false, true, false],
            "the banner, the cut title, the one that fits"
        );
        h.snapshot(name("shapes", style, theme));
    }

    macro_rules! alert_goldens {
        ($($test:ident: $what:ident, $style:ident, $theme:ident;)*) => {$(
            #[test]
            fn $test() {
                $what(ShadcnStyle::$style, egui::Theme::$theme);
            }
        )*};
    }

    alert_goldens! {
        alert_looks_vega_light: looks, Vega, Light;
        alert_looks_vega_dark: looks, Vega, Dark;
        alert_looks_lyra_light: looks, Lyra, Light;
        alert_looks_lyra_dark: looks, Lyra, Dark;
        alert_looks_nova_light: looks, Nova, Light;
        alert_looks_nova_dark: looks, Nova, Dark;
        alert_looks_maia_light: looks, Maia, Light;
        alert_looks_maia_dark: looks, Maia, Dark;
        alert_looks_mira_light: looks, Mira, Light;
        alert_looks_mira_dark: looks, Mira, Dark;
        alert_looks_luma_light: looks, Luma, Light;
        alert_looks_luma_dark: looks, Luma, Dark;
        alert_looks_sera_light: looks, Sera, Light;
        alert_looks_sera_dark: looks, Sera, Dark;
        alert_looks_rhea_light: looks, Rhea, Light;
        alert_looks_rhea_dark: looks, Rhea, Dark;
        alert_shapes_vega_light: shapes, Vega, Light;
        alert_shapes_vega_dark: shapes, Vega, Dark;
        alert_shapes_lyra_light: shapes, Lyra, Light;
        alert_shapes_lyra_dark: shapes, Lyra, Dark;
        alert_shapes_nova_light: shapes, Nova, Light;
        alert_shapes_nova_dark: shapes, Nova, Dark;
        alert_shapes_maia_light: shapes, Maia, Light;
        alert_shapes_maia_dark: shapes, Maia, Dark;
        alert_shapes_mira_light: shapes, Mira, Light;
        alert_shapes_mira_dark: shapes, Mira, Dark;
        alert_shapes_luma_light: shapes, Luma, Light;
        alert_shapes_luma_dark: shapes, Luma, Dark;
        alert_shapes_sera_light: shapes, Sera, Light;
        alert_shapes_sera_dark: shapes, Sera, Dark;
        alert_shapes_rhea_light: shapes, Rhea, Light;
        alert_shapes_rhea_dark: shapes, Rhea, Dark;
    }
}

mod menubar {
    use super::menubar_example::State;
    use super::*;

    const FILE: &str = "/Page/Bar/File";
    const VIEW: &str = "/Page/Bar/View";

    fn name(what: &str, style: ShadcnStyle, theme: egui::Theme) -> String {
        let style = style.name().to_lowercase();
        let theme = match theme {
            egui::Theme::Light => "light",
            egui::Theme::Dark => "dark",
        };
        format!("menubar_{what}_{style}_{theme}")
    }

    fn menu(trigger: &str) -> String {
        format!("{trigger}/<Menu>/<Box>")
    }

    fn has(h: &Harness<'static, support::Rig<State>>, path: &str) -> bool {
        h.state()
            .nodes
            .iter()
            .any(|(candidate, _)| candidate == path)
    }

    fn harness(
        style: ShadcnStyle,
        theme: egui::Theme,
        state: State,
    ) -> Harness<'static, support::Rig<State>> {
        let mut h = themed_harness(
            style,
            Vec2::new(520.0, 300.0),
            (
                state,
                menubar_example::view,
                common::base_text_styled(theme, style),
            ),
            (theme, |_, _| {}),
        );
        h.run_steps(8);
        h
    }

    fn open(h: &mut Harness<'static, support::Rig<State>>, path: &str) {
        support::click_node(h, path);
        h.run_steps(20);
    }

    fn closed(style: ShadcnStyle, theme: egui::Theme) {
        let mut h = harness(style, theme, State::default());
        assert!(!has(&h, &menu(FILE)), "precondition: every menu closed");
        h.snapshot(name("closed", style, theme));
    }

    /// File open, its Open Recent submenu open beside it.
    fn submenu(style: ShadcnStyle, theme: egui::Theme) {
        let mut h = harness(style, theme, State::default());
        open(&mut h, FILE);
        let recent = format!("{FILE}/Recent");
        open(&mut h, &recent);
        assert!(
            has(&h, &format!("{recent}/<Submenu>/<Box>")),
            "precondition: the submenu is open"
        );
        h.snapshot(name("submenu", style, theme));
    }

    /// View open: Show Grid checked, Comfortable chosen of the densities.
    fn marks(style: ShadcnStyle, theme: egui::Theme) {
        let state = State {
            grid: true,
            ..State::default()
        };
        let mut h = harness(style, theme, state);
        open(&mut h, VIEW);
        assert!(has(&h, &menu(VIEW)), "precondition: View is open");
        h.snapshot(name("marks", style, theme));
    }

    /// The keyboard on File of the closed bar.
    fn focused(style: ShadcnStyle, theme: egui::Theme) {
        let mut h = harness(style, theme, State::default());
        for _ in 0..4 {
            if support::focused_path(&h).as_deref() == Some(FILE) {
                break;
            }
            h.key_press(egui::Key::Tab);
            h.run_steps(4);
        }
        assert_eq!(support::focused_path(&h).as_deref(), Some(FILE));
        assert!(!has(&h, &menu(FILE)), "precondition: focus opens nothing");
        h.snapshot(name("focused", style, theme));
    }

    macro_rules! menubar_goldens {
        ($($test:ident: $what:ident, $style:ident, $theme:ident;)*) => {$(
            #[test]
            fn $test() {
                $what(ShadcnStyle::$style, egui::Theme::$theme);
            }
        )*};
    }

    menubar_goldens! {
        menubar_closed_vega_light: closed, Vega, Light;
        menubar_closed_vega_dark: closed, Vega, Dark;
        menubar_closed_lyra_light: closed, Lyra, Light;
        menubar_closed_lyra_dark: closed, Lyra, Dark;
        menubar_closed_nova_light: closed, Nova, Light;
        menubar_closed_nova_dark: closed, Nova, Dark;
        menubar_closed_maia_light: closed, Maia, Light;
        menubar_closed_maia_dark: closed, Maia, Dark;
        menubar_closed_mira_light: closed, Mira, Light;
        menubar_closed_mira_dark: closed, Mira, Dark;
        menubar_closed_luma_light: closed, Luma, Light;
        menubar_closed_luma_dark: closed, Luma, Dark;
        menubar_closed_sera_light: closed, Sera, Light;
        menubar_closed_sera_dark: closed, Sera, Dark;
        menubar_closed_rhea_light: closed, Rhea, Light;
        menubar_closed_rhea_dark: closed, Rhea, Dark;
        menubar_submenu_vega_light: submenu, Vega, Light;
        menubar_submenu_vega_dark: submenu, Vega, Dark;
        menubar_submenu_lyra_light: submenu, Lyra, Light;
        menubar_submenu_lyra_dark: submenu, Lyra, Dark;
        menubar_submenu_nova_light: submenu, Nova, Light;
        menubar_submenu_nova_dark: submenu, Nova, Dark;
        menubar_submenu_maia_light: submenu, Maia, Light;
        menubar_submenu_maia_dark: submenu, Maia, Dark;
        menubar_submenu_mira_light: submenu, Mira, Light;
        menubar_submenu_mira_dark: submenu, Mira, Dark;
        menubar_submenu_luma_light: submenu, Luma, Light;
        menubar_submenu_luma_dark: submenu, Luma, Dark;
        menubar_submenu_sera_light: submenu, Sera, Light;
        menubar_submenu_sera_dark: submenu, Sera, Dark;
        menubar_submenu_rhea_light: submenu, Rhea, Light;
        menubar_submenu_rhea_dark: submenu, Rhea, Dark;
        menubar_marks_vega_light: marks, Vega, Light;
        menubar_marks_vega_dark: marks, Vega, Dark;
        menubar_marks_lyra_light: marks, Lyra, Light;
        menubar_marks_lyra_dark: marks, Lyra, Dark;
        menubar_marks_nova_light: marks, Nova, Light;
        menubar_marks_nova_dark: marks, Nova, Dark;
        menubar_marks_maia_light: marks, Maia, Light;
        menubar_marks_maia_dark: marks, Maia, Dark;
        menubar_marks_mira_light: marks, Mira, Light;
        menubar_marks_mira_dark: marks, Mira, Dark;
        menubar_marks_luma_light: marks, Luma, Light;
        menubar_marks_luma_dark: marks, Luma, Dark;
        menubar_marks_sera_light: marks, Sera, Light;
        menubar_marks_sera_dark: marks, Sera, Dark;
        menubar_marks_rhea_light: marks, Rhea, Light;
        menubar_marks_rhea_dark: marks, Rhea, Dark;
        menubar_focused_vega_light: focused, Vega, Light;
        menubar_focused_vega_dark: focused, Vega, Dark;
        menubar_focused_lyra_light: focused, Lyra, Light;
        menubar_focused_lyra_dark: focused, Lyra, Dark;
        menubar_focused_nova_light: focused, Nova, Light;
        menubar_focused_nova_dark: focused, Nova, Dark;
        menubar_focused_maia_light: focused, Maia, Light;
        menubar_focused_maia_dark: focused, Maia, Dark;
        menubar_focused_mira_light: focused, Mira, Light;
        menubar_focused_mira_dark: focused, Mira, Dark;
        menubar_focused_luma_light: focused, Luma, Light;
        menubar_focused_luma_dark: focused, Luma, Dark;
        menubar_focused_sera_light: focused, Sera, Light;
        menubar_focused_sera_dark: focused, Sera, Dark;
        menubar_focused_rhea_light: focused, Rhea, Light;
        menubar_focused_rhea_dark: focused, Rhea, Dark;
    }
}

/// The application's menu bar (#846): File ▸ Open Recent open, its entries
/// with their details where a shortcut goes.
mod app_menubar {
    use super::*;
    use crate::app_menubar::example::{self, Bar, State};

    const FILE: &str = "/Page/Bar/File";

    fn open_recent(theme: egui::Theme) {
        let state = State {
            bar: Bar::InWindow,
            ..State::default()
        };
        let mut h = themed_harness(
            ShadcnStyle::Vega,
            Vec2::new(560.0, 300.0),
            (
                state,
                example::view,
                common::base_text_styled(theme, ShadcnStyle::Vega),
            ),
            (theme, |_, _| {}),
        );
        h.run_steps(8);
        support::click_node(&mut h, FILE);
        h.run_steps(20);
        let recent = format!("{FILE}/OpenRecent");
        support::click_node(&mut h, &recent);
        h.run_steps(20);
        let submenu = format!("{recent}/<Submenu>/<Box>");
        assert!(
            h.state().nodes.iter().any(|(path, _)| *path == submenu),
            "precondition: Open Recent is open"
        );
        let theme = match theme {
            egui::Theme::Light => "light",
            egui::Theme::Dark => "dark",
        };
        h.snapshot(format!("app_menubar_open_recent_vega_{theme}"));
    }

    #[test]
    fn app_menubar_open_recent_vega_light() {
        open_recent(egui::Theme::Light);
    }

    #[test]
    fn app_menubar_open_recent_vega_dark() {
        open_recent(egui::Theme::Dark);
    }
}

/// The navigation menu (#380): the closed row with a current link, a panel
/// opened by a click holding the link grid, the icon links, and the
/// indicator, in each shadcn style and theme.
mod navigation_menu {
    use super::*;
    use eggshell_ui::{Icon, icons};

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Links {
        /// Title over a muted description, in two columns: shadcn's demo.
        Described,
        /// An icon and the title inline: shadcn's "With Icon" list.
        Icons,
    }

    struct Scene {
        indicator: bool,
        links: Links,
    }

    const STARTED: [(&str, &str); 4] = [
        (
            "Introduction",
            "Re-usable components built using Radix UI and Tailwind CSS.",
        ),
        (
            "Installation",
            "How to install dependencies and structure your app.",
        ),
        ("Typography", "Styles for headings, paragraphs, lists...etc"),
        (
            "Hover Card",
            "For sighted users to preview content available behind a link.",
        ),
    ];

    fn view(b: &mut Builder<'_, '_, Scene>, scene: &Scene) {
        let muted = b.look().tokens.muted_foreground;
        let links = scene.links;
        b.div_with_key(
            "Page",
            tw().flex().flex_col().gap(3.0).p(4.0).w_full(),
            |b| {
                let menu = b
                    .navigation_menu("site")
                    .named("Main")
                    .panel("started", "Getting started", move |p| match links {
                        Links::Described => {
                            p.div(tw().grid().grid_cols(2).gap(2.0).w_px(480.0), |g| {
                                for (title, description) in STARTED {
                                    g.nav_link(title, title)
                                        .description(description)
                                        .current(title == "Installation")
                                        .on_click(|_: &mut Scene| {});
                                }
                            });
                        }
                        Links::Icons => {
                            p.div(tw().flex().flex_col().w_px(200.0), |g| {
                                for (title, icon) in [
                                    ("Backlog", icons::CIRCLE_ALERT),
                                    ("To Do", icons::INFO),
                                    ("Done", icons::CIRCLE_CHECK),
                                ] {
                                    g.nav_link(title, title)
                                        .icon(Icon::new(icon))
                                        .on_click(|_: &mut Scene| {});
                                }
                            });
                        }
                    })
                    .panel("components", "Components", |p| {
                        p.nav_link("Alert", "Alert").on_click(|_: &mut Scene| {});
                    })
                    .link("docs", "Docs", |link| {
                        link.current(true).on_click(|_: &mut Scene| {});
                    });
                if scene.indicator {
                    menu.indicator().add();
                } else {
                    menu.add();
                }
                b.text(tw().font_semibold(), "Installation");
                b.text(
                    tw().text_color(muted),
                    "The page under the menu: Docs is the current page in the row.",
                );
            },
        );
    }

    fn name(what: &str, style: ShadcnStyle, theme: egui::Theme) -> String {
        let style = style.name().to_lowercase();
        let theme = match theme {
            egui::Theme::Light => "light",
            egui::Theme::Dark => "dark",
        };
        format!("navigation_menu_{what}_{style}_{theme}")
    }

    /// Renders `scene`, its "Getting started" panel clicked open with the
    /// pointer left on the page, unless `open` says not.
    fn golden(what: &str, scene: Scene, open: bool, style: ShadcnStyle, theme: egui::Theme) {
        let mut h = themed_harness(
            style,
            Vec2::new(620.0, 300.0),
            (scene, view, common::base_text_styled(theme, style)),
            (theme, |_, _| {}),
        );
        h.run_steps(8);
        if open {
            let trigger = support::nodes(&h)
                .into_iter()
                .find(|(path, _)| path.ends_with("/\"started\"/Trigger"))
                .expect("the trigger is laid out")
                .1;
            h.hover_at(trigger.center());
            h.run_steps(2);
            support::press_and_release(&mut h, trigger.center());
            h.hover_at(egui::pos2(600.0, 290.0));
            h.run_steps(40);
            assert!(
                support::nodes(&h)
                    .iter()
                    .any(|(path, _)| path.ends_with("/<Panel>/<Content>")),
                "precondition: the panel is open"
            );
        }
        h.snapshot(name(what, style, theme));
    }

    fn closed(style: ShadcnStyle, theme: egui::Theme) {
        let scene = Scene {
            indicator: false,
            links: Links::Described,
        };
        golden("closed", scene, false, style, theme);
    }

    fn open(style: ShadcnStyle, theme: egui::Theme) {
        let scene = Scene {
            indicator: false,
            links: Links::Described,
        };
        golden("open", scene, true, style, theme);
    }

    fn icons(style: ShadcnStyle, theme: egui::Theme) {
        let scene = Scene {
            indicator: false,
            links: Links::Icons,
        };
        golden("icons", scene, true, style, theme);
    }

    fn indicator(style: ShadcnStyle, theme: egui::Theme) {
        let scene = Scene {
            indicator: true,
            links: Links::Described,
        };
        golden("indicator", scene, true, style, theme);
    }

    macro_rules! navigation_menu_goldens {
        ($($test:ident: $what:ident, $style:ident, $theme:ident;)*) => {$(
            #[test]
            fn $test() {
                $what(ShadcnStyle::$style, egui::Theme::$theme);
            }
        )*};
    }

    navigation_menu_goldens! {
        navigation_menu_closed_vega_light: closed, Vega, Light;
        navigation_menu_closed_vega_dark: closed, Vega, Dark;
        navigation_menu_closed_lyra_light: closed, Lyra, Light;
        navigation_menu_closed_lyra_dark: closed, Lyra, Dark;
        navigation_menu_closed_nova_light: closed, Nova, Light;
        navigation_menu_closed_nova_dark: closed, Nova, Dark;
        navigation_menu_closed_maia_light: closed, Maia, Light;
        navigation_menu_closed_maia_dark: closed, Maia, Dark;
        navigation_menu_closed_mira_light: closed, Mira, Light;
        navigation_menu_closed_mira_dark: closed, Mira, Dark;
        navigation_menu_closed_luma_light: closed, Luma, Light;
        navigation_menu_closed_luma_dark: closed, Luma, Dark;
        navigation_menu_closed_sera_light: closed, Sera, Light;
        navigation_menu_closed_sera_dark: closed, Sera, Dark;
        navigation_menu_closed_rhea_light: closed, Rhea, Light;
        navigation_menu_closed_rhea_dark: closed, Rhea, Dark;
        navigation_menu_open_vega_light: open, Vega, Light;
        navigation_menu_open_vega_dark: open, Vega, Dark;
        navigation_menu_open_lyra_light: open, Lyra, Light;
        navigation_menu_open_lyra_dark: open, Lyra, Dark;
        navigation_menu_open_nova_light: open, Nova, Light;
        navigation_menu_open_nova_dark: open, Nova, Dark;
        navigation_menu_open_maia_light: open, Maia, Light;
        navigation_menu_open_maia_dark: open, Maia, Dark;
        navigation_menu_open_mira_light: open, Mira, Light;
        navigation_menu_open_mira_dark: open, Mira, Dark;
        navigation_menu_open_luma_light: open, Luma, Light;
        navigation_menu_open_luma_dark: open, Luma, Dark;
        navigation_menu_open_sera_light: open, Sera, Light;
        navigation_menu_open_sera_dark: open, Sera, Dark;
        navigation_menu_open_rhea_light: open, Rhea, Light;
        navigation_menu_open_rhea_dark: open, Rhea, Dark;
        navigation_menu_icons_vega_light: icons, Vega, Light;
        navigation_menu_icons_vega_dark: icons, Vega, Dark;
        navigation_menu_icons_lyra_light: icons, Lyra, Light;
        navigation_menu_icons_lyra_dark: icons, Lyra, Dark;
        navigation_menu_icons_nova_light: icons, Nova, Light;
        navigation_menu_icons_nova_dark: icons, Nova, Dark;
        navigation_menu_icons_maia_light: icons, Maia, Light;
        navigation_menu_icons_maia_dark: icons, Maia, Dark;
        navigation_menu_icons_mira_light: icons, Mira, Light;
        navigation_menu_icons_mira_dark: icons, Mira, Dark;
        navigation_menu_icons_luma_light: icons, Luma, Light;
        navigation_menu_icons_luma_dark: icons, Luma, Dark;
        navigation_menu_icons_sera_light: icons, Sera, Light;
        navigation_menu_icons_sera_dark: icons, Sera, Dark;
        navigation_menu_icons_rhea_light: icons, Rhea, Light;
        navigation_menu_icons_rhea_dark: icons, Rhea, Dark;
        navigation_menu_indicator_vega_light: indicator, Vega, Light;
        navigation_menu_indicator_vega_dark: indicator, Vega, Dark;
        navigation_menu_indicator_lyra_light: indicator, Lyra, Light;
        navigation_menu_indicator_lyra_dark: indicator, Lyra, Dark;
        navigation_menu_indicator_nova_light: indicator, Nova, Light;
        navigation_menu_indicator_nova_dark: indicator, Nova, Dark;
        navigation_menu_indicator_maia_light: indicator, Maia, Light;
        navigation_menu_indicator_maia_dark: indicator, Maia, Dark;
        navigation_menu_indicator_mira_light: indicator, Mira, Light;
        navigation_menu_indicator_mira_dark: indicator, Mira, Dark;
        navigation_menu_indicator_luma_light: indicator, Luma, Light;
        navigation_menu_indicator_luma_dark: indicator, Luma, Dark;
        navigation_menu_indicator_sera_light: indicator, Sera, Light;
        navigation_menu_indicator_sera_dark: indicator, Sera, Dark;
        navigation_menu_indicator_rhea_light: indicator, Rhea, Light;
        navigation_menu_indicator_rhea_dark: indicator, Rhea, Dark;
    }
}

/// The notify example with one notice posted: its two actions and its ×,
/// at rest or with `focused` reached by Tab.
fn notice_in(name: &str, style: ShadcnStyle, theme: egui::Theme, focused: Option<&str>) {
    use eggshell_ui::testing::Target;
    report_renderer();
    let mut d = support::driver(
        Vec2::new(760.0, 140.0),
        common::base_text_styled(theme, style),
        notify_example::State::default(),
        notify_example::view,
    )
    .theme(theme)
    .build();
    support::set_companion(&d, support::Companion::Alone);
    support::set_page(&d, support::Page::Themed);
    d.set_look(&eggshell_ui::SharedLook::new(
        eggshell_ui::theme::Shadcn::new(style).themed(),
    ));
    d.frames(2);
    d.click(Target::role(egui::accesskit::Role::Button, "Post notice"));
    d.hover(egui::pos2(755.0, 135.0));
    d.advance(std::time::Duration::from_millis(800));
    if let Some(focused) = focused {
        d.tab_to(Target::suffix(focused));
        let path = support::focused_path(&d).expect("something has focus");
        assert!(path.ends_with(focused), "focus is on {path}");
    }
    d.advance(std::time::Duration::from_millis(400));
    d.harness_mut().snapshot(name);
}

const NOTICE_ACTION: &str = "/NoticeId(1)/(\"action\", 0)";

#[test]
fn notify_notice_light() {
    notice_in(
        "notify_notice_light",
        ShadcnStyle::Vega,
        egui::Theme::Light,
        None,
    );
}

#[test]
fn notify_notice_dark() {
    notice_in(
        "notify_notice_dark",
        ShadcnStyle::Vega,
        egui::Theme::Dark,
        None,
    );
}

#[test]
fn notify_notice_action_focused_light() {
    notice_in(
        "notify_notice_action_focused_light",
        ShadcnStyle::Vega,
        egui::Theme::Light,
        Some(NOTICE_ACTION),
    );
}

#[test]
fn notify_notice_action_focused_dark() {
    notice_in(
        "notify_notice_action_focused_dark",
        ShadcnStyle::Vega,
        egui::Theme::Dark,
        Some(NOTICE_ACTION),
    );
}

#[test]
fn notify_notice_lyra_light() {
    notice_in(
        "notify_notice_lyra_light",
        ShadcnStyle::Lyra,
        egui::Theme::Light,
        None,
    );
}

#[test]
fn notify_notice_lyra_dark() {
    notice_in(
        "notify_notice_lyra_dark",
        ShadcnStyle::Lyra,
        egui::Theme::Dark,
        None,
    );
}

/// Selected text in the default style, as a browser on macOS draws it: blue
/// while the window has the focus, grey while it does not (#618).
mod selected_text {
    use super::*;
    use egui::text::CCursor;

    const TEXT: &str = "Placeholder page. Lorem ipsum dolor sit amet, consectetur adipiscing elit";

    fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
        b.div(tw().px(2.0).py(1.5), |b| b.text(tw(), TEXT));
    }

    /// Where the character at `index` of the text is painted.
    fn at_char(harness: &Harness<'static, support::Rig<()>>, index: usize) -> egui::Pos2 {
        support::shapes(harness)
            .into_iter()
            .find_map(|shape| match shape {
                egui::Shape::Text(t) if t.galley.text() == TEXT => Some(
                    t.pos
                        + t.galley
                            .pos_from_cursor(CCursor::new(index))
                            .center()
                            .to_vec2(),
                ),
                _ => None,
            })
            .expect("the paragraph is painted")
    }

    /// The paragraph with its characters 4 to 40 dragged across, then the
    /// window given or denied the focus.
    fn selected(name: &str, theme: egui::Theme, focused: bool) {
        report_renderer();
        let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(theme);
        let mut harness = support::harness_at(
            Vec2::new(520.0, 40.0),
            1.0,
            TextStyle::new(tokens.text_role(), tokens.foreground),
            (),
            view,
        );
        harness.state_mut().page = support::Page::Themed;
        harness.state_mut().companion = support::Companion::Alone;
        harness.ctx.set_theme(theme);
        harness.run_steps(6);
        let (from, to) = (at_char(&harness, 4), at_char(&harness, 40));
        harness.hover_at(from);
        harness.step();
        harness.drag_at(from);
        harness.step();
        harness.hover_at(to);
        harness.run_steps(2);
        harness.drop_at(to);
        harness.run_steps(4);
        harness.input_mut().focused = focused;
        harness
            .input_mut()
            .events
            .push(egui::Event::WindowFocused(focused));
        harness.run_steps(3);
        harness.snapshot(name);
    }

    #[test]
    fn selected_text_focused_light() {
        selected("selected_text_focused_light", egui::Theme::Light, true);
    }

    #[test]
    fn selected_text_focused_dark() {
        selected("selected_text_focused_dark", egui::Theme::Dark, true);
    }

    #[test]
    fn selected_text_unfocused_light() {
        selected("selected_text_unfocused_light", egui::Theme::Light, false);
    }

    #[test]
    fn selected_text_unfocused_dark() {
        selected("selected_text_unfocused_dark", egui::Theme::Dark, false);
    }
}

/// The file tree example, after AI Elements' File Tree, in each state the
/// review compares with Chrome's.
mod file_tree {
    use super::*;
    use eggshell_ui::overlay::Shown;

    #[derive(Clone, Copy)]
    enum Case {
        /// `src` open, `tests` closed, nothing selected.
        Rest,
        /// The pointer on `src`'s row.
        Hover,
        /// `src/lib.rs` selected.
        Selected,
        /// The first Tab: the focus ring on `src`'s row alone.
        Focus,
        /// `tests` opened too.
        Open,
        /// 150 points wide: the names truncate.
        Narrow,
    }

    fn file_tree(case: Case, theme: egui::Theme) {
        let mut state = file_tree_example::State::default();
        match case {
            Case::Selected => state.selected = Some("src/lib.rs"),
            Case::Open => state.open = [Shown::Open, Shown::Open],
            Case::Narrow => state.width = 150.0,
            Case::Rest | Case::Hover | Case::Focus => {}
        }
        let base = TextStyle::new(
            layouts::BODY,
            Shadcn::new(ShadcnStyle::Vega).tokens(theme).foreground,
        );
        let mut h = themed_harness(
            ShadcnStyle::Vega,
            Vec2::new(276.0, 236.0),
            (state, file_tree_example::view, base),
            (theme, |ctx, _| common::use_accent(ctx)),
        );
        h.run_steps(4);
        let src = support::rect_of(&h, r#"/"Page"/"Files"/"src"/Row"#);
        match case {
            Case::Hover => {
                support::hover_over(&mut h, src.center());
                h.run_steps(12);
            }
            Case::Focus => {
                support::past_bar(&mut h);
                h.key_press(egui::Key::Tab);
                h.run_steps(12);
                assert_eq!(
                    support::focused_path(&h).as_deref(),
                    Some(r#"/"Page"/"Files"/"src"/Row"#),
                    "the first Tab focuses src's row"
                );
            }
            _ => {}
        }
        let case = match case {
            Case::Rest => "rest",
            Case::Hover => "hover",
            Case::Selected => "selected",
            Case::Focus => "focus",
            Case::Open => "open",
            Case::Narrow => "narrow",
        };
        let theme = match theme {
            egui::Theme::Light => "light",
            egui::Theme::Dark => "dark",
        };
        h.snapshot(format!("file_tree_{case}_{theme}"));
    }

    macro_rules! goldens {
        ($($light:ident, $dark:ident: $case:ident;)*) => {$(
            #[test]
            fn $light() {
                file_tree(Case::$case, egui::Theme::Light);
            }

            #[test]
            fn $dark() {
                file_tree(Case::$case, egui::Theme::Dark);
            }
        )*};
    }

    goldens! {
        file_tree_rest_light, file_tree_rest_dark: Rest;
        file_tree_hover_light, file_tree_hover_dark: Hover;
        file_tree_selected_light, file_tree_selected_dark: Selected;
        file_tree_focus_light, file_tree_focus_dark: Focus;
        file_tree_open_light, file_tree_open_dark: Open;
        file_tree_narrow_light, file_tree_narrow_dark: Narrow;
    }
}
