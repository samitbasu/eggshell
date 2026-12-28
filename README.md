# eggshell

Taffy lays out, egui draws and interacts: the opposite of `egui_taffy`.

The application owns its state, and every frame rebuilds the interface from
it. A nested builder walks the state and emits a taffy tree, with classes in
Tailwind's vocabulary; taffy solves the layout; egui draws it and handles
input. Each identified node has a key path, which is also its egui id, so
egui's state for a widget follows the data it shows.

```rust,no_run
use eggshell_ui::theme::{Shadcn, ShadcnStyle};
use eggshell_ui::{Builder, LayoutState, SharedLook, tw};

struct App {
    count: u32,
}

fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div(tw().flex().items_center().gap(2.0).p(4.0), |b| {
        b.button("add", "Add").on_click(|app: &mut App| app.count += 1);
        b.text(tw(), format!("{} clicks", app.count));
    });
}

fn main() -> eframe::Result {
    let look = SharedLook::new(Shadcn::new(ShadcnStyle::Vega));
    let mut layout = LayoutState::new(&look);
    let mut app = App { count: 0 };
    eframe::run_ui_native("counter", Default::default(), move |ui, _| {
        egui::CentralPanel::default().show(ui, |ui| {
            let area = ui.max_rect();
            layout.build(ui.ctx(), |b| view(b, &app)).layout(area).draw(&mut app, ui);
        });
    })
}
```

## What's in v0.1

- Flexbox and grid layout, sizing, spacing and text, written as Tailwind
  classes (`tw().flex().gap(2.0).p(4.0)`).
- Paint: backgrounds, borders, radii, rings, shadows, opacity, state
  variants (`hover`, `active`, `focus`, `disabled`, `group-hover`), colour
  transitions and layout slides.
- Controls drawn by the library: button, toggle and toggle group,
  checkbox, switch, radio group, segmented control, slider, select,
  number field, progress bar, text field, separator, splitter, table,
  dropdown and context menus, tooltips. Each of the others is a feature of
  its own, some on by default: dialog, alert dialog, sheet and popover;
  menubar; navigation menu; hover card; command palette, combobox and
  autosuggest; notifications; tabs; accordion; tree and disclosure
  sections; alert; badge and chip; skeleton; spinner; markdown; and forms.
- Scroll containers, virtual lists, regions and collapsibles.
- Overlays: popovers, menus, selects, tooltips, modal dialogs and sheets,
  with dismissal, focus handling and arrow-key navigation (menus, listboxes,
  grids).
- Drag and drop, commands with keyboard shortcuts, and per-layout state
  (`Shell`).
- A look contract (`eggshell_ui::Look`), filled by the shadcn preset in
  `eggshell_ui::theme` (`Shadcn`, `ShadcnStyle`) with shadcn/ui's styles
  and theme colors, light and dark. Each style is a `style-*` feature.
- Font weights as classes (`font_medium`, `font_semibold`, `font_bold`),
  each drawn by the face the look names for it, or the nearest lighter
  one. The default `fonts` feature bundles Geist, which the shadcn preset
  registers at every weight; a symbol face for ⌘, ⇧ and ⌥ is always
  bundled, last in every weight.
- Testing support (`eggshell_ui::testing`): headless layout queries,
  continuity checks over recorded frames, a `Driver` that clicks, types and
  presses keys by the node they aim at (`driver` feature), and screenshots
  rendered in software (`screenshots` feature).
- The library and every example also build for the browser (wasm32).

The crate documentation (`cargo doc --open`) is the reference, with a
section per feature and a testing guide in the `testing` module.
`docs/design.md` is the design brief the library was built from;
`docs/overlays.md` and `docs/dnd.md` record the overlay and drag-and-drop
designs and what was built. `CLAUDE.md` holds the engineering practices.

## Development

Automation lives in the `xtask` crate; run `cargo xtask --help` for the list.

