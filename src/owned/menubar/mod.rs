//! TODO(prose): a menu bar, after shadcn/ui's Menubar: a row of dropdown
//! menus that the pointer and the arrow keys move between while one is open.
//!
//! ```
//! use eggshell_ui::Builder;
//! use eggshell_ui::prelude::*;
//!
//! fn view(b: &mut Builder<'_, '_, ()>) {
//!     b.menubar("menubar").menus(|bar| {
//!         bar.menu("file", "File").items(|m| {
//!             m.item("new", "New").on_click(|_| {});
//!             m.separator();
//!             m.item("quit", "Quit").on_click(|_| {});
//!         });
//!         bar.menu("edit", "Edit").items(|m| {
//!             m.item("undo", "Undo").on_click(|_| {});
//!         });
//!     });
//! }
//! ```

#[cfg_attr(
    not(all(feature = "native-menubar", target_os = "macos")),
    allow(
        dead_code,
        reason = "the system menu bar's model is read only on macOS, and tested everywhere"
    )
)]
pub(crate) mod declared;
#[cfg(all(feature = "native-menubar", target_os = "macos"))]
mod native;

pub use declared::{DeclaredEntry, Items, MenuBar};

use egui::Role;
use egui::accesskit::Orientation;

use crate::contract::Variant;
use crate::overlay::{Distance, Nav};
use crate::owned::button::Face;
use crate::owned::menu::{self, MenuLink};
use crate::owned::options::{Options, Resolved};
use crate::owned::tipped;
use crate::rule::k;
use crate::sheet::{Sheet, when};
use crate::theme::ShadcnStyle;
use crate::{Builder, Key, NodeUi as _, tw};

/// TODO(prose): a menu bar's anatomy for the style's sheet: shadcn's
/// `menubar`. Its menus are dropdown menus drawn with these parts in place
/// of [`menu::Part`]'s, each part for its namesake.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Part {
    /// TODO(prose): the bar's box.
    Root,
    /// TODO(prose): a menu's trigger.
    Trigger,
    /// TODO(prose): the box of an open menu.
    Content,
    /// TODO(prose): an item that runs a handler.
    Item,
    /// TODO(prose): an item with a check mark.
    CheckboxItem,
    /// TODO(prose): the square a check or radio item keeps before its label.
    /// shadcn gives a radio item's its own slot, with the same classes.
    CheckboxItemIndicator,
    /// TODO(prose): an item with a dot.
    RadioItem,
    /// TODO(prose): a heading over a group of items.
    Label,
    /// TODO(prose): a line between groups.
    Separator,
    /// TODO(prose): the keys an item shows after its label.
    Shortcut,
    /// TODO(prose): an item that opens a submenu.
    SubTrigger,
    /// TODO(prose): the box of a submenu.
    SubContent,
}

impl crate::sheet::Part for Part {
    const SOURCE: &'static str = "menubar.tsx";

    fn slot(self) -> &'static str {
        match self {
            Self::Root => "menubar",
            Self::Trigger => "menubar-trigger",
            Self::Content => "menubar-content",
            Self::Item => "menubar-item",
            Self::CheckboxItem => "menubar-checkbox-item",
            Self::CheckboxItemIndicator => "menubar-checkbox-item-indicator",
            Self::RadioItem => "menubar-radio-item",
            Self::Label => "menubar-label",
            Self::Separator => "menubar-separator",
            Self::Shortcut => "menubar-shortcut",
            Self::SubTrigger => "menubar-sub-trigger",
            Self::SubContent => "menubar-sub-content",
        }
    }
}

impl From<menu::Part> for Part {
    fn from(part: menu::Part) -> Self {
        match part {
            menu::Part::Content => Self::Content,
            menu::Part::Item => Self::Item,
            menu::Part::CheckboxItem => Self::CheckboxItem,
            menu::Part::RadioItem => Self::RadioItem,
            menu::Part::ItemIndicator => Self::CheckboxItemIndicator,
            menu::Part::Label => Self::Label,
            menu::Part::Separator => Self::Separator,
            menu::Part::Shortcut => Self::Shortcut,
            menu::Part::SubTrigger => Self::SubTrigger,
            menu::Part::SubContent => Self::SubContent,
        }
    }
}

