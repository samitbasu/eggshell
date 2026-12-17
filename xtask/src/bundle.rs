//! The browser build that `cargo xtask web` and `cargo xtask docs --web`
//! share: a cargo build for `wasm32-unknown-unknown`, the `wasm-bindgen` CLI
//! (`--target web`) into a directory, and an `index.html` that loads its
//! output by relative paths.
//!
//! [`hostable`] makes the small bundle for hosting: the `web` profile
//! (size-optimised release), `wasm-opt -Oz` when it is installed, and a `.br`
//! and a `.gz` beside each file.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::process;
use crate::steps::{Step, WASM_TARGET};

/// The files `wasm-bindgen` writes: the glue the page imports, and the wasm.
pub const JS_FILE: &str = "app.js";
pub const WASM_FILE: &str = "app_bg.wasm";

/// What to build: an example of the root package, or a package's binary of
/// the same name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Artifact<'a> {
    Example(&'a str),
    Bin(&'a str),
}

/// The cargo profile of the wasm build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Debug,
    Release,
    /// The size-optimised release profile in the workspace's `Cargo.toml`.
    Web,
}

impl Profile {
    /// The directory cargo builds the profile into.
    fn dir(self) -> &'static str {
        match self {
            Profile::Debug => "debug",
            Profile::Release => "release",
            Profile::Web => "web",
        }
    }
}

pub fn cargo_args(artifact: Artifact<'_>, profile: Profile) -> Vec<&str> {
    let mut args = vec!["build", "--target", WASM_TARGET];
    match profile {
        Profile::Debug => {}
        Profile::Release => args.push("--release"),
        Profile::Web => args.extend(["--profile", "web"]),
    }
    match artifact {
        Artifact::Example(name) => args.extend(["--example", name]),
        Artifact::Bin(package) => args.extend(["-p", package, "--bin", package]),
    }
    args
}

/// Where cargo leaves the wasm under the target directory `target`.
pub fn wasm_path(target: &Path, artifact: Artifact, profile: Profile) -> PathBuf {
    let dir = target.join(WASM_TARGET).join(profile.dir());
    match artifact {
        Artifact::Example(name) => dir.join("examples").join(format!("{name}.wasm")),
        Artifact::Bin(package) => dir.join(format!("{package}.wasm")),
    }
}

/// Builds `artifact` at `profile` and replaces `out` with the page: the
/// bindgen output and an `index.html` titled `title`.
pub fn page(artifact: Artifact, profile: Profile, title: &str, out: &Path) -> Result<()> {
    ensure_wasm_bindgen(&process::workspace_root())?;
    Step::cargo("wasm build", &cargo_args(artifact, profile)).run()?;
    let wasm = wasm_path(&process::target_dir(), artifact, profile);
    let _ = fs::remove_dir_all(out);
    fs::create_dir_all(out).with_context(|| format!("creating {}", out.display()))?;
    bindgen(&wasm, out)?;
    fs::write(out.join("index.html"), index_html(title))?;
    Ok(())
}

/// The page at the `web` profile, shrunk by `wasm-opt` and precompressed,
/// in `out`, whose files it lists with their sizes.
pub fn hostable(artifact: Artifact, title: &str, out: &Path) -> Result<()> {
    page(artifact, Profile::Web, title, out)?;
    optimize(&out.join(WASM_FILE))?;
    for name in ["index.html", JS_FILE, WASM_FILE] {
        compress(&out.join(name))?;
    }
    eprintln!("==> web bundle in {}:", out.display());
    report_sizes(out)
}

/// The version of `wasm-bindgen` that `Cargo.lock` pins; the CLI must match
/// it exactly.
pub fn locked_wasm_bindgen_version(lock: &str) -> Option<String> {
    let mut lines = lock.lines();
    while let Some(line) = lines.next() {
        if line.trim() == "name = \"wasm-bindgen\"" {
            return lines
                .next()?
                .trim()
                .strip_prefix("version = \"")?
                .strip_suffix('"')
                .map(str::to_owned);
        }
    }
    None
}

