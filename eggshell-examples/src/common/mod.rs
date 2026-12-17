//! What the examples share: the base text role, the eframe shell, and the
//! controls panel the demos put beside their layout, built from eggshell
//! widgets inside the same tree.
//!
//! F12 toggles the layout debug overlay and its frame-timing readout
//! ([`eggshell_ui::DebugOverlay`]) in every example
//! that shows a [`ThemeBar`] or calls [`toggle_debug`].

use eggshell_ui::prelude::*;
use std::fmt::Debug;
use std::hash::Hash;
use std::ops::RangeInclusive;
use std::sync::Arc;

use eggshell_ui::contract::{Themed, Variant};
use eggshell_ui::owned::text_field::Field;
use eggshell_ui::owned::{menu, segmented::Cell};
use eggshell_ui::refine::Refinements;
use eggshell_ui::scroll::Axis;
use eggshell_ui::sheet::Key as SheetKey;
use eggshell_ui::theme::{Palette, Shadcn, ShadcnStyle, ThemeColor, Tokens};
use eggshell_ui::{Builder, LayoutState, SharedLook, TextSpec, TextStyle, Tw, Weight, tw};
use egui::{Color32, Context, FontFamily, Key, Role, Theme, ThemePreference};

pub mod dnd;
pub mod glyphs;

/// The controls panel's width.
const PANEL_WIDTH: f32 = 240.0;

/// The most segments a track keeps on one row.
pub const MAX_ONE_ROW: usize = 3;

/// The theme colour of the examples that use one: the forms' primary button
/// and focus.
pub const ACCENT: ThemeColor = ThemeColor::Blue;

/// The height of the strip that holds the theme toggle.
const THEME_BAR_HEIGHT: f32 = 44.0;

/// The choices of the theme toggle, in order.
pub const APPEARANCES: [(ThemePreference, &str); 3] = [
    (ThemePreference::System, "System"),
    (ThemePreference::Light, "Light"),
    (ThemePreference::Dark, "Dark"),
];

/// F12 flips the layout debug overlay and its frame-timing readout.
pub fn toggle_debug(ctx: &Context) {
    eggshell_ui::DebugOverlay::toggle_on(ctx, Key::F12);
}

/// The tokens the examples are drawn with: those of [`look`] for the
/// context's current theme.
pub fn tokens(ctx: &Context) -> Tokens {
    look(ctx).get(ctx.theme()).tokens.clone()
}

/// The shadcn style, palette and refinements the examples are drawn in, kept
/// in the context so that [`style_select`] can change the style while they
/// run. Stored as a tuple of the preset crate's types so that every copy of
/// this module (each example includes it) shares one entry.
#[derive(Clone)]
struct Chosen {
    style: ShadcnStyle,
    palette: Palette,
    refinements: Refinements,
}

/// What [`Chosen`] is kept as.
type ChosenTuple = (ShadcnStyle, Palette, Refinements);

/// The style the examples open in.
const INITIAL_STYLE: ShadcnStyle = ShadcnStyle::Vega;

impl Default for Chosen {
    fn default() -> Self {
        Self {
            style: INITIAL_STYLE,
            palette: Palette::default(),
            refinements: Refinements::NONE,
        }
    }
}

fn chosen_id() -> egui::Id {
    egui::Id::NULL.with("examples-chosen")
}

fn chosen(ctx: &Context) -> Chosen {
    ctx.data(|data| data.get_temp::<ChosenTuple>(chosen_id()))
        .map(|(style, palette, refinements)| Chosen {
            style,
            palette,
            refinements,
        })
        .unwrap_or_default()
}

fn choose(ctx: &Context, chosen: Chosen) {
    let Chosen {
        style,
        palette,
        refinements,
    } = chosen;
    ctx.data_mut(|data| {
        data.insert_temp::<ChosenTuple>(chosen_id(), (style, palette, refinements))
    });
    sync(ctx);
}

fn adopted_id() -> egui::Id {
    egui::Id::NULL.with("examples-shared-look")
}

