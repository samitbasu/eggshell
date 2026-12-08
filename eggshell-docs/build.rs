//! Reads `content/outline.md`, checks it against the page files under
//! `content/`, and writes `content.rs` into `OUT_DIR`: the sections and
//! their pages, each page's Markdown bundled with `include_str!`;
//! `highlights.rs`, the pages' code highlighted; and `index.rs`, the
//! search index.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs, process};

#[path = "src/outline.rs"]
#[allow(dead_code, reason = "the build script uses only part of it")]
mod outline;

#[path = "src/index.rs"]
mod index;

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets it"));
    let content = root.join("content");
    println!("cargo::rerun-if-changed=content");
    let text = fs::read_to_string(content.join("outline.md"))
        .unwrap_or_else(|error| fail(&[format!("content/outline.md: {error}")]));
    let sections = outline::parse(&text).unwrap_or_else(|problems| fail(&strings(&problems)));
    let mut on_disk = Vec::new();
    pages_under(&content, &content, &mut on_disk);
    let problems = outline::check(&sections, &on_disk);
    if !problems.is_empty() {
        fail(&strings(&problems));
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets it"));
    fs::write(out.join("content.rs"), generate(&content, &sections)).expect("OUT_DIR is writable");
    let pages: Vec<String> = sections
        .iter()
        .flat_map(|section| &section.pages)
        .map(|page| {
            fs::read_to_string(content.join(&page.path))
                .unwrap_or_else(|error| fail(&[format!("content/{}: {error}", page.path)]))
        })
        .collect();
    let highlights = eggshell_highlight::build::generate(pages.iter().map(String::as_str));
    fs::write(out.join("highlights.rs"), highlights).expect("OUT_DIR is writable");
    let titles = sections
        .iter()
        .flat_map(|section| &section.pages)
        .map(|page| page.title.as_str());
    let index = index::generate(titles.zip(pages.iter().map(String::as_str)));
    fs::write(out.join("index.rs"), index).expect("OUT_DIR is writable");
}

fn strings(problems: &[outline::Problem]) -> Vec<String> {
    problems.iter().map(ToString::to_string).collect()
}

fn fail(problems: &[String]) -> ! {
    for problem in problems {
        eprintln!("error: {problem}");
    }
    process::exit(1);
}

/// The `.md` files under `dir`, relative to `content`, the outline left out.
fn pages_under(content: &Path, dir: &Path, into: &mut Vec<String>) {
    let entries =
        fs::read_dir(dir).unwrap_or_else(|error| fail(&[format!("{}: {error}", dir.display())]));
    for entry in entries {
        let path = entry.expect("a readable directory entry").path();
        if path.is_dir() {
            pages_under(content, &path, into);
        } else if path.extension().is_some_and(|extension| extension == "md") {
            let relative = path.strip_prefix(content).expect("under content/");
            let relative = relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            if relative != "outline.md" {
                into.push(relative);
            }
        }
    }
}

fn generate(content: &Path, sections: &[outline::Section]) -> String {
    let mut out = String::from("pub static SECTIONS: &[Section] = &[\n");
    for section in sections {
        writeln!(
            out,
            "    Section {{\n        title: {:?},\n        pages: &[",
            section.title
        )
        .expect("writing to a String");
        for page in &section.pages {
            let file = content.join(&page.path);
            writeln!(
                out,
                "            Page {{ slug: {:?}, title: {:?}, source: include_str!({:?}) }},",
                page.slug(),
                page.title,
                file.to_string_lossy(),
            )
            .expect("writing to a String");
        }
        out.push_str("        ],\n    },\n");
    }
    out.push_str("];\n");
    out
}
