//! The tree: rows of folders and files, after AI Elements' File Tree
//! (`file-tree.tsx`), where the whole row is the button.
//!
//! A [`tree`](TreeExt::tree) is one Tab stop. Up and Down move the focus
//! between the rows shown, Home and End to the first and last; Right opens a
//! closed folder or moves into an open one, Left closes an open folder or
//! moves to the row's folder. AI Elements has none of these keys.
//!
//! ```
//! use eggshell_ui::overlay::Shown;
//! use eggshell_ui::{Builder, tw};
//! use eggshell_ui::prelude::*;
//!
//! struct App { src: Shown, selected: Option<&'static str> }
//!
//! fn view<'f>(b: &mut Builder<'_, 'f, App>, app: &'f App) {
//!     b.tree("files").named("Files").children(|t| {
//!         t.folder("src", "src", app.src)
//!             .on_change(|app: &mut App, shown| app.src = shown)
//!             .children(|t| {
//!                 t.file("main.rs", "main.rs")
//!                     .selected(app.selected == Some("main.rs"))
//!                     .on_select(|app: &mut App| app.selected = Some("main.rs"))
//!                     .add();
//!             });
//!         t.file("Cargo.toml", "Cargo.toml")
//!             .on_select(|app: &mut App| app.selected = Some("Cargo.toml"))
//!             .add();
//!     });
//! }
//! ```

use std::cell::Cell;
use std::rc::Rc;

use egui::{Context, Id, Key as Pressed, Modifiers, Role};

use crate::overlay::{Nav, Shown};
use crate::owned::options::{Interactive, Options, Resolved};
use crate::owned::{Enablement, Mark, OnResponse, hooked};
use crate::roving::{self, TreeLink};
use crate::sheet::Key as SheetKey;
use crate::{Builder, Icon, Key, NodeUi as _, Tw, tw};

use super::{ChangeFn, NoHandler, OnChange, toggled, turned};

/// TODO(prose): a tree's anatomy for the style's sheet, as AI Elements'
/// `file-tree.tsx` draws it.
///
/// TODO(prose): the keys its rules see: `aria-expanded` on an open
/// folder's row and chevron, `aria-selected` on the selected row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum FileTreePart {
    /// TODO(prose): the tree's box.
    Root,
    /// TODO(prose): the box inside it that holds the rows.
    Content,
    /// TODO(prose): a folder's row.
    Folder,
    /// TODO(prose): a folder's chevron, which turns as it opens.
    Chevron,
    /// TODO(prose): a folder's icon and name.
    Label,
    /// TODO(prose): a folder's icon.
    FolderIcon,
    /// TODO(prose): an open folder's rows, under it.
    Group,
    /// TODO(prose): a file's row.
    File,
    /// TODO(prose): the room a file's row leaves where a folder's chevron is.
    Spacer,
    /// TODO(prose): a file's icon.
    FileIcon,
    /// TODO(prose): any row's icon, under its own part.
    Icon,
    /// TODO(prose): any row's name.
    Name,
}

impl crate::sheet::Part for FileTreePart {
    const SOURCE: &'static str = "file-tree.tsx";

    fn slot(self) -> &'static str {
        match self {
            Self::Root => "file-tree",
            Self::Content => "file-tree-content",
            Self::Folder => "file-tree-folder",
            Self::Chevron => "file-tree-chevron",
            Self::Label => "file-tree-label",
            Self::FolderIcon => "file-tree-folder-icon",
            Self::Group => "file-tree-group",
            Self::File => "file-tree-file",
            Self::Spacer => "file-tree-spacer",
            Self::FileIcon => "file-tree-file-icon",
            Self::Icon => "file-tree-icon",
            Self::Name => "file-tree-name",
        }
    }
}

/// Writes the tree's recorded exception over its generated look: AI
/// Elements' rows have no focus look of their own, and the browser outlines
/// a focused folder with its rows. A row takes the controls' keyboard focus
/// ring, around itself alone.
pub(crate) fn write_tree_exceptions(sheet: &mut crate::sheet::Sheet) {
    use crate::rule::k;
    for row in [FileTreePart::Folder, FileTreePart::File] {
        sheet.rule(row, |t| {
            t.focus(|p| p.ring(k::focus.width).ring_color(k::focus.color))
        });
    }
}