/// Writes the menu bar's recorded exceptions over its generated look.
///
/// Lyra's trigger is `py-[calc(--spacing(0.8))]` and Mira's
/// `rounded-[calc(var(--radius-md)-2px)] py-[calc(--spacing(0.85))]`
/// (`style-mira.css` 803), which the importer cannot map yet. shadcn's
/// trigger has no focus look (`outline-hidden`); it takes the controls'
/// keyboard focus ring. Its shortcut's text is the menu's
/// ([`shortcut_text`](crate::owned::menu::shortcut_text)). An item of the
/// default variant keeps the generated look, which names only the
/// destructive one; naming it says so.
pub(crate) fn write_exceptions(sheet: &mut Sheet, style: ShadcnStyle) {
    sheet.rule(Part::Trigger, |t| {
        let t = t.focus(|p| p.ring(k::focus.width).ring_color(k::focus.color));
        match style {
            #[cfg(feature = "style-vega")]
            ShadcnStyle::Vega => t,
            #[cfg(feature = "style-nova")]
            ShadcnStyle::Nova => t,
            #[cfg(feature = "style-maia")]
            ShadcnStyle::Maia => t,
            #[cfg(feature = "style-lyra")]
            ShadcnStyle::Lyra => t.py(0.8),
            #[cfg(feature = "style-mira")]
            ShadcnStyle::Mira => t.py(0.85).rounded_px(k::radius.md().offset(-2.0)),
            #[cfg(feature = "style-luma")]
            ShadcnStyle::Luma => t,
            #[cfg(feature = "style-sera")]
            ShadcnStyle::Sera => t,
            #[cfg(feature = "style-rhea")]
            ShadcnStyle::Rhea => t,
        }
    });
    sheet.rule(Part::Shortcut, |t| {
        crate::owned::menu::shortcut_text(t, style)
    });
    sheet.rule_when(Part::Item, when().variant(Variant::DEFAULT), |t| t);
}

/// Where a bar's menu opens: shadcn's `MenubarContent` defaults,
/// `sideOffset={8}` below the trigger and `alignOffset={-4}` along it.
const SIDE_OFFSET: f32 = 8.0;
const ALIGN_OFFSET: f32 = -4.0;

/// TODO(prose): adds [`menubar`](Self::menubar) to the builder.
pub trait Ext<'b, 'f, A> {
    /// TODO(prose): a menu bar under `key`. Add its menus with
    /// [`menus`](Chain::menus).
    fn menubar<'s, K: Key>(&'s mut self, key: K) -> Chain<'s, 'b, 'f, A, K>;
}

impl<'b, 'f, A: 'static> Ext<'b, 'f, A> for Builder<'b, 'f, A> {
    fn menubar<'s, K: Key>(&'s mut self, key: K) -> Chain<'s, 'b, 'f, A, K> {
        Chain {
            b: self,
            key,
            opts: Options::new(),
        }
    }
}

/// TODO(prose): a menu bar, after shadcn/ui's Menubar. Start one with
/// [`Ext::menubar`] and finish it with [`menus`](Self::menus).
///
/// The bar is one Tab stop: Left and Right move between its triggers, and
/// Enter, Space, Down or a click opens a menu, with the focus on its first
/// item. While a menu is open, the pointer on another trigger opens that
/// one, and Left and Right open the neighbouring menus; Esc closes the menu
/// and focuses its trigger. Assistive technology sees a `Role::MenuBar`,
/// named "Menu bar" unless [`named`](crate::owned::options::Configure::named), and each trigger as
/// a `Role::MenuItem`.
///
/// The bar takes no input of its own, so of the shared options it has only
/// [`Configure`](crate::owned::options::Configure)'s, which are the bar's box's; each menu's are its trigger's,
/// set on the chain [`Bar::menu`] returns.
///
/// ```html
/// <Menubar class="flex h-9 items-center gap-1 rounded-md border p-1 shadow-xs">
///   <MenubarMenu>
///     <MenubarTrigger class="rounded-sm px-2 py-1 text-sm font-medium hover:bg-muted aria-expanded:bg-muted">File</MenubarTrigger>
///     <MenubarContent align="start" alignOffset={-4} sideOffset={8}>…</MenubarContent>
///   </MenubarMenu>
/// </Menubar>
/// ```
#[must_use = "a menu bar is not added until you call `.menus(..)`"]
pub struct Chain<'s, 'b, 'f, A, K> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    opts: Options,
}

impl<A, K> crate::owned::options::sealed::HasOptions for Chain<'_, '_, '_, A, K> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A, K> crate::owned::options::Configure for Chain<'_, '_, '_, A, K> {}

/// The parts of a menu bar that are not nodes.
#[derive(Hash, Debug)]
enum Node {
    Link,
}