- `cargo xtask ci [--skip STEP]`: everything CI runs (fmt check, clock check, clippy, tests, doctests, rustdoc, wasm build, golden images, fuzz); every step runs, and the failed ones are listed at the end. `--skip` leaves a step out by name (repeatable); GitHub runs the `fuzz` step as a parallel job
- `cargo xtask fmt [--check]`: format the workspace
- `cargo xtask test [-- ARGS]`: all tests and doctests; `ARGS` go to `cargo test`
- `cargo xtask coverage [--lcov]`: coverage via `cargo-llvm-cov` (HTML report, or `lcov.info`)
- `cargo xtask fuzz [--cases N]`: the randomised continuity fuzzers with many cases (500 per test by default, in the lightly optimised `fuzz` profile), the `fuzz` step of `ci`; plain `cargo test` runs 32 per test. Pass a larger `--cases` for a deeper hunt. A failing sequence is shrunk and saved under `tests/proptest-regressions/`, to be committed
- `cargo xtask example [NAME] [--release]`: run an example, or list them
- `cargo xtask loc`: lines of code per source file, without comments, blank lines or `#[cfg(test)]` items
- `cargo xtask web NAME [--release] [--port N]`: build an example for the browser (wasm32) and serve it locally until Ctrl+C; `cargo xtask web NAME --out DIR` writes its small bundle for hosting to `DIR` instead (see below)
- `cargo xtask snapshots [--update] [--filter NAME] [--clean]`: golden-image tests (see below)

### Examples in the browser