/// TODO(prose): adds [`tree`](Self::tree) to the builder.
pub trait TreeExt<'b, 'f, A> {
    /// TODO(prose): a tree, announced as a [`Tree`](Role::Tree) named with
    /// [`named`](crate::owned::options::Configure::named). It is built by
    /// [`children`](TreeChain::children).
    fn tree<'s, K: Key>(&'s mut self, key: K) -> TreeChain<'s, 'b, 'f, A, K>;
}

impl<'b, 'f, A: 'static> TreeExt<'b, 'f, A> for Builder<'b, 'f, A> {
    fn tree<'s, K: Key>(&'s mut self, key: K) -> TreeChain<'s, 'b, 'f, A, K> {
        TreeChain {
            b: self,
            key,
            opts: Options::new(),
        }
    }
}

/// TODO(prose): a tree: see [`TreeExt::tree`]. Of the shared options it has
/// [`Configure`](crate::owned::options::Configure)'s, which are the tree box's.
#[must_use = "a tree is built by `.children(..)`"]
pub struct TreeChain<'s, 'b, 'f, A, K> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    opts: Options,
}

impl<A, K> crate::owned::options::sealed::HasOptions for TreeChain<'_, '_, '_, A, K> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A, K> crate::owned::options::Configure for TreeChain<'_, '_, '_, A, K> {}

impl<'f, A: 'static, K: Key> TreeChain<'_, '_, 'f, A, K> {
    /// TODO(prose): builds the tree; `rows` adds its top rows in order.
    #[track_caller]
    pub fn children(self, rows: impl FnOnce(&mut Tree<'_, '_, 'f, A>)) {
        let Self { b, key, opts } = self;
        let slot = b.slot(&key);
        let Resolved { name, classes, .. } = opts.resolve(b, slot.id);
        let root = b.part(
            FileTreePart::Root,
            &[],
            tw().flex().flex_col().merge(classes),
        );
        let content = b.part(FileTreePart::Content, &[], tw().flex().flex_col());
        let count = Rc::new(Cell::new(0));
        let counted = Rc::clone(&count);
        b.div_in(&slot, root, |b| {
            b.div(content, |b| {
                rows(&mut Tree {
                    b,
                    level: 0,
                    parent: None,
                    count: counted,
                });
            });
        })
        .group_of(Role::Tree, name)
        .nav(Nav::Tree)
        .draw(sized_set(slot.id, count));
    }
}

/// Sets the number of rows in the tree or group `id` holds, once they are
/// built.
fn sized_set<A>(id: Id, count: Rc<Cell<usize>>) -> impl FnOnce(&mut A, &mut egui::Ui) + 'static {
    move |_, ui| {
        ui.ctx()
            .accesskit_node_builder(id, |node| node.set_size_of_set(count.get()));
    }
}

/// TODO(prose): adds a tree's rows at one level: see [`folder`](Self::folder)
/// and [`file`](Self::file).
pub struct Tree<'t, 'b, 'f, A> {
    b: &'t mut Builder<'b, 'f, A>,
    /// How deep the rows are: 0 for the tree's own.
    level: usize,
    /// The row of the folder these rows are in.
    parent: Option<Id>,
    /// How many rows are added here.
    count: Rc<Cell<usize>>,
}

/// Where a row is in its tree.
#[derive(Clone, Copy)]
struct Place {
    level: usize,
    position: usize,
    parent: Option<Id>,
}

impl<'f, A: 'static> Tree<'_, '_, 'f, A> {
    /// The place of the next row added here, counted.
    fn place(&mut self) -> Place {
        let position = self.count.get();
        self.count.set(position + 1);
        Place {
            level: self.level,
            position,
            parent: self.parent,
        }
    }

    /// TODO(prose): a folder named `name`, open as `shown` says. It is built
    /// by [`children`](FolderChain::children) once it has an
    /// [`on_change`](FolderChain::on_change).
    pub fn folder<K: Key>(
        &mut self,
        key: K,
        name: impl Into<String>,
        shown: Shown,
    ) -> FolderChain<'_, 'f, A, K, NoHandler> {
        FolderChain {
            row: RowChain::new(name.into()),
            key,
            level: self.level,
            shown,
            on_change: NoHandler,
            tree: self,
        }
    }

    /// TODO(prose): a file named `name`. It is added by
    /// [`add`](FileChain::add).
    pub fn file<K: Key>(&mut self, key: K, name: impl Into<String>) -> FileChain<'_, 'f, A, K> {
        let icon = self.b.look().disclosure.file.clone();
        FileChain {
            row: RowChain::new(name.into()),
            key,
            icon,
            tree: self,
        }
    }
}

