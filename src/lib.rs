#![deny(missing_docs)]
#![cfg_attr(
    not(test),
    deny(
        clippy::panic,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented,
        clippy::panic_in_result_fn,
        clippy::unwrap_in_result,
        clippy::get_unwrap,
        clippy::string_slice,
        clippy::indexing_slicing,
        clippy::unchecked_time_subtraction,
        clippy::disallowed_macros,
        clippy::disallowed_methods,
        clippy::fn_params_excessive_bools
    )
)]
//! Eggshell: taffy lays out, egui draws and interacts.
//!
//! The application owns its state; every frame rebuilds the interface from
//! it in three phases:
//!
//! 1. **Build**: [`LayoutState::build`] walks the state with a nested
//!    [`Builder`] (`b.div(tw().flex().gap(2.0), |b| …)`, classes in Tailwind's
//!    vocabulary) and emits a taffy tree. An identified node carries a key
//!    path, which is its egui id, and the measure and draw closures declared
//!    where it is created.
//! 2. **Layout**: [`Built::layout`] has taffy solve every root (the page,
//!    scroll contents, overlays) to absolute rectangles.
//! 3. **Draw**: [`Placed::draw`] paints boxes and content, then opens a child
//!    [`egui::Ui`] per identified node and runs its draw closure with
//!    `&mut` the application.
//!
//! ```
//! use eggshell_ui::{Builder, LayoutState, SharedLook, tw};
//! use eggshell_ui::theme::{Palette, Shadcn, ShadcnStyle};
//!
//! struct App { count: u32 }
//!
//! fn view(b: &mut Builder<'_, '_, App>, app: &App) {
//!     b.div(tw().flex().items_center().gap(2.0).p(4.0), |b| {
//!         b.button("add", "Add").on_click(|app: &mut App| app.count += 1);
//!         b.text(tw(), format!("{} clicks", app.count));
//!     });
//! }
//!
//! // Kept across frames: what eggshell remembers between them.
//! let look = SharedLook::new(Shadcn::new(ShadcnStyle::Vega));
//! let mut layout = LayoutState::new(&look);
//! let mut app = App { count: 0 };
//! let ctx = egui::Context::default();
//! ctx.run_ui(Default::default(), |ui| {
//!     layout.build(ui.ctx(), |b| view(b, &app)).layout(ui.max_rect()).draw(&mut app, ui);
//! })
//! .drop_without_applying_deltas();
//! ```
//!
//! In an eframe app the frame's body is that one line, inside a
//! `CentralPanel`; the examples (`cargo xtask example`) all run this way.
//!
//! The example draws in Vega, shadcn's default style. Each of shadcn's styles
//! ([`ShadcnStyle`](theme::ShadcnStyle)) is its own cargo feature, and
//! `style-vega` is on by default. To ship another style without Vega, depend
//! on the crate with `default-features = false` and name the features you
//! keep, among them at least one `style-*`:
//!
//! ```toml
//! eggshell-ui = { version = "0.1", default-features = false, features = ["style-lyra", "fonts"] }
//! ```
//!
//! # What's in v0.1
//!
//! - **Layout** in Tailwind's vocabulary ([`Tw`], [`tw`]): flexbox and grid
//!   ([`Track`]), sizing, spacing, text ([`TextStyle`], line clamping,
//!   white space), and [`Builder::max_content_width`] for a size that
//!   depends on content. Keys ([`Key`]) give nodes stable identities.
//! - **Paint**: backgrounds, borders, corner radii, rings, shadows, opacity;
//!   `hover`, `active`, `focus`, `disabled` and `group-hover` variants
//!   ([`Tw::hover`], [`Tw::group_hover`]); colour transitions
//!   ([`Tw::transition`]) and layout slides ([`Tw::animate_layout`]).
//! - **Controls** ([`owned`]): button, toggle and toggle group, checkbox,
//!   switch, radio group, segmented control, slider, select, number field,
//!   progress bar, text field, separator, splitter, table, dropdown and
//!   context menus, and tooltips. Each of the others is a feature of its
//!   own, some on by default: dialog, alert dialog, sheet and popover
//!   (`dialog`); menubar; navigation menu; hover card; command palette,
//!   combobox and autosuggest (`command`); notifications (`notify`); tabs;
//!   accordion; tree and disclosure sections (`disclosure`); alert; badge
//!   and chip; skeleton; spinner; markdown; and forms.
//!   [`Builder::widget`] and [`Builder::custom`] host egui widgets
//!   and custom egui content.
//! - **Scroll containers** ([`scroll`], [`Builder::scroll`]): keyboard
//!   scrolling, overlay bars, edge fades, scroll requests.
//! - **Virtual lists** ([`vlist`], [`Builder::virtual_list`]): only the rows
//!   in and near the viewport are built, with measured or fixed row heights,
//!   scroll anchoring and `start_at_end`.
//! - **Regions** ([`Builder::region`]): content built after the layout
//!   around it, at the size it was given.
//! - **Collapsibles** ([`Builder::collapsible`]): content that opens and
//!   closes, its height (an accordion) or width (a sidebar) animated.
//! - **Overlays** ([`overlay`], [`Builder::overlay`]): popovers, menus and
//!   submenus, selects, tooltips, modal dialogs and sheets, placed against an
//!   anchor and kept on screen, with dismissal, focus entry and return, and
//!   arrow-key navigation ([`overlay::Nav`]: menu, listbox, grid).
//!   Dropdown menus, context menus and the menubar keep their open state
//!   themselves, as Radix's uncontrolled menus do; read it with
//!   [`Builder::menu_open`]. Dialogs, popovers and the other overlays are
//!   open as the application's [`Shown`](overlay::Shown) says.
//! - **Drag and drop** ([`NodeHandle::drag_source`],
//!   [`NodeHandle::drop_target`]), with drag previews, edge scrolling and
//!   files dragged in from outside the app.
//! - **Commands** ([`Commands`]): actions with titles, shortcuts and
//!   enablement, run from keys or menus.
//! - **The look** ([`Look`], [`contract`]): what every control is drawn from.
//!   The shadcn preset in [`theme`] ([`Shadcn`](theme::Shadcn),
//!   [`ShadcnStyle`](theme::ShadcnStyle)) fills it with shadcn/ui's styles
//!   and theme colors, light and dark; each style is a `style-*` feature.
//! - **Per-layout state** ([`Shell`]): scroll offsets, requests and the
//!   like of one [`LayoutState`], reached from a context or a draw closure.
//! - **Testing** ([`testing`]): headless layout queries, continuity checks
//!   of recorded frames, a `Driver` that clicks, types and presses keys by
//!   the node they aim at (the `driver` feature), and screenshots rendered
//!   in software (the `screenshots` feature).
//! - **The debug overlay** ([`DebugOverlay`](enum@DebugOverlay)): node outlines and frame timing.
//! - **The web**: the library and the examples build for
//!   `wasm32-unknown-unknown`.
//! - **Fonts and weights** ([`Weight`], [`Faces`]): the `font_*` weight
//!   classes and which face draws each, below.
//!
//! The design brief the library was built from is `docs/design.md`; the
//! overlay and drag-and-drop designs, with what was built, are
//! `docs/overlays.md` and `docs/dnd.md`.
//!
//! # Fonts and weights
//!
//! Text is drawn in the fonts registered with egui. eggshell always bundles
//! a symbol face, and its default `fonts` feature bundles Geist for the
//! shadcn preset. A weight is a class, as in Tailwind: [`Tw::font_normal`],
//! [`Tw::font_medium`], [`Tw::font_semibold`], [`Tw::font_bold`], or
//! [`Tw::font_weight`] with a [`Weight`]. It is inherited like the other
//! text classes.
//!
//! egui has no weights, so a layout's [`Look`]'s [`Faces`] name the
//! registered family that draws each weight of a family; a family is its own
//! normal face. A weight with no registered face is drawn by the nearest
//! lighter one that has one, never by a heavier or synthesised face, and a
//! debug build warns once when the look declares no face for it at all.
//!
//! ```
//! use eggshell_ui::{Faces, Weight, tw};
//! use egui::FontFamily;
//!
//! // Medium text drawn by a family the application registered as
//! // "inter-medium"; semibold and bold fall back to it.
//! let faces = Faces::default().with(
//!     FontFamily::Proportional,
//!     Weight::Medium,
//!     FontFamily::Name("inter-medium".into()),
//! );
//! # let _ = faces;
//! let heading = tw().font_semibold();
//! # let _ = heading;
//! ```
//!
//! The symbol face, a subset of DejaVu Sans with the modifier and editing
//! key glyphs (⌘, ⇧, ⌥) that egui's faces lack, is added last, at the
//! lowest priority, to the proportional family and to every family the
//! look's faces name, so those glyphs draw in every weight.
//!
//! The shadcn preset ([`theme::Shadcn`]) fills the faces itself: with the
//! default `fonts` feature it registers the bundled Geist at every weight.
//!
//! # Named classes and merge
//!
//! A [`Tw`] is a plain value, so a named set of classes is a function that
//! returns one. Name the small sets an interface repeats (`card`, `toolbar`,
//! `muted`) and compose them; a caller's overrides go on top with [`Tw::merge`], where the
//! later list wins property by property, as `cn()` with `tailwind-merge` does
//! in a web app: `padding` over `px` leaves the vertical padding alone.
//!
//! ```html
//! <div class="flex flex-col gap-2 p-4 rounded-lg border"></div>  <!-- card() -->
//! <div class="flex flex-col gap-2 p-4 rounded-lg border w-full px-2"></div>  <!-- card().merge(w-full px-2) -->
//! ```
//!
//! ```
//! use eggshell_ui::{Tw, tw};
//!
//! fn card() -> Tw {
//!     tw().flex().flex_col().gap(2.0).p(4.0).rounded_lg().border(1.0)
//! }
//!
//! let wide = card().merge(tw().w_full().px(2.0));
//! assert_eq!(
//!     wide.taffy_style(),
//!     tw().flex().flex_col().gap(2.0).p(4.0).rounded_lg().border(1.0).w_full().px(2.0).taffy_style()
//! );
//! ```
//!
//! A named set is a `fn`, not a `const`: the class methods are not `const fn`
//! (they are generic over their arguments and write through closures), so a
//! `const CARD: Tw` cannot be built. Calling the function is cheap.
//!
//! # Grids: striped rows
//!
//! A row stripe is not painted on the cells: each cell's background stops at
//! the column gap. As in CSS, give each striped row one more item that spans
//! every column (`col-span-full`) in that row, declared before the row's
//! cells so it is painted under them. The cells then need explicit places
//! (`col-start`, `row-start`), because auto-placement would treat the
//! stripe's row as full.
//!
//! ```html
//! <div class="grid grid-cols-[auto_1fr] gap-x-4">
//!   <div class="col-span-full row-start-2 rounded-md bg-muted"></div>
//!   <span class="col-start-1 row-start-1">Port</span><span class="col-start-2 row-start-1">COM3</span>
//!   <span class="col-start-1 row-start-2">Baud</span><span class="col-start-2 row-start-2">115200</span>
//! </div>
//! ```
//!
//! ```
//! use eggshell_ui::testing::Headless;
//! use eggshell_ui::{Builder, Track, tw};
//! use egui::{Color32, vec2};
//!
//! const ROWS: [(&str, &str); 3] = [("Port", "COM3"), ("Baud", "115200"), ("Parity", "None")];
//!
//! fn striped(b: &mut Builder<'_, '_, ()>, _: &()) {
//!     let columns = [Track::auto(), Track::fr(1.0)];
//!     b.div_with_key("table", tw().grid().grid_cols_tracks(&columns).gap_x(4.0).w_px(240.0), |b| {
//!         for (index, (key, value)) in ROWS.into_iter().enumerate() {
//!             let row = index as i16 + 1;
//!             if index % 2 == 1 {
//!                 let stripe = tw().col_span_full().row_start(row).rounded_md();
//!                 b.div_with_key(("stripe", index), stripe.bg(Color32::from_gray(240)), |_| {});
//!             }
//!             b.text_with_key(("key", index), tw().col_start(1).row_start(row), key);
//!             b.text_with_key(("value", index), tw().col_start(2).row_start(row), value);
//!         }
//!     });
//! }
//!
//! let placed = Headless::new(vec2(300.0, 200.0)).layout(&(), striped);
//! let table = placed.at("table");
//! let (stripe, key, value) = (
//!     table.at(("stripe", 1_usize)).rect(),
//!     table.at(("key", 1_usize)).rect(),
//!     table.at(("value", 1_usize)).rect(),
//! );
//! assert!(value.left() > key.right(), "the row has a column gap");
//! // The stripe runs from the first cell to the last, across the gap.
//! assert_eq!((stripe.left(), stripe.right()), (key.left(), table.rect().right()));
//! assert_eq!((stripe.top(), stripe.bottom()), (key.top(), key.bottom()));
//! ```
//!
//! # Controls
//!
//! The owned controls are chained builders that start from the builder and
//! end in a call that adds them and says what the user's input changes.
//! Options come first. A control left without its terminating call is not
//! added, and `#[must_use]` makes that a warning.
//!
//! Every control that holds a value is built with the value it shows, and its
//! terminator is `on_change`, which receives the value the user chose: the
//! application stores it, and the next frame shows it. A checkbox or switch
//! over a `bool` needs nothing more; over another two-valued type it names
//! the values. Hooks come before the terminator: `on_response` on every
//! control, and `when_submitted` and `when_blurred` on a text field and a
//! number field.
//!
//! ```
//! use eggshell_ui::prelude::*;
//!
//! #[derive(Hash, Debug)]
//! enum Part { Save, Terms, Volume }
//!
//! struct App { saves: u32, terms: bool, volume: f64 }
//!
//! fn view(b: &mut Builder<'_, '_, App>, app: &App) {
//!     b.button(Part::Save, "Save").tooltip("Save the form").on_click(|app| app.saves += 1);
//!     b.checkbox(Part::Terms, "I agree", app.terms).on_change(|app, terms| app.terms = terms);
//!     b.slider(Part::Volume, app.volume, 0.0..=1.0).on_change(|app, volume| app.volume = volume);
//! }
//! ```
//!
//! A two-valued enum works the same way:
//!
//! ```
//! use eggshell_ui::Builder;
//!
//! #[derive(Clone, Copy, PartialEq)]
//! enum Mode { Light, Dark }
//!
//! struct App { mode: Mode, name: String }
//!
//! fn view(b: &mut Builder<'_, '_, App>, app: &App) {
//!     b.switch("dark", "Dark mode", app.mode)
//!         .values(Mode::Light, Mode::Dark)
//!         .on_change(|app, mode| app.mode = mode);
//!     b.text_field("name", &app.name)
//!         .when_submitted(|app| println!("hello {}", app.name))
//!         .on_change(|app, name| app.name = name);
//! }
//! ```
//!
//! A radio group, a segmented control or a select takes its options as any
//! iterator of things that convert to a [`Choice`](owned::choice::Choice) (see
//! [`IntoChoice`](owned::choice::IntoChoice)), so the options need not be collected
//! into a `Vec` each frame. A value that is `Display`, a reference to one, a
//! pair, a triple with an icon and a `Choice` (for a tooltip or a disabled
//! option) all do:
//!
//! ```
//! use std::fmt;
//! use eggshell_ui::Builder;
//! use eggshell_ui::owned::{choice::Choice, Enablement};
//!
//! #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
//! enum Unit { Metric, Imperial }
//!
//! impl fmt::Display for Unit {
//!     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//!         write!(f, "{self:?}")
//!     }
//! }
//!
//! impl Unit {
//!     const ALL: &[Self] = &[Self::Metric, Self::Imperial];
//! }
//!
//! struct App { unit: Unit }
//!
//! fn view(b: &mut Builder<'_, '_, App>, app: &App) {
//!     // `&T` with `T: Display`, labelled by its `Display`
//!     b.radio_group("radio", app.unit, Unit::ALL)
//!         .on_change(|app, unit| app.unit = unit);
//!     // `(value, label)`
//!     b.segmented("seg", app.unit, [(Unit::Metric, "Metric"), (Unit::Imperial, "Imperial")])
//!         .on_change(|app, unit| app.unit = unit);
//!     // `Choice`: a tooltip, an icon, a disabled option
//!     b.select(
//!         "select",
//!         app.unit,
//!         [
//!             Choice::new(Unit::Metric, "Metric").tooltip("Kilometres"),
//!             Choice::new(Unit::Imperial, "Imperial").enablement(Enablement::Disabled),
//!         ],
//!     )
//!     .on_change(|app, unit| app.unit = unit);
//! }
//! ```
//!
//! # Differences from CSS
//!
//! egui paints shapes one at a time into rectangular clip rects, so three
//! things CSS does are missing or partial:
//!
//! - **No backdrop blur.** What is behind a layer cannot be blurred.
//! - **Rounded clipping only for whole fills.** `overflow_hidden` clips a
//!   subtree to the node's rectangle. Where the node is rounded, a background
//!   or an image that covers one of its corners (the corner and the arc's
//!   centre) is rounded there, with the inner radius, the outer one less the
//!   border, as a whole number. Text, borders, rings, egui widgets, and fills
//!   that cover only part of a corner, such as a row scrolled halfway past
//!   it, keep the square clip (#656).
//! - **No group opacity.** `opacity` and a colour's alpha fade each shape on its
//!   own, so overlapping shapes show through one another where CSS would fade
//!   the composited subtree. Disabled looks therefore pre-blend each colour
//!   against the opaque surface it sits on
//!   ([`Colors::faded_over`](contract::Colors::faded_over)) and are never
//!   translucent.

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