/// The handle an example's layouts are made from, in the default style and
/// palette until [`adopt`] has the choice follow it.
pub fn shared_look() -> SharedLook {
    SharedLook::new(initial_look())
}

/// Makes `shared` the handle the style and palette pickers switch on `ctx`,
/// in the style already chosen. Safe to call every frame.
pub fn adopt(ctx: &Context, shared: &SharedLook) {
    ctx.data_mut(|data| data.insert_temp(adopted_id(), shared.clone()));
    sync(ctx);
}

/// Gives the adopted handle the look of the chosen style, unless it has it.
fn sync(ctx: &Context) {
    let Some(shared) = ctx.data(|data| data.get_temp::<SharedLook>(adopted_id())) else {
        return;
    };
    let want = look(ctx);
    let have = shared.get();
    if !(Arc::ptr_eq(&have.light, &want.light) && Arc::ptr_eq(&have.dark, &want.dark)) {
        shared.set(want);
    }
}

/// Draws the examples in `style` from the next frame on.
pub fn set_style(ctx: &Context, style: ShadcnStyle) {
    choose(
        ctx,
        Chosen {
            style,
            ..chosen(ctx)
        },
    );
}

/// The shadcn style the examples are drawn in.
pub fn style_of(ctx: &Context) -> ShadcnStyle {
    chosen(ctx).style
}

/// The preset's look in its default style and palette.
fn initial_look() -> Themed<Arc<eggshell_ui::Look>> {
    themed(&Chosen::default())
}

/// The look of the preset `chosen` names, light and dark.
fn themed(chosen: &Chosen) -> Themed<Arc<eggshell_ui::Look>> {
    let half = |theme| {
        Arc::new(
            Shadcn::for_theme(theme, chosen.style)
                .palette(chosen.palette)
                .refinements(chosen.refinements.clone())
                .build(),
        )
    };
    Themed {
        light: half(Theme::Light),
        dark: half(Theme::Dark),
    }
}

/// The look the examples' layouts build with: the preset in the chosen style
/// and palette. The same look is handed back until the choice changes, so a
/// layout given it every frame keeps it without rebuilding it.
pub fn look(ctx: &Context) -> Themed<Arc<eggshell_ui::Look>> {
    type Kept = (ChosenTuple, Themed<Arc<eggshell_ui::Look>>);
    let chosen = chosen(ctx);
    let key = (chosen.style, chosen.palette, chosen.refinements.clone());
    let id = egui::Id::NULL.with("examples-look");
    if let Some((kept, look)) = ctx.data(|data| data.get_temp::<Kept>(id))
        && kept == key
    {
        return look;
    }
    let look = themed(&chosen);
    ctx.data_mut(|data| data.insert_temp::<Kept>(id, (key, look.clone())));
    look
}

/// Draws the examples in `palette` from the next frame on.
pub fn use_palette(ctx: &Context, palette: Palette) {
    choose(
        ctx,
        Chosen {
            palette,
            ..chosen(ctx)
        },
    );
}

/// Draws the examples with `refinements` from the next frame on: an app-like
/// example opts into eggshell's own look.
pub fn use_refinements(ctx: &Context, refinements: Refinements) {
    choose(
        ctx,
        Chosen {
            refinements,
            ..chosen(ctx)
        },
    );
}

/// [`use_palette`] with `theme_color` on the neutral base.
pub fn use_theme_color(ctx: &Context, theme_color: ThemeColor) {
    use_palette(ctx, Palette::new().theme_color(theme_color));
}

/// [`use_theme_color`] with [`ACCENT`], for an example's `prepare`.
pub fn use_accent<S>(ctx: &Context, _: &S) {
    use_theme_color(ctx, ACCENT);
}

/// The colour of the focus ring: `ring-ring/50`.
pub fn ring(tokens: &Tokens) -> Color32 {
    tokens.ring.gamma_multiply(0.5)
}

/// The base text role: shadcn's `text-sm`.
pub fn body(tokens: &Tokens) -> TextSpec {
    tokens.text_role()
}