/// What a click, Enter or Space on a row runs.
type OnSelect<A> = Rc<dyn Fn(&mut A)>;

/// What a row of either kind is given.
struct RowChain<A> {
    name: String,
    selected: Mark,
    on_select: Option<OnSelect<A>>,
    opts: Options,
    on_response: OnResponse<A>,
}

impl<A> RowChain<A> {
    fn new(name: String) -> Self {
        Self {
            name,
            selected: Mark::Off,
            on_select: None,
            opts: Options::new(),
            on_response: OnResponse::default(),
        }
    }
}

/// TODO(prose): a folder: see [`Tree::folder`].
///
/// Its shared options, from [`Configure`](crate::owned::options::Configure), [`Interactive`](crate::owned::options::Interactive) and [`Respond`](crate::owned::options::Respond),
/// are its row's: [`named`](crate::owned::options::Configure::named) names the row in place of
/// the name it shows.
#[must_use = "a folder is built by `.on_change(..).children(..)`"]
pub struct FolderChain<'t, 'f, A, K, H> {
    tree: &'t mut dyn TreeRows<'f, A>,
    row: RowChain<A>,
    key: K,
    level: usize,
    shown: Shown,
    on_change: H,
}

/// TODO(prose): a file: see [`Tree::file`]. Its shared options are its
/// row's, as a folder's are.
#[must_use = "a file is added by `.add()`"]
pub struct FileChain<'t, 'f, A, K> {
    tree: &'t mut dyn TreeRows<'f, A>,
    row: RowChain<A>,
    key: K,
    icon: Icon,
}

/// A tree's rows at one level, as a row's chain builds into them.
trait TreeRows<'f, A> {
    fn builder(&mut self) -> Builder<'_, 'f, A>;
    fn place(&mut self) -> Place;
}

impl<'f, A: 'static> TreeRows<'f, A> for Tree<'_, '_, 'f, A> {
    fn builder(&mut self) -> Builder<'_, 'f, A> {
        self.b.reborrow()
    }

    fn place(&mut self) -> Place {
        Tree::place(self)
    }
}

macro_rules! row_options {
    ($chain:ident < $($p:tt),* >) => {
        impl<$($p),*> crate::owned::options::sealed::HasOptions for $chain<'_, '_, $($p),*> {
            fn options(&mut self) -> &mut Options {
                &mut self.row.opts
            }
        }

        impl<$($p),*> crate::owned::options::Configure for $chain<'_, '_, $($p),*> {}

        impl<$($p),*> Interactive for $chain<'_, '_, $($p),*> {}

        impl<$($p),*> crate::owned::options::sealed::HasResponses for $chain<'_, '_, $($p),*> {
            type App = A;

            fn responses(&mut self) -> &mut OnResponse<A> {
                &mut self.row.on_response
            }
        }

        impl<$($p),*> $chain<'_, '_, $($p),*> {
            /// TODO(prose): whether the row is the tree's selected one: it
            /// is drawn `bg-muted`, announced as selected, and is the
            /// tree's Tab stop while the focus is elsewhere.
            pub fn selected(mut self, selected: bool) -> Self {
                self.row.selected = Mark::from(selected);
                self
            }

            /// TODO(prose): `on_select` runs when the row is clicked, or
            /// Enter or Space is pressed on it.
            pub fn on_select(mut self, on_select: impl Fn(&mut A) + 'static) -> Self {
                self.row.on_select = Some(Rc::new(on_select));
                self
            }
        }
    };
}

row_options!(FolderChain<A, K, H>);
row_options!(FileChain<A, K>);