mod actions;
mod align;
mod builder;
mod clicks;
mod clipboard;
mod collapse;
mod commands;
mod continuity;
pub mod contract;
mod debug;
mod dismiss;
mod dnd;
mod draw;
mod egui_look;
mod entries;
mod finger;
mod finite;
mod focus;
mod hover;
pub mod icons;
mod ink;
mod input_trace;
#[cfg(feature = "inspect")]
mod inspect;
mod intent;
mod kept;
mod key;
pub mod layout;
mod layout_tree;
mod long_press;
mod measure;
mod members;
mod mount;
mod nav;
mod nodes;
mod origin;
pub mod overlay;
mod overlay_chain;
mod overlay_input;
pub mod owned;
mod pipeline;
mod plane;
pub mod prelude;
mod presence;
pub mod prim;
pub mod refine;
mod region;
mod relation;
mod report;
mod roots;
mod rounded_clip;
mod roving;
pub mod rule;
pub mod scroll;
mod scroll_keys;
mod shadow_corners;
pub mod sheet;
mod shell;
#[rustfmt::skip]
mod sheets;
mod sizing;
mod spans;
mod stack;
mod symbols;
mod sync;
mod tab_order;
mod tab_start;
pub mod testing;
pub mod theme;
#[cfg(all(
    feature = "screenshots",
    not(any(target_os = "linux", target_os = "macos", target_os = "windows"))
))]
compile_error!("the `screenshots` feature renders on Linux, macOS and Windows only");
#[cfg(all(
    feature = "window-shots",
    not(any(target_os = "linux", target_os = "macos", target_os = "windows"))
))]
compile_error!("the `window-shots` feature paints on Linux, macOS and Windows only");
mod text;
mod text_rows;
mod text_select;
mod tiling;
mod touch_cancel;
mod touch_path;
mod transition;
mod trigger_group;
mod tw;
pub mod vlist;
pub mod web;
pub mod widget;
pub mod window;
#[cfg(all(
    feature = "window-shots",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
