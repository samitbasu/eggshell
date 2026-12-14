//! `cargo xtask docs`: build the documentation site, `eggshell-docs`, for
//! hosting: a static web bundle, a native binary, or both.
//!
//! The web bundle, in `OUT/web/`, is [`bundle::hostable`]'s: the `web`
//! profile's wasm (size-optimised release), through the `wasm-bindgen` CLI
//! and, when it is installed, `wasm-opt -Oz`; an `index.html` that loads it
//! by relative paths; and a `.br` and a `.gz` beside each file.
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
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::bundle;
use crate::process;
use crate::steps::Step;

const PACKAGE: &str = "eggshell-docs";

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
    bundle::hostable(bundle::Artifact::Bin(PACKAGE), "eggshell docs", out)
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
