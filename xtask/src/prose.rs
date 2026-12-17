//! The `TODO(prose)` markers left in the published docs: doc comments of the
//! library crates and the README. They ship to docs.rs as written, so CI
//! holds their number to a checked-in budget that only falls, and with no
//! budget left, to none.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail};

use crate::process;

const MARKER: &str = "TODO(prose)";

/// The budget's file, relative to the workspace root.
pub const BUDGET: &str = "xtask/prose-todo-budget";

/// The source directories whose doc comments are published.
const SOURCES: [&str; 2] = ["src", "eggshell-highlight/src"];

/// The published files read whole.
const PAGES: [&str; 1] = ["README.md"];

/// The lines of `source`, Rust, whose doc comment holds a marker, counting
/// from 1. A plain `//` comment is not a doc and is not counted.
pub fn doc_markers(source: &str) -> Vec<usize> {
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            let line = line.trim_start();
            let doc = ["///", "//!", "#[doc", "#![doc"]
                .iter()
                .any(|start| line.starts_with(start));
            doc && line.contains(MARKER)
        })
        .map(|(at, _)| at + 1)
        .collect()
}

/// The lines of `page`, published whole, that hold a marker.
pub fn page_markers(page: &str) -> Vec<usize> {
    page.lines()
        .enumerate()
        .filter(|(_, line)| line.contains(MARKER))
        .map(|(at, _)| at + 1)
        .collect()
}

/// What the markers found say against the budget.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Within,
    /// More markers than the budget allows.
    Over {
        found: usize,
        budget: usize,
    },
    /// Fewer: the budget is to be lowered to `found`.
    Under {
        found: usize,
        budget: usize,
    },
    /// None left while a budget file remains: it is to be deleted.
    Spent,
    /// Markers with no budget: every one fails.
    Unbudgeted {
        found: usize,
    },
}

pub fn verdict(found: usize, budget: Option<usize>) -> Verdict {
    match budget {
        Some(_) if found == 0 => Verdict::Spent,
        Some(budget) if found > budget => Verdict::Over { found, budget },
        Some(budget) if found < budget => Verdict::Under { found, budget },
        Some(_) => Verdict::Within,
        None if found == 0 => Verdict::Within,
        None => Verdict::Unbudgeted { found },
    }
}

/// Every marker in the published docs under `root`, as `path:line`.
fn markers(root: &Path) -> Result<Vec<String>> {
    let mut files: Vec<PathBuf> = Vec::new();
    for dir in SOURCES {
        crate::clock::rust_files(&root.join(dir), &mut files)?;
    }
    files.sort();
    let mut found = Vec::new();
    for file in files {
        let source = fs::read_to_string(&file)?;
        let shown = file
            .strip_prefix(root)
            .unwrap_or(&file)
            .display()
            .to_string();
        found.extend(
            doc_markers(&source)
                .into_iter()
                .map(|line| format!("{shown}:{line}")),
        );
    }
    for page in PAGES {
        let text =
            fs::read_to_string(root.join(page)).with_context(|| format!("reading {page}"))?;
        found.extend(
            page_markers(&text)
                .into_iter()
                .map(|line| format!("{page}:{line}")),
        );
    }
    Ok(found)
}

fn budget(root: &Path) -> Result<Option<usize>> {
    let path = root.join(BUDGET);
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path).with_context(|| format!("reading {BUDGET}"))?;
    let budget = text
        .trim()
        .parse()
        .with_context(|| format!("{BUDGET} holds {:?}, not a count", text.trim()))?;
    Ok(Some(budget))
}

/// Fails if the published docs hold more markers than the budget, or fewer
/// (so that the budget is lowered and cannot rise again), or any once the
/// budget file is gone.
pub fn check() -> Result<()> {
    let root = process::workspace_root();
    let found = markers(&root)?;
    match verdict(found.len(), budget(&root)?) {
        Verdict::Within => Ok(()),
        Verdict::Over { found, budget } => bail!(
            "the published docs hold {found} `{MARKER}` markers, over the budget of {budget} in \
             {BUDGET}: write the prose rather than adding a marker"
        ),
        Verdict::Under { found, budget } => bail!(
            "the published docs hold {found} `{MARKER}` markers, under the budget of {budget}: \
             lower {BUDGET} to {found}"
        ),
        Verdict::Spent => {
            bail!("no `{MARKER}` markers are left in the published docs: delete {BUDGET}")
        }
        Verdict::Unbudgeted { .. } => bail!(
            "the published docs hold `{MARKER}` markers and there is no budget left:\n       {}",
            found.join("\n       ")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_doc_comments_count() {
        let source = "/// TODO(prose): a doc\n//! TODO(prose): a module doc\n\
                      // TODO(prose): a plain comment\n    /// TODO(prose): indented\n\
                      #[doc = \"TODO(prose): an attribute\"]\nlet s = \"TODO(prose)\";\n\
                      /// written prose\n";
        assert_eq!(doc_markers(source), [1, 2, 4, 5]);
    }

    #[test]
    fn a_page_counts_every_line_with_a_marker() {
        assert_eq!(
            page_markers("prose\nTODO(prose): more\n\nTODO(prose)"),
            [2, 4]
        );
    }

    #[test]
    fn the_budget_ratchets_down_to_none() {
        assert_eq!(verdict(5, Some(5)), Verdict::Within);
        assert_eq!(
            verdict(6, Some(5)),
            Verdict::Over {
                found: 6,
                budget: 5
            }
        );
        assert_eq!(
            verdict(4, Some(5)),
            Verdict::Under {
                found: 4,
                budget: 5
            }
        );
        assert_eq!(verdict(0, Some(5)), Verdict::Spent);
        assert_eq!(verdict(0, None), Verdict::Within);
        assert_eq!(verdict(1, None), Verdict::Unbudgeted { found: 1 });
    }

    #[test]
    fn the_checked_in_budget_is_a_count() {
        let root = process::workspace_root();
        assert!(budget(&root).is_ok(), "{BUDGET} parses");
    }
}