/// A proportional text role of `size` points.
pub fn sized(size: f32) -> TextSpec {
    TextSpec {
        size,
        line_height: size * 1.25,
        family: FontFamily::Proportional,
        weight: Weight::Normal,
    }
}

/// A monospace text role of `size` points.
pub fn mono(size: f32) -> TextSpec {
    TextSpec {
        size,
        line_height: size * 1.25,
        family: FontFamily::Monospace,
        weight: Weight::Normal,
    }
}

/// The text every layout starts from in `theme`.
pub fn base_text(theme: Theme) -> TextStyle {
    base_text_styled(theme, INITIAL_STYLE)
}

/// [`base_text`] in `style`.
pub fn base_text_styled(theme: Theme, style: ShadcnStyle) -> TextStyle {
    let tokens = Tokens::for_theme(theme, style);
    TextStyle::new(body(&tokens), tokens.foreground)
}

/// The text every layout starts from in the context's theme and shadcn style.
pub fn base_text_in(ctx: &Context) -> TextStyle {
    let tokens = tokens(ctx);
    TextStyle::new(body(&tokens), tokens.foreground)
}

/// An example's view: builds one frame from the example's state.
pub type View<S> = for<'b, 'f> fn(&mut Builder<'b, 'f, ()>, &S);

/// An example's view of its state, which is also the application its draw
/// closures act on. The state is borrowed for the frame (`'f`), so a view may
/// hand it to a region or a virtual list.
pub type AppView<S> = for<'b, 'f> fn(&mut Builder<'b, 'f, S>, &'f S);

/// The page every example's view is shown on: a vertical scroll the size of
/// the window, so a view taller than the window (on a phone) scrolls. Its bar
/// overlays the view's right edge, so a view keeps padding there; a view
/// that fits is laid out again at the viewport's height, so one that fills
/// the window still does.
pub fn page<'f, A: 'static>(
    b: &mut Builder<'_, 'f, A>,
    view: impl FnOnce(&mut Builder<'_, 'f, A>),
) {
    b.scroll("example-page", tw().size_full())
        .axis(Axis::Y)
        .children(|s| view(s));
}

/// Runs `view` over the whole window.
pub fn run<S: 'static>(title: &str, state: S, view: View<S>) -> eframe::Result {
    launch(title, None, unit_frame(state, view))
}

/// One frame of [`run`]'s window: the theme bar and `view` on the page.
pub fn unit_frame<S: 'static>(state: S, view: View<S>) -> impl FnMut(&mut egui::Ui) + 'static {
    shell(
        state,
        |_, _| {},
        move |state, built_in, area, ui| {
            built_in
                .build(ui.ctx(), |b| page(b, |b| view(b, state)))
                .layout(area)
                .draw(&mut (), ui);
        },
    )
}

/// [`run`] for examples whose state is the application: their nodes sense
/// pointer events and their draw closures change the state.
pub fn run_app<S: 'static>(title: &str, state: S, view: AppView<S>) -> eframe::Result {
    run_app_prepared(title, state, |_, _| {}, view)
}

/// [`run_app`] for examples whose state also sets egui's own `Style`, which
/// `prepare` does before every frame is built.
pub fn run_app_prepared<S: 'static>(
    title: &str,
    state: S,
    prepare: fn(&egui::Context, &S),
    view: AppView<S>,
) -> eframe::Result {
    launch(title, None, app_frame(state, prepare, view))
}

/// [`run_app_prepared`] in a native window of `inner_size`.
pub fn run_app_sized<S: 'static>(
    title: &str,
    inner_size: egui::Vec2,
    state: S,
    prepare: fn(&egui::Context, &S),
    view: AppView<S>,
) -> eframe::Result {
    launch(title, Some(inner_size), app_frame(state, prepare, view))
}

/// One frame of [`run_app_prepared`]'s window: the theme bar and `view` on the
/// page.
pub fn app_frame<S: 'static>(
    state: S,
    prepare: fn(&egui::Context, &S),
    view: AppView<S>,
) -> impl FnMut(&mut egui::Ui) + 'static {
    shell(state, prepare, move |state, layout_state, area, ui| {
        layout_state
            .build(ui.ctx(), |b| page(b, |b| view(b, state)))
            .layout(area)
            .draw(state, ui);
    })
}

