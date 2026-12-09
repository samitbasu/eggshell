//! `cargo xtask docs`: build the documentation site, `eggshell-docs`, for
//! hosting: a static web bundle, a native binary, or both.
//!
//! The web bundle, in `OUT/web/`, is the `web` profile's wasm (size-optimised
//! release), through the `wasm-bindgen` CLI and, when it is installed,
//! `wasm-opt -Oz`; an `index.html` that loads it by relative paths; and a
//! `.br` and a `.gz` beside each file.
//!
//! Hosting it: copy `OUT/web/` anywhere and serve it as static files, at the
//! root or under any sub-path. The routes are URL hashes
//! (`#/section/page#anchor`), which never reach the server, so it needs no
//! rewrites or fallback page. Serve `.wasm` as `application/wasm` (else
//! the page still loads, by a slower path). A server that can answer
//! `Accept-Encoding` with the precompressed files (nginx `gzip_static` /
//! `brotli_static`, Caddy `file_server { precompressed br gzip }`) sends a
//! fraction of the bytes; one that cannot ignores them, and many compress
//! on the fly.
//!
//! The native binary, in `OUT/native/`, is the release build. Its pages,
//! fonts and icons are compiled in, so it runs from any directory.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::process;
use crate::steps::{Step, WASM_TARGET};
use crate::web;

const PACKAGE: &str = "eggshell-docs";
/// The cargo profile of the web build, in the workspace's `Cargo.toml`.
const WEB_PROFILE: &str = "web";

/// Which builds to make.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Targets {
    Web,
    Native,
    Both,
}

pub struct Plan {
    pub targets: Targets,
    pub out: PathBuf,
}

pub fn run(plan: &Plan) -> Result<()> {
    let out = process::workspace_root().join(&plan.out);
    if plan.targets != Targets::Native {
        build_web(&out.join("web"))?;
    }
    if plan.targets != Targets::Web {
        build_native(&out.join("native"))?;
    }
    Ok(())
}

fn build_web(out: &Path) -> Result<()> {
    web::ensure_wasm_bindgen(&process::workspace_root())?;
    Step::cargo(
        "docs wasm build",
        &[
            "build",
            "--profile",
            WEB_PROFILE,
            "--target",
            WASM_TARGET,
            "-p",
            PACKAGE,
            "--bin",
            PACKAGE,
        ],
    )
    .run()?;
    let wasm = process::target_dir()
        .join(WASM_TARGET)
        .join(WEB_PROFILE)
        .join(format!("{PACKAGE}.wasm"));
    let _ = fs::remove_dir_all(out);
    fs::create_dir_all(out)?;
    web::bindgen(&wasm, out)?;
    optimise(&out.join(web::WASM_FILE))?;
    fs::write(out.join("index.html"), web::index_html("eggshell docs"))?;
    for name in ["index.html", web::JS_FILE, web::WASM_FILE] {
        compress(&out.join(name))?;
    }
    eprintln!("==> web bundle in {}:", out.display());
    report_sizes(out)?;
    Ok(())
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
fn optimise(wasm: &Path) -> Result<()> {
    if process::tool_version("wasm-opt").is_none() {
        eprintln!(
            "warning: `wasm-opt` is not installed, so the wasm is not optimised; \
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

fn build_native(out: &Path) -> Result<()> {
    Step::cargo(
        "docs native build",
        &["build", "--release", "-p", PACKAGE, "--bin", PACKAGE],
    )
    .run()?;
    let binary = format!("{PACKAGE}{}", std::env::consts::EXE_SUFFIX);
    let built = process::target_dir().join("release").join(&binary);
    let _ = fs::remove_dir_all(out);
    fs::create_dir_all(out)?;
    fs::copy(&built, out.join(&binary)).with_context(|| format!("copying {}", built.display()))?;
    eprintln!("==> native binary: {}", out.join(&binary).display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Read as _;

    use super::*;
    use crate::testing::TempDir;

    #[test]
    fn compressed_files_decompress_to_the_original() {
        let tmp = TempDir::new("docs");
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
        let index = web::index_html("eggshell docs");
        assert!(index.contains(&format!("from \"./{}\"", web::JS_FILE)));
        assert!(!index.contains("src=\"/") && !index.contains("href=\"/"));
    }
}