impl<'t, 'f, A: 'static, K: Key> FolderChain<'t, 'f, A, K, NoHandler> {
    /// TODO(prose): `on_change` runs with the state a click, Enter or Space
    /// on the row asks for, and Right on a closed folder or Left on an open
    /// one. The open state is the app's.
    pub fn on_change(
        self,
        on_change: impl Fn(&mut A, Shown) + 'static,
    ) -> FolderChain<'t, 'f, A, K, OnChange<A>> {
        self.on_change_with(move |app, _, shown| on_change(app, shown))
    }

    /// Like [`on_change`](Self::on_change), with a handler that also gets
    /// the egui context.
    pub fn on_change_with(
        self,
        on_change: impl Fn(&mut A, &Context, Shown) + 'static,
    ) -> FolderChain<'t, 'f, A, K, OnChange<A>> {
        FolderChain {
            tree: self.tree,
            row: self.row,
            key: self.key,
            level: self.level,
            shown: self.shown,
            on_change: OnChange(Rc::new(on_change)),
        }
    }
}

impl<'f, A: 'static, K: Key> FolderChain<'_, 'f, A, K, OnChange<A>> {
    /// TODO(prose): builds the folder; `rows` adds the rows in it, which are
    /// built only while it is open.
    #[track_caller]
    pub fn children(self, rows: impl FnOnce(&mut Tree<'_, '_, 'f, A>)) {
        let Self {
            tree,
            row,
            key,
            level,
            shown,
            on_change: OnChange(on_change),
        } = self;
        let place = tree.place();
        let mut b = tree.builder();
        let slot = b.slot(&key);
        let row_id = crate::child_id(slot.id, Node::Row);
        let look = b.look().disclosure.clone();
        let branch = Branch::Folder { shown, on_change };
        b.div_in(&slot, tw().flex().flex_col(), |b| {
            let chevron = b.part(FileTreePart::Chevron, &row_keys(Mark::Off, &branch), tw());
            let label = b.part(FileTreePart::Label, &[], tw());
            let icon = b.part_over(
                (FileTreePart::Icon, &[]),
                FileTreePart::FolderIcon,
                &[],
                tw(),
            );
            let name = b.part(FileTreePart::Name, &[], tw());
            let classes = b.part(FileTreePart::Folder, &row_keys(row.selected, &branch), tw());
            let shown_name = row.name.clone();
            build_row(b, Node::Row, classes, (row, place, branch), |b| {
                let open = turned(b.ctx(), row_id.with("chevron"), &chevron, shown);
                b.icon(chevron, look.tree.at(open));
                b.div(label, |b| {
                    b.icon(icon, look.folder.at(shown));
                    b.text(name, shown_name);
                });
            });
            if shown.is_open() {
                let group = b.part(FileTreePart::Group, &[], tw().flex().flex_col());
                let count = Rc::new(Cell::new(0));
                let counted = Rc::clone(&count);
                let group_id = b.id_of(Node::Group);
                let slot = b.internal_slot(&Node::Group);
                b.div_in(&slot, group, |b| {
                    rows(&mut Tree {
                        b,
                        level: level + 1,
                        parent: Some(row_id),
                        count: counted,
                    });
                })
                .group_of(Role::Group, None)
                .accessibility_parent(row_id)
                .draw(sized_set(group_id, count));
            }
        });
    }
}

impl<'f, A: 'static, K: Key> FileChain<'_, 'f, A, K> {
    /// TODO(prose): draws the file with `icon` in place of the style's.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = icon;
        self
    }

    /// TODO(prose): adds the file.
    #[track_caller]
    pub fn add(self) {
        let Self {
            tree,
            row,
            key,
            icon,
        } = self;
        let place = tree.place();
        let mut b = tree.builder();
        let spacer = b.part(FileTreePart::Spacer, &[], tw());
        let icon_classes =
            b.part_over((FileTreePart::Icon, &[]), FileTreePart::FileIcon, &[], tw());
        let name = b.part(FileTreePart::Name, &[], tw());
        let branch = Branch::Leaf;
        let classes = b.part(FileTreePart::File, &row_keys(row.selected, &branch), tw());
        let shown_name = row.name.clone();
        build_row(&mut b, key, classes, (row, place, branch), |b| {
            b.div(spacer, |_| {});
            b.icon(icon_classes, icon);
            b.text(name, shown_name);
        });
    }
}