fn shell<S: 'static>(
    mut state: S,
    prepare: fn(&egui::Context, &S),
    mut frame: impl FnMut(&mut S, &mut LayoutState, egui::Rect, &mut egui::Ui) + 'static,
) -> impl FnMut(&mut egui::Ui) + 'static {
    let shared = shared_look();
    let mut layout_state = LayoutState::new(&shared);
    let mut theme_bar = ThemeBar::new(&shared);
    move |ui| {
        let ctx = ui.ctx().clone();
        adopt(&ctx, &shared);
        prepare(&ctx, &state);
        theme_bar.show(ui);
        layout_state.set_base_text(Some(base_text_in(&ctx)));
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(tokens(&ctx).background))
            .show(ui, |ui| {
                let area = ui.max_rect();
                frame(&mut state, &mut layout_state, area, ui);
            });
    }
}

/// The id of the `<canvas>` element the web build draws into.
pub const WEB_CANVAS_ID: &str = "eggshell_canvas";

/// Runs `ui_fun` as the whole application: in a native window of
/// `inner_size` (the platform default when `None`), or on the page's
/// [`WEB_CANVAS_ID`] canvas on wasm32, where this returns once the runner is
/// spawned. Every example's `main` ends here, so both builds construct the
/// same app.
pub fn launch(
    title: &str,
    inner_size: Option<egui::Vec2>,
    ui_fun: impl FnMut(&mut egui::Ui) + 'static,
) -> eframe::Result {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut options = eframe::NativeOptions::default();
        if let Some(size) = inner_size {
            options.viewport = egui::ViewportBuilder::default().with_inner_size(size);
        }
        let mut ui_fun = ui_fun;
        eframe::run_ui_native(title, options, move |ui, _| ui_fun(ui))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (title, inner_size);
        web::start(ui_fun);
        Ok(())
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use eframe::wasm_bindgen::JsCast as _;

    struct App<F>(F);

    impl<F: FnMut(&mut egui::Ui)> eframe::App for App<F> {
        fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
            (self.0)(ui);
            eggshell_ui::web::paint_page_background(ui.ctx());
        }
    }

    pub fn start(ui_fun: impl FnMut(&mut egui::Ui) + 'static) {
        wasm_bindgen_futures::spawn_local(async move {
            let canvas = eframe::web_sys::window()
                .and_then(|window| window.document())
                .and_then(|document| document.get_element_by_id(super::WEB_CANVAS_ID))
                .and_then(|element| {
                    element
                        .dyn_into::<eframe::web_sys::HtmlCanvasElement>()
                        .ok()
                })
                .expect("the page has a canvas with id `eggshell_canvas`");
            let started = eframe::WebRunner::new()
                .start(
                    canvas.clone(),
                    eframe::WebOptions {
                        should_prevent_default: Box::new(eggshell_ui::web::should_prevent_default),
                        ..eframe::WebOptions::default()
                    },
                    Box::new(move |cc| {
                        let claimed = eggshell_ui::web::ClaimedChords::of(&cc.egui_ctx);
                        if let Err(error) =
                            eggshell_ui::web::prevent_claimed_chords(&canvas, claimed)
                        {
                            log::warn!("chords stay the browser's too: {error:?}");
                        }
                        if let Err(error) = eggshell_ui::web::leave_long_press_to_the_app(&canvas) {
                            log::warn!("the browser may answer a long press too: {error:?}");
                        }
                        if let Err(error) = eggshell_ui::web::repaint_on_window_focus(&cc.egui_ctx)
                        {
                            log::warn!(
                                "selected text may stay blue in a blurred window: {error:?}"
                            );
                        }
                        if let Err(error) = eggshell_ui::web::reveal_text_input(&canvas) {
                            log::warn!("the keyboard may cover the field being edited: {error:?}");
                        }
                        eggshell_ui::web::remove_loader_on_first_frame(&cc.egui_ctx, &canvas);
                        Ok(Box::new(App(ui_fun)))
                    }),
                )
                .await;
            if let Err(error) = started {
                panic!("could not start eframe: {error:?}");
            }
        });
    }
}