impl<'f, A: 'static, K: Key + Clone> Chain<'_, '_, 'f, A, K> {
    /// TODO(prose): adds the bar, with the menus `menus` adds with
    /// [`Bar::menu`], in order.
    #[track_caller]
    pub fn menus(self, menus: impl for<'m, 'c> FnOnce(&mut Bar<'m, 'c, 'f, A>)) {
        let Self { b, key, opts } = self;
        let link = b.menu_link((key.clone(), Node::Link));
        let slot = b.slot(&key);
        let bar = slot.id;
        let Resolved {
            name,
            classes,
            tooltip,
            ..
        } = opts.resolve(b, bar);
        // A node shows its role to assistive technology only if it senses.
        let own = tw().sense_hover();
        let classes = b.part(Part::Root, &[], own.merge(classes));
        b.div_in(&slot, classes, |b| menus(&mut Bar { b, link }))
            .role(Role::MenuBar)
            .named(name.unwrap_or_else(|| "Menu bar".to_owned()))
            .nav(Nav::Row)
            .draw(move |_, ui| {
                let id = tipped(ui, ui.node_response(), &tooltip).id;
                ui.ctx().accesskit_node_builder(id, |node| {
                    node.set_orientation(Orientation::Horizontal);
                });
            });
    }
}

impl<'f, A: 'static, K: Key + Clone> Chain<'_, '_, 'f, A, K> {
    /// Adds the bar with the menus `bar` declares, each item a
    /// [`command`](crate::owned::menu::Menu::command) item of the table.
    #[track_caller]
    pub fn show<M: Key + Clone, C: Key + Clone>(self, bar: &MenuBar<M, C>) {
        self.menus(|menus| bar.add_in_window(menus));
    }
}

/// Adds [`app_menubar`](Self::app_menubar) to the builder: the
/// `native-menubar` feature.
#[cfg(feature = "native-menubar")]
pub trait AppExt<'b, 'f, A> {
    /// The application's menu bar under `key`: the system menu bar on macOS,
    /// the in-window [`menubar`](Ext::menubar) elsewhere. Show it with
    /// [`show`](AppChain::show), or force the in-window bar with
    /// [`in_window`](AppChain::in_window).
    fn app_menubar<'s, K: Key>(&'s mut self, key: K) -> AppChain<'s, 'b, 'f, A, K>;
}

#[cfg(feature = "native-menubar")]
impl<'b, 'f, A: 'static> AppExt<'b, 'f, A> for Builder<'b, 'f, A> {
    fn app_menubar<'s, K: Key>(&'s mut self, key: K) -> AppChain<'s, 'b, 'f, A, K> {
        AppChain { b: self, key }
    }
}

/// The application's menu bar, before it is shown: the system menu bar on
/// macOS and the in-window bar elsewhere. It has no styling options, since
/// the system bar would ignore them; [`in_window`](Self::in_window) has.
///
/// On macOS the system bar has the app menu (About, the
/// [settings](Items::settings) item, Services, Hide, Hide Others, Show All,
/// Quit, which closes the root window so eframe's close path runs), the
/// declared menus and a Window menu (Minimize, Zoom), and an item's
/// shortcut is its key equivalent: the menu takes the chord before the window
/// does. A command bound to a chord those stock menus keep is reported as
/// [`SystemChord`](crate::Problem::SystemChord) on every platform.
#[cfg(feature = "native-menubar")]
#[must_use = "a menu bar is not added until you call `.show(..)`"]
pub struct AppChain<'s, 'b, 'f, A, K> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
}

#[cfg(feature = "native-menubar")]
impl<'s, 'b, 'f, A: 'static, K: Key + Clone> AppChain<'s, 'b, 'f, A, K> {
    /// The in-window bar on every platform, macOS included, with the
    /// in-window bar's options.
    pub fn in_window(self) -> Chain<'s, 'b, 'f, A, K> {
        self.b.menubar(self.key)
    }

    /// Shows the menus `bar` declares: in the system menu bar on macOS,
    /// adding no node, and as the in-window bar elsewhere.
    #[track_caller]
    pub fn show<M: Key + Clone, C: Key + Clone>(self, bar: &MenuBar<M, C>) {
        let shape = bar.shape();
        self.b.kept().with(|kept| kept.app_bar = Some(shape));
        if !cfg!(target_os = "macos") {
            self.in_window().show(bar);
        }
    }
}