/// The nodes of a folder, under its key.
#[derive(Clone, Copy, Debug, Hash)]
enum Node {
    Row,
    Group,
}

/// Whether a row holds rows, and what opens and closes them.
enum Branch<A> {
    /// A file.
    Leaf,
    /// A folder, open as `shown` says.
    Folder {
        shown: Shown,
        on_change: ChangeFn<A>,
    },
}

impl<A> Branch<A> {
    fn link(&self, parent: Option<Id>) -> TreeLink {
        let branch = match self {
            Self::Leaf => roving::Branch::Leaf,
            Self::Folder { shown, .. } => roving::Branch::Folder(*shown),
        };
        TreeLink { parent, branch }
    }
}

/// The keys of a row whose selection is `selected`, in `branch`.
fn row_keys<A>(selected: Mark, branch: &Branch<A>) -> Vec<SheetKey> {
    let mut keys = Vec::new();
    if selected == Mark::On {
        keys.push(SheetKey::Aria(crate::Aria::Selected));
    }
    if matches!(branch, Branch::Folder { shown, .. } if shown.is_open()) {
        keys.push(SheetKey::Aria(crate::Aria::Expanded));
    }
    keys
}

/// Builds a row keyed `key` with `face` inside: a [`TreeItem`](Role::TreeItem)
/// at its place, which a click, Enter or Space selects, and a folder's also
/// opens or closes.
#[track_caller]
fn build_row<'f, A: 'static, K: Key>(
    b: &mut Builder<'_, 'f, A>,
    key: K,
    classes: Tw,
    (row, place, branch): (RowChain<A>, Place, Branch<A>),
    face: impl FnOnce(&mut Builder<'_, 'f, A>),
) {
    let RowChain {
        name: shown_name,
        selected,
        on_select,
        opts,
        on_response,
    } = row;
    let slot = b.slot(&key);
    let Resolved {
        name,
        classes: own,
        enablement,
        tooltip,
        autofocus,
        ..
    } = opts.resolve(b, slot.id);
    let sense = enablement.apply(tw().sense_click());
    let handle = b
        .div_in(&slot, sense.merge(classes).merge(own), face)
        .role(Role::TreeItem)
        .named(name.unwrap_or(shown_name))
        .open_focus(autofocus.open_focus());
    let handle = handle.tree_row(branch.link(place.parent));
    let handle = match &branch {
        Branch::Folder { shown, .. } => handle.expanded(shown.is_open()),
        Branch::Leaf => handle,
    };
    let handle = match selected {
        Mark::On => handle.selected(Mark::On),
        Mark::Off => handle,
    };
    let branch = Rc::new(branch);
    let keyed = Rc::clone(&branch);
    let handle = handle
        .draw(move |app, ui| {
            let id = ui.node_response().id;
            ui.ctx().accesskit_node_builder(id, |node| {
                node.set_level(place.level);
                node.set_position_in_set(place.position);
            });
            if let Branch::Folder { shown, on_change } = &*keyed
                && let Some(to) = take_turn(ui, *shown)
            {
                on_change(app, ui.ctx(), to);
            }
        })
        .draw(hooked(tooltip, autofocus, on_response));
    if enablement == Enablement::Enabled {
        handle.clickable().on_click_with(move |app: &mut A, ctx| {
            if let Some(on_select) = on_select {
                on_select(app);
            }
            if let Branch::Folder {
                shown, on_change, ..
            } = &*branch
            {
                on_change(app, ctx, toggled(*shown));
            }
        });
    }
}

/// What the focused folder row of `ui`, open as `shown` says, asks for
/// this frame: Right opens it, Left closes it. The key is taken, so that
/// nothing scrolls with it; the tree moves the focus with the others.
fn take_turn(ui: &egui::Ui, shown: Shown) -> Option<Shown> {
    if !ui.node_response().has_focus() {
        return None;
    }
    let (key, to) = match shown {
        Shown::Closed => (Pressed::ArrowRight, Shown::Open),
        Shown::Open => (Pressed::ArrowLeft, Shown::Closed),
    };
    ui.ctx()
        .input_mut(|input| input.consume_key(Modifiers::NONE, key))
        .then_some(to)
}