fn ensure_wasm_bindgen(root: &Path) -> Result<()> {
    let lock = fs::read_to_string(root.join("Cargo.lock")).context("reading Cargo.lock")?;
    let wanted = locked_wasm_bindgen_version(&lock)
        .context("Cargo.lock does not pin `wasm-bindgen`; build the example for wasm32 first")?;
    let install = format!("cargo install wasm-bindgen-cli --version {wanted} --locked");
    let Some(found) = process::tool_version("wasm-bindgen") else {
        bail!("`wasm-bindgen` is not installed; install it with: {install}");
    };
    if found.split_whitespace().last() != Some(wanted.as_str()) {
        bail!(
            "`{found}` does not match the {wanted} that Cargo.lock pins; install it with: {install}"
        );
    }
    Ok(())
}

/// Runs the `wasm-bindgen` CLI on `wasm`, for the web, into `out_dir`:
/// [`JS_FILE`] and [`WASM_FILE`].
fn bindgen(wasm: &Path, out_dir: &Path) -> Result<()> {
    let bindgen_args: Vec<String> = [
        "--target".as_ref(),
        "web".as_ref(),
        "--no-typescript".as_ref(),
        "--out-name".as_ref(),
        "app".as_ref(),
        "--out-dir".as_ref(),
        out_dir.as_os_str(),
        wasm.as_os_str(),
    ]
    .iter()
    .map(|arg| arg.to_string_lossy().into_owned())
    .collect();
    eprintln!("==> wasm-bindgen: wasm-bindgen {}", bindgen_args.join(" "));
    let (status, _) = process::run_program("wasm-bindgen", &bindgen_args, &[])?;
    if !status.success() {
        bail!("wasm-bindgen failed ({status})");
    }
    Ok(())
}

/// eggshell's page, with its loading indicator, which loads [`JS_FILE`]
/// beside it onto the canvas the examples look for.
pub fn index_html(title: &str) -> String {
    include_str!("../../src/web/index.html").replace("%TITLE%", &escape_html(title))
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The wasm features rustc emits for `wasm32-unknown-unknown`, which
/// `wasm-opt` must be told of to read it.
const WASM_FEATURES: &[&str] = &[
    "--enable-bulk-memory",
    "--enable-multivalue",
    "--enable-mutable-globals",
    "--enable-nontrapping-float-to-int",
    "--enable-reference-types",
    "--enable-sign-ext",
];

/// Shrinks `wasm` in place with `wasm-opt -Oz`, or says how to install it.
fn optimize(wasm: &Path) -> Result<()> {
    if process::tool_version("wasm-opt").is_none() {
        eprintln!(
            "warning: `wasm-opt` is not installed, so the wasm is not optimized; \
             install binaryen (`cargo install wasm-opt --locked`, or a package manager's `binaryen`)"
        );
        return Ok(());
    }
    let path = wasm.to_string_lossy().into_owned();
    let mut args: Vec<String> = vec!["-Oz".into(), path.clone(), "-o".into(), path];
    args.extend(WASM_FEATURES.iter().map(|feature| (*feature).to_owned()));
    eprintln!("==> wasm-opt: wasm-opt {}", args.join(" "));
    let (status, _) = process::run_program("wasm-opt", &args, &[])?;
    if !status.success() {
        bail!("wasm-opt failed ({status})");
    }
    Ok(())
}

/// Writes `path.br` and `path.gz` beside `path`, at their best compression.
fn compress(path: &Path) -> Result<()> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    fs::write(with_suffix(path, "gz"), gzip(&bytes)?)?;
    fs::write(with_suffix(path, "br"), brotli(&bytes)?)?;
    Ok(())
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(suffix);
    PathBuf::from(name)
}

fn gzip(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    encoder.write_all(bytes)?;
    Ok(encoder.finish()?)
}

fn brotli(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let params = ::brotli::enc::BrotliEncoderParams {
        quality: 11,
        lgwin: 22,
        ..Default::default()
    };
    ::brotli::BrotliCompress(&mut &bytes[..], &mut out, &params)?;
    Ok(out)
}