Every example also runs on the web. `cargo xtask web hello` builds it for
`wasm32-unknown-unknown`, runs `wasm-bindgen` into `target/web/hello/`, and
serves it, printing the URL. It needs the wasm target
(`rustup target add wasm32-unknown-unknown`) and a `wasm-bindgen` CLI of exactly
the version `Cargo.lock` pins; if yours differs, the command prints the
`cargo install wasm-bindgen-cli --version X --locked` line to run. `cargo xtask ci`
checks that the library and all examples compile for wasm32, and that library
code does not use `std::time::Instant` or `SystemTime` (they panic in the
browser; use egui's clock). Try UI changes in the browser as well as natively.

`cargo xtask web hello --out DIR` builds the same example for hosting and
writes it to `DIR` without serving it, through the pipeline
`cargo xtask docs --web` uses for the docs: the size-optimised `web` profile,
`wasm-bindgen`, `wasm-opt -Oz` when it is installed (from binaryen), an
`index.html`, and a `.br` and a `.gz` beside each file. Copy `DIR` anywhere and
serve it as static files; a server that answers `Accept-Encoding` with the
precompressed files sends a fraction of the bytes. `--out` always builds the
`web` profile, so it takes neither `--release` nor `--port`.

### Golden images

Drawing is guarded by reference screenshots in `tests/snapshots/`, rendered
headlessly by `egui_kittest` with wgpu. They sit behind the `snapshots` cargo
feature, so plain `cargo test` needs no GPU. `cargo xtask snapshots` enables the
feature and points Vulkan at Mesa lavapipe (the software renderer, from the
`mesa-vulkan-drivers` package) so the pixels do not depend on your GPU; it fails
with a message if lavapipe is not installed. `cargo xtask ci` runs the check,
so lavapipe is needed there too.

- Check (the default) fails on any difference and prints the path of every
  `name.new.png` (what was drawn) and `name.diff.png` (where it differs) so you
  can open them.
- `--update` regenerates the goldens (it sets `UPDATE_SNAPSHOTS=1` for the test
  run only) and lists the added, modified and removed ones. Regenerating is a
  reviewed step, not a way to silence a failure: look at every changed image, and
  state in the commit message what changed and why.
- `--filter NAME` runs only the goldens whose test name starts with `NAME` (they live in the `snapshots` module of the `it` test binary, so `NAME` is matched after `snapshots::`).
- `--clean` deletes the stray `.new.png` and `.diff.png` files.

## Cargo features

| Feature | Default | What it adds |
| --- | --- | --- |
| `style-vega` … `style-rhea` | `style-vega` | shadcn's styles, one feature each (below) |
| `fonts` | yes | Geist, bundled (below) |
| `clipboard` | yes | reading the system clipboard |
| `accordion`, `alert`, `badge`, `dialog`, `disclosure`, `menubar`, `skeleton`, `spinner`, `tabs` | yes | those widgets |
| `command`, `form`, `hover-card`, `markdown`, `navigation-menu`, `notify`, `sidebar` | no | those widgets |
| `native-menubar` | no | `app_menubar`: the application's menu bar as the system menu bar on macOS (through muda, a macOS-only dependency) and the in-window bar elsewhere |
| `inspect` | no | why a node has its values: `Tw::why_of`, `PlacedFrame::why` and `computed_style`, `Tw::taffy_style`, and the debug overlay's pinned node with its Computed-style pane. It records where every class was written, in any profile, release included |
| `driver` | no | `testing::Driver`, for tests |
| `screenshots`, `window-shots`, `snapshots` | no | rendering to images, for tests and golden images |

## Styles

Each of shadcn's styles is its own cargo feature, and an application compiles
only the ones it enables. `style-vega`, shadcn's default style, is on by
default, so `cargo add eggshell-ui` builds and draws in Vega. Add others
beside it:

```toml
eggshell-ui = { version = "0.1", features = ["style-nova"] }
```

or, to ship another style without Vega, turn the default features off and
name the ones you keep (`clipboard`, `fonts` and the default widgets among
them):

```toml
eggshell-ui = { version = "0.1", default-features = false, features = ["style-lyra", "fonts"] }
```

The features are `style-vega`, `style-nova`, `style-maia`, `style-lyra`,
`style-mira`, `style-luma`, `style-sera` and `style-rhea`. With none enabled
the build stops with an error asking for one.
`ShadcnStyle::ALL` lists the enabled styles. The preset is one call that
names the style and its settings and builds the light and dark looks from
them, so the two cannot drift apart:

```rust,ignore
let look: SharedLook = Shadcn::new(ShadcnStyle::Vega)
    .palette(Palette::new().theme_color(ThemeColor::Blue))
    .refinements(Refinements::eggshell())
    .into();
let layout = LayoutState::new(&look);
```

`Shadcn::build(theme)` builds one half, for a single-theme application or a
test, and `Shadcn::tokens(theme)` gives its tokens to change before
`Shadcn::look(&tokens)`. A style does not bring its font: each `ShadcnStyle` variant names the font shadcn
designed it for, and the font is chosen separately (below).

## Fonts

With the default `fonts` feature the preset bundles **Geist**, shadcn's
default sans-serif, as one variable font, `src/fonts/Geist-Variable.ttf`
(`Geist[wght].ttf` from [vercel/geist-font](https://github.com/vercel/geist-font)
v1.9.2, 165 KiB). TODO(prose): a `LayoutState` given the preset's style registers it at 400, 500, 600 and 700, so
`font_medium()`, `font_semibold()` and `font_bold()` draw real faces, and the
preset's buttons, labels and menu headings take shadcn's weights.

Geist is licensed under the SIL Open Font License 1.1; the licence is shipped
beside the font in [`src/fonts/OFL.txt`](src/fonts/OFL.txt) and applies to the font
file only. The crate's code is MIT.

- Swap the font with `Shadcn::fonts(Some(FontSet::variable(..)))` or
  `FontSet::faces(..)` for static files, or keep egui's fonts with
  `fonts(None)`.
- Leave it out with `default-features = false`: nothing is embedded, and
  weights are drawn in the regular face with a debug warning.
- egui's own `default_fonts` feature embeds Ubuntu-Light, which Geist makes a
  fallback only. Depend on egui with `default-features = false` to drop it.

## License

MIT

The symbol fallback face (`src/fonts/DejaVuSans-symbols.ttf`) is a subset of DejaVu Sans, under the licence in `src/fonts/DejaVuSans-LICENSE.txt` (Bitstream Vera with public-domain changes). `src/fonts/README.md` says how it was made.

The default `fonts` feature bundles Geist (`src/fonts/Geist-Variable.ttf`), under the SIL Open Font License 1.1 in `src/fonts/OFL.txt`.