mod window_shot;

pub use align::Align;
pub use builder::{
    AnyNode, Builder, Clickable, Current, DragSource, NavGroup, NodeHandle, SpansHandle,
};
pub use clicks::DOUBLE_CLICK;
pub use clipboard::{Clipboard, ClipboardError, ClipboardReply, ClipboardSource, Paste, Via};
pub use collapse::{CollapseAxis, CollapsibleChain, Flight};
pub use commands::{Chord, Command, CommandState, Commands, InText, PasteCommand, TextEdit};
pub use contract::{Look, Tone, WindowFocus};
pub use debug::DebugOverlay;
pub use dnd::{
    DragCanceled, DragEnd, DragImage, DragOver, DraggedFile, DraggedFiles, Dragging, Dropped,
    EdgeBand, EdgeScroll, ScrollSpeed, insertion_index,
};
pub use draw::NodeUi;
pub use entries::{Entries, EntryCommand};
pub use key::{Key, child_id};
pub use measure::Measure;
pub use mount::MountChain;
pub use origin::FocusOrigin;
pub use overlay::{Boundary, Distance, InsetBoundary};
pub use overlay_input::Blur;
pub use pipeline::{Built, LayoutState, NodeKind, Placed, PlacedNode, SharedLook};
pub use prim::{Icon, SwappingIcon, TurningIcon};
pub use region::RegionInfo;
pub(crate) use report::report;
pub use report::{Problem, Report};
pub use roots::OverlayRef;
pub use shell::{Shell, ShellExt};
pub use sizing::Width;
pub use spans::{Links, NoLinks, Span, Spans};
/// The taffy eggshell lays out with, re-exported so that its types match
/// eggshell's without a `taffy` dependency at the same version.
pub use taffy;
pub use text::{
    Face, Faces, FontStyle, Leading, TextAlign, TextCase, TextClasses, TextDecoration, TextSpec,
    TextStyle, Tracking, Weight, WhiteSpace,
};
pub use tw::{
    Angle, Aria, BoxPaint, BoxState, Easing, Match, Mirror, Opacity, Origin, Paint, Progress,
    Reserve, Ring, RingPlacement, Sides, Source, Track, Tw, tw,
};
#[cfg(feature = "inspect")]
pub use tw::{Property, Step, Why};