fn report_sizes(dir: &Path) -> Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<_, _>>()?;
    entries.sort();
    for path in entries {
        let size = fs::metadata(&path)?.len();
        eprintln!(
            "    {:>10}  {}",
            size,
            path.file_name().unwrap_or_default().to_string_lossy()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Read as _;

    use super::*;
    use crate::testing::TempDir;

    #[test]
    fn finds_the_locked_version() {
        let lock = "[[package]]\nname = \"other\"\nversion = \"1.0.0\"\n\n[[package]]\nname = \"wasm-bindgen\"\nversion = \"0.2.130\"\n";
        assert_eq!(
            locked_wasm_bindgen_version(lock).as_deref(),
            Some("0.2.130")
        );
        assert_eq!(locked_wasm_bindgen_version("name = \"x\"\n"), None);
    }

    #[test]
    fn cargo_builds_each_artifact_at_each_profile() {
        let example = Artifact::Example("hello");
        assert_eq!(
            cargo_args(example, Profile::Debug).join(" "),
            format!("build --target {WASM_TARGET} --example hello")
        );
        assert_eq!(
            cargo_args(example, Profile::Release).join(" "),
            format!("build --target {WASM_TARGET} --release --example hello")
        );
        assert_eq!(
            cargo_args(Artifact::Bin("docs"), Profile::Web).join(" "),
            format!("build --target {WASM_TARGET} --profile web -p docs --bin docs")
        );
    }

    #[test]
    fn the_wasm_is_found_where_cargo_leaves_it() {
        let target = Path::new("/t");
        assert_eq!(
            wasm_path(target, Artifact::Example("hello"), Profile::Web),
            target.join(format!("{WASM_TARGET}/web/examples/hello.wasm"))
        );
        assert_eq!(
            wasm_path(target, Artifact::Example("hello"), Profile::Debug),
            target.join(format!("{WASM_TARGET}/debug/examples/hello.wasm"))
        );
        assert_eq!(
            wasm_path(target, Artifact::Bin("docs"), Profile::Release),
            target.join(format!("{WASM_TARGET}/release/docs.wasm"))
        );
    }

    #[test]
    fn the_web_profile_is_the_workspaces() {
        let manifest = include_str!("../../Cargo.toml");
        assert!(manifest.contains(&format!("[profile.{}]", Profile::Web.dir())));
    }

    #[test]
    fn compressed_files_decompress_to_the_original() {
        let tmp = TempDir::new("bundle");
        let file = tmp.path().join("app.js");
        let text = "export function init() {}\n".repeat(200);
        fs::write(&file, &text).unwrap();
        compress(&file).unwrap();

        let gz = fs::read(tmp.path().join("app.js.gz")).unwrap();
        let mut unzipped = String::new();
        flate2::read::GzDecoder::new(&gz[..])
            .read_to_string(&mut unzipped)
            .unwrap();
        assert_eq!(unzipped, text);

        let br = fs::read(tmp.path().join("app.js.br")).unwrap();
        let mut unbrotlied = Vec::new();
        ::brotli::BrotliDecompress(&mut &br[..], &mut unbrotlied).unwrap();
        assert_eq!(unbrotlied, text.as_bytes());
        assert!(br.len() < text.len() / 10 && gz.len() < text.len() / 10);
    }

    #[test]
    fn the_page_loads_the_bundle_by_relative_paths() {
        let index = index_html("eggshell docs");
        assert!(index.contains(&format!("from \"./{JS_FILE}\"")));
        assert!(!index.contains("src=\"/") && !index.contains("href=\"/"));
    }

    #[test]
    fn index_lets_the_page_scroll_the_edited_field_above_the_keyboard() {
        let index = index_html("hello");
        let page_rule = index
            .lines()
            .find(|line| line.starts_with("html, body {"))
            .expect("precondition: the rule exists");
        assert!(!page_rule.contains("overflow"));
    }

    #[test]
    fn index_names_the_canvas_the_examples_look_for() {
        let canvas_id = include_str!("../../eggshell-examples/src/common/mod.rs")
            .lines()
            .find_map(|l| l.strip_prefix("pub const WEB_CANVAS_ID: &str = \""))
            .and_then(|l| l.strip_suffix("\";"))
            .unwrap();
        assert!(index_html("hello").contains(&format!("id=\"{canvas_id}\"")));
    }

    #[test]
    fn index_fills_in_its_title() {
        let index = index_html("a <b> & c");
        assert!(index.contains("<title>a &lt;b&gt; &amp; c</title>"));
        assert!(!index.contains("%TITLE%"));
    }
}
