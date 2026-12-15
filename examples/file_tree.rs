//! A file tree, as AI Elements' File Tree: two folders and a file.
//!
//! Click a row to select it; a folder's row also opens or closes it. Tab
//! moves the focus into the tree, onto the selected row, and the arrows move
//! it: Up and Down between the rows shown, Home and End to the first and
//! last, Right opens a folder or moves into it, Left closes it or moves to
//! the row's folder. Enter and Space click the focused row.
//!
//! F12 toggles the layout debug overlay and its frame-timing readout.

use eggshell_examples::common;

use eggshell_ui::overlay::Shown;
use eggshell_ui::prelude::*;
use eggshell_ui::{Builder, tw};

/// The folders and their files, by path.
pub const FOLDERS: [(&str, &[&str]); 2] = [
    ("src", &["src/main.rs", "src/lib.rs"]),
    ("tests", &["tests/it.rs"]),
];

/// The file at the top level.
pub const TOP: &str = "Cargo.toml";

pub struct State {
    /// Whether `src` and `tests` are open, in [`FOLDERS`]' order.
    pub open: [Shown; 2],
    pub selected: Option<&'static str>,
    /// The page's width in points.
    pub width: f32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            open: [Shown::Open, Shown::Closed],
            selected: None,
            width: 260.0,
        }
    }
}

/// The last part of `path`.
fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// ```html
/// <div class="w-[260px] p-4">
///   <FileTree defaultExpanded={new Set(["src"])}> <!-- AI Elements' -->
///     <FileTreeFolder path="src" name="src">
///       <FileTreeFile path="src/main.rs" name="main.rs" /> <FileTreeFile path="src/lib.rs" name="lib.rs" />
///     </FileTreeFolder>
///     <FileTreeFolder path="tests" name="tests"> <FileTreeFile path="tests/it.rs" name="it.rs" /> </FileTreeFolder>
///     <FileTreeFile path="Cargo.toml" name="Cargo.toml" />
///   </FileTree>
/// </div>
/// ```
pub fn view<'f>(b: &mut Builder<'_, 'f, State>, state: &'f State) {
    b.div_with_key(
        "Page",
        tw().flex().flex_col().w_px(state.width).p(4.0),
        |b| {
            b.tree("Files").named("Files").children(|t| {
                for (at, (folder, files)) in FOLDERS.into_iter().enumerate() {
                    t.folder(folder, folder, state.open[at])
                        .selected(state.selected == Some(folder))
                        .on_select(move |state: &mut State| state.selected = Some(folder))
                        .on_change(move |state: &mut State, shown| state.open[at] = shown)
                        .children(|t| {
                            for &file in files {
                                t.file(file, name(file))
                                    .selected(state.selected == Some(file))
                                    .on_select(move |state: &mut State| state.selected = Some(file))
                                    .add();
                            }
                        });
                }
                t.file(TOP, TOP)
                    .selected(state.selected == Some(TOP))
                    .on_select(|state: &mut State| state.selected = Some(TOP))
                    .add();
            });
        },
    );
}

fn main() -> eframe::Result {
    common::run_app("file_tree", State::default(), view)
}