/// The System, Light and Dark choices as the preset's tab list. The choice
/// lives in the egui context, which is what follows the OS theme under
/// [`ThemePreference::System`].
///
/// ```html
/// <div class="flex items-center h-9 p-[3px] rounded-lg bg-muted w-fit">
///   <span class="… text-muted-foreground">System</span>
///   <span class="… bg-background text-foreground shadow-sm">Light</span>  <!-- pressed -->
///   <span class="… text-muted-foreground">Dark</span>
/// </div>
/// ```
pub fn theme_toggle<A, K>(b: &mut Builder<'_, '_, A>, key: K)
where
    A: 'static,
    K: eggshell_ui::Key,
{
    let current = b.ctx().options(|options| options.theme_preference);
    b.segmented(key, current, APPEARANCES)
        .on_change_with(|_: &mut A, ctx, preference| ctx.set_theme(preference));
}

/// The enabled styles as a select showing the current one, named "Style": a
/// select keeps its width however many styles there are. The choice lives in
/// the context, where [`look`] reads it.
///
/// ```html
/// <select class="cn-select-trigger" aria-label="Style"><option>Vega</option> …</select>
/// ```
pub fn style_select<A, K>(b: &mut Builder<'_, '_, A>, key: K)
where
    A: 'static,
    K: eggshell_ui::Key,
{
    b.select(
        key,
        style_of(b.ctx()),
        ShadcnStyle::ALL.iter().map(|&style| (style, style.name())),
    )
    .named("Style")
    .on_change_with(|_: &mut A, ctx, style| {
        choose(
            ctx,
            Chosen {
                style,
                ..chosen(ctx)
            },
        );
    });
}

/// The strip every example shows along its top edge, with the style select
/// and the theme toggle at its right: for examples that run their own eframe
/// loop.
///
/// ```html
/// <header class="flex items-center justify-end h-11 px-3 bg-background border-b border-border">…select, toggle…</header>
/// ```
pub struct ThemeBar {
    layout: LayoutState,
    shared: SharedLook,
}

impl ThemeBar {
    /// A strip whose layout is made from `shared`, the handle its pickers
    /// switch.
    pub fn new(shared: &SharedLook) -> Self {
        Self {
            layout: LayoutState::named("theme-bar", shared),
            shared: shared.clone(),
        }
    }

    /// Shows the strip as a top panel of `ui`.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        toggle_debug(&ctx);
        adopt(&ctx, &self.shared);
        self.layout.set_base_text(Some(base_text_in(&ctx)));
        let t = tokens(&ctx);
        egui::Panel::top("theme_bar")
            .exact_size(THEME_BAR_HEIGHT)
            .show_separator_line(false)
            .frame(egui::Frame::NONE.fill(t.background))
            .show(ui, |ui| {
                let area = ui.max_rect();
                self.layout
                    .build(&ctx, |b| {
                        b.div(
                            tw().flex()
                                .items_center()
                                .justify_end()
                                .size_full()
                                .px(3.0)
                                .border_b(1.0)
                                .border_color(t.border)
                                .text_color(t.foreground),
                            |b| {
                                b.div(tw().flex().items_center().gap(3.0), |b| {
                                    style_select(b, "style");
                                    theme_toggle(b, "theme");
                                });
                            },
                        );
                    })
                    .layout(area)
                    .draw(&mut (), ui);
            });
    }
}

/// A demo with its controls: a panel on the left, built in the same tree, and
/// the demo filling the rest.
///
/// ```html
/// <div class="flex size-full">
///   <aside class="flex flex-col gap-3 p-3 w-[240px] shrink-0 bg-card border-r border-border text-foreground">…</aside>
///   <div class="grow min-w-0 h-full">…</div>
/// </div>
/// ```
pub fn with_controls<'f, A>(
    b: &mut Builder<'_, 'f, A>,
    controls: impl FnOnce(&mut Builder<'_, 'f, A>),
    demo: impl FnOnce(&mut Builder<'_, 'f, A>),
) {
    with_panel(b, PANEL_WIDTH, controls, demo);
}