/// The application's menu bar's part of a draw, at the dispatch: runs the
/// items chosen in the system bar (or by a test in its stead), reports
/// commands on chords the stock macOS menus keep and, on macOS, brings the
/// system bar's items up to date.
#[cfg(feature = "native-menubar")]
pub(crate) fn dispatch<A>(
    shell: &crate::Shell,
    tables: (&[crate::commands::Declared<A>], &[usize]),
    app: &mut A,
) {
    let (chosen, shape) = shell
        .kept
        .with(|kept| (std::mem::take(&mut kept.system_chosen), kept.app_bar.take()));
    run_chosen(shell, tables, shape.as_ref(), chosen, app);
    let Some(shape) = shape else {
        return;
    };
    report_system_chords(shell.ctx(), &shape, tables.0);
    #[cfg(feature = "driver")]
    {
        let model = live_model(shell, &shape, tables, app);
        shell.kept.with(|kept| kept.system_model = Some(model));
    }
    #[cfg(target_os = "macos")]
    native::dispatch(shell, &shape, tables, app);
}

/// The system bar's model of `shape`, its commands looked up in the live
/// tables as `app` has them now.
#[cfg(all(
    feature = "native-menubar",
    any(target_os = "macos", feature = "driver")
))]
fn live_model<A>(
    shell: &crate::Shell,
    shape: &declared::Shape,
    tables: (&[crate::commands::Declared<A>], &[usize]),
    app: &A,
) -> declared::Model {
    let enabled = |command: &crate::Command<A>| command.is_enabled(app, shell);
    let handled = |family, arg: &crate::entries::Arg| {
        crate::commands::find_live_entries(shell, tables, family)
            .is_some_and(|handler| handler.takes(arg))
    };
    shape.model(
        (|id| crate::commands::find_live(shell, tables, id), handled),
        (app, &enabled),
    )
}

/// Runs what `targets` name in the live tables, as clicks on their items in
/// the system menu bar: a disabled one does not run, nor an entry `shape`,
/// the bar as this frame declares it, no longer has.
#[cfg(feature = "native-menubar")]
fn run_chosen<A>(
    shell: &crate::Shell,
    tables: (&[crate::commands::Declared<A>], &[usize]),
    shape: Option<&declared::Shape>,
    targets: impl IntoIterator<Item = declared::Target>,
    app: &mut A,
) {
    for target in targets {
        match target {
            declared::Target::Command(id) => {
                if let Some(command) = crate::commands::find_live(shell, tables, id).cloned()
                    && command.is_enabled(app, shell)
                {
                    command.activate(id, app, shell);
                }
            }
            declared::Target::Entry { family, key } => {
                let Some(entry) = shape.and_then(|shape| shape.entry(family, key)) else {
                    continue;
                };
                if entry.enablement == crate::owned::Enablement::Disabled {
                    continue;
                }
                if let Some(handler) = crate::commands::find_live_entries(shell, tables, family)
                    .filter(|handler| handler.takes(&entry.arg))
                {
                    handler.run(app, &entry.arg);
                }
            }
        }
    }
}

#[cfg(feature = "native-menubar")]
fn report_system_chords<A>(
    ctx: &egui::Context,
    shape: &declared::Shape,
    declared: &[crate::commands::Declared<A>],
) {
    let settings = shape.settings();
    let own = declared.iter().filter_map(|table| match &table.table {
        crate::commands::Table::Own(table) => Some(table),
        crate::commands::Table::Lifted(_) => None,
    });
    for table in own {
        for (id, readable, command) in table.entries() {
            let elsewhere = settings.is_some_and(|settings| settings != id);
            for chord in command.get_shortcuts() {
                if let Some(item) = declared::system_chord(chord, elsewhere) {
                    crate::report::report(ctx, crate::Problem::SystemChord, Some(id), || {
                        format!(
                            "command {readable} is bound to {}, which the macOS menu bar keeps for {item}",
                            chord.format(&egui::ModifierNames::SYMBOLS, true)
                        )
                    });
                }
            }
        }
    }
}

/// TODO(prose): the menus of a menu bar, which the body of
/// [`Chain::menus`] adds.
pub struct Bar<'m, 'c, 'f, A> {
    b: &'m mut Builder<'c, 'f, A>,
    link: MenuLink,
}

impl<'f, A: 'static> Bar<'_, '_, 'f, A> {
    /// TODO(prose): the next menu of the bar, under `key`, its trigger
    /// showing `face`: the dropdown menu, linked to the bar and drawn as its
    /// trigger, which [`items`](menu::Chain::items) fills and adds.
    pub fn menu<K: Key + Clone>(
        &mut self,
        key: K,
        face: impl Into<Face>,
    ) -> menu::Chain<'_, 'f, A, K> {
        self.b
            .dropdown_menu(key, face)
            .linked(self.link)
            .trigger_of(Part::Trigger)
            .gap(Distance::new(SIDE_OFFSET))
            .shift(Distance::new(ALIGN_OFFSET))
    }
}