/// [`with_controls`] with a panel `width` points wide.
pub fn with_panel<'f, A>(
    b: &mut Builder<'_, 'f, A>,
    width: f32,
    controls: impl FnOnce(&mut Builder<'_, 'f, A>),
    demo: impl FnOnce(&mut Builder<'_, 'f, A>),
) {
    let t = tokens(b.ctx());
    b.div(tw().flex().size_full(), |b| {
        b.div(
            tw().flex()
                .flex_col()
                .gap(3.0)
                .p(3.0)
                .w_px(width)
                .shrink_0()
                .bg(t.card)
                .border_r(1.0)
                .border_color(t.border)
                .text_color(t.foreground),
            controls,
        );
        b.div(tw().grow().min_w_0().h_full(), demo);
    });
}

/// A caption over a control.
///
/// ```html
/// <div class="flex flex-col gap-1"><span class="text-muted-foreground">Gap</span>…</div>
/// ```
pub fn captioned<'f, A>(
    b: &mut Builder<'_, 'f, A>,
    caption: &str,
    control: impl FnOnce(&mut Builder<'_, 'f, A>),
) {
    let muted = tokens(b.ctx()).muted_foreground;
    b.div(tw().flex().flex_col().gap(1.0), |b| {
        b.text(tw().text_color(muted), caption);
        control(b);
    });
}

/// A captioned slider that edits the `f32` at `lens`, with its value beside
/// the caption.
///
/// ```html
/// <label class="flex flex-col gap-1">
///   <span class="flex justify-between"><span class="text-muted-foreground">Gap</span><span>2</span></span>
///   <input type="range" class="w-full">
/// </label>
/// ```
pub fn slider_row<S: 'static>(
    b: &mut Builder<'_, '_, S>,
    key: &'static str,
    caption: &str,
    value: f32,
    range: RangeInclusive<f32>,
    lens: fn(&mut S) -> &mut f32,
) {
    let name = caption.to_owned();
    let muted = tokens(b.ctx()).muted_foreground;
    b.div(tw().flex().flex_col().gap(1.0), |b| {
        b.div(tw().flex().justify_between(), |b| {
            b.text(tw().text_color(muted), caption);
            b.text(tw(), format!("{value:.0}"));
        });
        let bounds = f64::from(*range.start())..=f64::from(*range.end());
        b.slider(key, f64::from(value), bounds)
            .named(name)
            .on_change(move |state: &mut S, edited| *lens(state) = edited as f32);
    });
}

/// A row in a list of choices: a half-strength accent fill under the pointer,
/// and the full accent fill while it is the chosen one.
///
/// ```html
/// <span class="px-2 py-1 rounded-md text-sm hover:bg-accent/50 focus-visible:ring-[3px] focus-visible:ring-ring/50">flex-wrap</span>
/// <span class="px-2 py-1 rounded-md text-sm bg-accent text-accent-foreground">flex-nowrap</span>  <!-- pressed -->
/// ```
pub fn menu_item(t: &Tokens, cell: Cell) -> Tw {
    let look = tw()
        .px(2.0)
        .py(1.0)
        .rounded_px(f32::from(t.radius_md()))
        .focus(|p| p.ring(t.ring_width.into()).ring_color(ring(t)));
    match cell {
        Cell::Pressed => look.bg(t.accent).text_color(t.accent_foreground),
        Cell::Released => look.hover(|p| p.bg(t.accent_50())),
    }
}

/// A row of segments that sets the `T` at `lens`. A track of more than
/// [`MAX_ONE_ROW`] segments wraps.
///
/// ```html
/// <div class="flex items-center h-9 p-[3px] rounded-lg bg-muted">
///   <span class="flex-1 flex items-center justify-center px-2 py-1 rounded-md text-muted-foreground">…</span>
///   <span class="… bg-background text-foreground shadow-sm">…</span>  <!-- pressed -->
/// </div>
/// ```
pub fn choice<S, K, T>(
    b: &mut Builder<'_, '_, S>,
    key: K,
    current: T,
    options: &[(T, &str)],
    lens: fn(&mut S) -> &mut T,
) where
    S: 'static,
    K: eggshell_ui::Key,
    T: Copy + PartialEq + Hash + Debug + 'static,
{
    let group = b.segmented(key, current, options.iter().copied());
    let group = if options.len() > MAX_ONE_ROW {
        group.wrapping()
    } else {
        group
    };
    group.on_change(move |state, value| *lens(state) = value);
}

/// A text field filling its row, drawn from the look's input section: the library's
/// own field, so its height, border, radius and focus ring follow the
/// look. `name` is its accessible name. While `error` is `Some` the field
/// is invalid, and takes the look's destructive border and ring.
///
/// ```html
/// <input class="w-full" placeholder="Your name" aria-invalid="true">
/// ```
pub fn text_box<S, K, L>(
    b: &mut Builder<'_, '_, S>,
    key: K,
    (name, role): (&'static str, Role),
    (field, error): (Field<L>, Option<&str>),
    lens: fn(&mut S) -> &mut String,
) where
    S: 'static,
    K: eggshell_ui::Key,
    L: 'static,
{
    b.text_field_with(key, field.role(role))
        .named(name)
        .invalid(error)
        .classes(tw().w_full())
        .on_change(move |state, text| *lens(state) = text);
}

/// The radius the look's sheet gives a menu's `part`.
fn menu_radius<S>(b: &Builder<'_, '_, S>, part: menu::Part, keys: &[SheetKey]) -> f32 {
    let look = b.look();
    let classes = look.sheet.resolve(part, keys, &look.tokens);
    f32::from(classes.paint_at(look.tokens.radius).radius.nw)
}

/// The box of a hand-built list: the menu look.
pub fn popup_box<S>(b: &Builder<'_, '_, S>) -> Tw {
    let look = b.look();
    let k = &look.tokens;
    tw().flex()
        .flex_col()
        .min_h_0()
        .bg(k.popover)
        .border(1.0)
        .border_color(k.border)
        .rounded_px(menu_radius(b, menu::Part::Content, &[]))
        .p_px(k.points(k.popup_padding))
        .text_color(k.popover_foreground)
        .shadow(k.shadow_md)
}

/// An item of a hand-built list: the menu item look.
pub fn popup_item<S>(b: &Builder<'_, '_, S>) -> Tw {
    let look = b.look();
    let menu = &&&&&&look.menu;
    let (fill, text) = (look.tokens.accent, look.tokens.accent_foreground);
    tw().px_px(menu.item_padding.x)
        .py_px(menu.item_padding.y)
        .rounded_px(menu_radius(
            b,
            menu::Part::Item,
            &[SheetKey::Variant(Variant::DEFAULT)],
        ))
        .sense_click()
        .hover(move |p| p.bg(fill).text_color(text))
}

/// Prints eggshell's `eggshell::input` trace (debug level) and every crate's
/// warnings: to the browser console on the web, to stderr natively.
pub fn trace_input() {
    struct Trace;

    impl log::Log for Trace {
        fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
            metadata.level() <= log::Level::Warn || metadata.target().starts_with("eggshell::input")
        }

        fn log(&self, record: &log::Record<'_>) {
            if !self.enabled(record.metadata()) {
                return;
            }
            let line = format!("[{}] {}", record.target(), record.args());
            #[cfg(target_arch = "wasm32")]
            eframe::web_sys::console::log_1(&line.into());
            #[cfg(not(target_arch = "wasm32"))]
            eprintln!("{line}");
        }

        fn flush(&self) {}
    }

    if log::set_boxed_logger(Box::new(Trace)).is_ok() {
        log::set_max_level(log::LevelFilter::Debug);
    }
}
