//! `cargo xtask snapshots`: check, update or clean the golden images.
//!
//! The goldens are rendered by Mesa lavapipe so they are the same on every
//! machine; the child is pointed at its Vulkan driver explicitly.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::process;
use crate::steps::Step;

/// Where kittest writes goldens, relative to the workspace root.
const GOLDEN_DIR: &str = "tests/snapshots";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Fail on any difference from the goldens.
    Check,
    /// Regenerate the goldens and list what changed.
    Update,
    /// Delete the `.new.png`, `.diff.png` and `.old.png` files kittest leaves.
    Clean,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub mode: Mode,
    pub filter: Option<String>,
}

/// The workspace's whole test run with the goldens in it, as `cargo xtask ci`
/// runs it. `-p eggshell-ui --features snapshots` resolves the shared
/// dependencies' features differently from `--workspace` and rebuilds sixty-odd
/// crates, so the goldens ride in the one workspace build instead.
pub fn test_with_goldens() -> Result<()> {
    guarded(&golden_dir(), workspace_step)
}

fn golden_dir() -> PathBuf {
    process::workspace_root().join(GOLDEN_DIR)
}

pub fn run(plan: &Plan) -> Result<()> {
    let golden_dir = golden_dir();
    match plan.mode {
        Mode::Clean => {
            let removed = clean(&golden_dir)?;
            println!("removed {} stray file(s)", removed.len());
            Ok(())
        }
        Mode::Check => check(plan, &golden_dir),
        Mode::Update => update(plan, &golden_dir),
    }
}

fn check(plan: &Plan, golden_dir: &Path) -> Result<()> {
    let filters = test_filters(plan)?;
    guarded(golden_dir, |icd| renderer_step(plan, icd, &filters))
}

/// Runs the step `renderer` makes and fails on any stray image it leaves.
fn guarded(golden_dir: &Path, renderer: impl FnOnce(&Path) -> Step) -> Result<()> {
    let icd = lavapipe_icd()?;
    // Strays from an earlier failed run would otherwise read as mismatches now.
    clean(golden_dir)?;
    let result = renderer(&icd).run();
    let strays = strays(golden_dir)?;
    for stray in &strays {
        println!("mismatch: {}", stray.display());
    }
    if result.is_err() || !strays.is_empty() {
        bail!(
            "the snapshots differ from the goldens; open the .diff.png files above, \
             and if the change is intended run `cargo xtask snapshots --update` and \
             review the images in the diff"
        );
    }
    Ok(())
}

fn update(plan: &Plan, golden_dir: &Path) -> Result<()> {
    let icd = lavapipe_icd()?;
    clean(golden_dir)?;
    let filters = test_filters(plan)?;
    renderer_step(plan, &icd, &filters).run()?;
    clean(golden_dir)?;
    let changes = parse_changes(&process::git(&[
        "status",
        "--porcelain",
        "--untracked-files=all",
        "--",
        GOLDEN_DIR,
    ])?);
    if changes.is_empty() {
        println!("no golden changed");
    }
    for Change { kind, path } in changes {
        println!("{kind}: {path}");
    }
    Ok(())
}

/// The test run, with the software renderer selected for the child only.
fn renderer_step(plan: &Plan, icd: &Path, filters: &[String]) -> Step {
    let mut step = Step::cargo(
        "snapshots",
        &[
            "test",
            "--package",
            "eggshell-ui",
            "--features",
            "snapshots",
            "--test",
            "it",
            "--",
            "--nocapture",
        ],
    )
    .on_lavapipe(icd);
    if plan.mode == Mode::Update {
        step = step.with_env("UPDATE_SNAPSHOTS", "1");
    }
    if plan.filter.is_some() {
        step.args.push("--exact".to_owned());
    }
    step.args.extend(filters.iter().cloned());
    step
}

/// The libtest filters for `plan`: the whole `snapshots` module, or the exact
/// paths of the goldens its filter selects among the tests of the `it` binary.
fn test_filters(plan: &Plan) -> Result<Vec<String>> {
    let Some(name) = plan.filter.as_deref() else {
        return Ok(vec![MODULE.to_owned()]);
    };
    let (status, listing) = process::run_cargo(&list_args(), &[])?;
    if !status.success() {
        bail!("listing the snapshot tests failed: {status}");
    }
    let selected = selected_tests(&listing, name);
    if selected.is_empty() {
        bail!("no snapshot test matches `{name}`");
    }
    Ok(selected)
}

fn list_args() -> Vec<String> {
    [
        "test",
        "--package",
        "eggshell-ui",
        "--features",
        "snapshots",
        "--test",
        "it",
        "--",
        "--list",
        "--format",
        "terse",
        MODULE,
    ]
    .map(str::to_owned)
    .to_vec()
}

/// Every test of the workspace, the goldens among them, with the software
/// renderer selected for the child only.
fn workspace_step(icd: &Path) -> Step {
    Step::cargo(
        "test",
        &[
            "test",
            "--workspace",
            "--all-targets",
            "--features",
            "eggshell-ui/snapshots",
        ],
    )
    .on_lavapipe(icd)
}

/// The libtest path of the module the goldens are tests of.
const MODULE: &str = "snapshots::";

/// The tests in a `--list --format terse` `listing` that `name` selects: those
/// whose path, below [`MODULE`], contains `name`, or whose words (split at `_`
/// and `::`) hold the words of `name` in order, so that `controls_gallery_buttons`
/// reaches `controls_gallery_lyra_buttons_light` in a nested module too.
fn selected_tests(listing: &str, name: &str) -> Vec<String> {
    let words = |text: &str| -> Vec<String> {
        text.split(['_', ':'])
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let wanted = words(name);
    listing
        .lines()
        .filter_map(|line| line.strip_suffix(": test"))
        .filter(|path| path.starts_with(MODULE))
        .filter(|path| {
            let below = &path[MODULE.len()..];
            let mut have = words(below).into_iter();
            below.contains(name) || wanted.iter().all(|word| have.any(|other| other == *word))
        })
        .map(str::to_owned)
        .collect()
}

/// What kittest leaves beside a golden: `.new.png` and `.diff.png` from a
/// failed check, `.old.png` from an update.
fn is_stray(file_name: &str) -> bool {
    [".new.png", ".diff.png", ".old.png"]
        .iter()
        .any(|suffix| file_name.ends_with(suffix))
}

fn strays(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(found),
        Err(error) => return Err(error).with_context(|| format!("reading {}", dir.display())),
    };
    for entry in entries {
        let path = entry?.path();
        if path.is_dir() {
            found.extend(strays(&path)?);
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(is_stray)
        {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

fn clean(dir: &Path) -> Result<Vec<PathBuf>> {
    let found = strays(dir)?;
    for path in &found {
        fs::remove_file(path).with_context(|| format!("removing {}", path.display()))?;
        println!("removed {}", path.display());
    }
    Ok(found)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Modified,
    Removed,
}

impl std::fmt::Display for ChangeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Added => "added",
            Self::Modified => "modified",
            Self::Removed => "removed",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub kind: ChangeKind,
    pub path: String,
}

/// The golden images in `git status --porcelain` output.
fn parse_changes(porcelain: &str) -> Vec<Change> {
    porcelain
        .lines()
        .filter_map(|line| {
            let (status, path) = (line.get(..2)?, line.get(3..)?);
            if !path.ends_with(".png") || is_stray(path) {
                return None;
            }
            let kind = if status == "??" || status.contains('A') {
                ChangeKind::Added
            } else if status.contains('D') {
                ChangeKind::Removed
            } else {
                ChangeKind::Modified
            };
            Some(Change {
                kind,
                path: path.to_owned(),
            })
        })
        .collect()
}

/// The lavapipe ICD manifest of this machine's architecture.
pub fn lavapipe_icd() -> Result<PathBuf> {
    let dirs = icd_dirs(std::env::var("XDG_DATA_DIRS").ok().as_deref());
    let arch = std::env::consts::ARCH;
    find_lavapipe_icd(&dirs, arch).with_context(|| missing_lavapipe(&dirs, arch))
}

fn missing_lavapipe(dirs: &[PathBuf], arch: &str) -> String {
    format!(
        "Mesa lavapipe draws the goldens and screenshots the same on every machine, \
         but no lvp_icd.{arch}.json was found in {}; install it with {INSTALL_LAVAPIPE}",
        dirs.iter()
            .map(|dir| dir.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    )
}

const INSTALL_LAVAPIPE: &str = if cfg!(target_os = "macos") {
    "`brew install mesa vulkan-loader`"
} else {
    "the mesa-vulkan-drivers package (Fedora, Debian and Ubuntu)"
};

/// Homebrew's manifests on Apple silicon; on Intel they are in `/usr/local`.
const HOMEBREW_ICDS: &[&str] = if cfg!(target_os = "macos") {
    &["/opt/homebrew/share/vulkan/icd.d"]
} else {
    &[]
};

fn icd_dirs(xdg_data_dirs: Option<&str>) -> Vec<PathBuf> {
    let data_dirs = xdg_data_dirs
        .filter(|dirs| !dirs.is_empty())
        .unwrap_or("/usr/local/share:/usr/share");
    data_dirs
        .split(':')
        .map(|dir| Path::new(dir).join("vulkan/icd.d"))
        .chain([PathBuf::from("/etc/vulkan/icd.d")])
        .chain(HOMEBREW_ICDS.iter().map(PathBuf::from))
        .collect()
}

/// macOS has one architecture's manifest, which Mesa may name `arm64`
/// where Rust says `aarch64`, so there any lavapipe manifest will do.
fn find_lavapipe_icd(dirs: &[PathBuf], arch: &str) -> Option<PathBuf> {
    let wanted = [format!("lvp_icd.{arch}.json"), "lvp_icd.json".to_owned()];
    wanted
        .iter()
        .flat_map(|name| dirs.iter().map(move |dir| dir.join(name)))
        .find(|path| path.is_file())
        .or_else(|| {
            cfg!(target_os = "macos")
                .then(|| dirs.iter().find_map(|dir| any_lavapipe_icd(dir)))
                .flatten()
        })
}

fn any_lavapipe_icd(dir: &Path) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("lvp_icd.") && name.ends_with(".json"))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempDir;

    fn plan(mode: Mode, filter: Option<&str>) -> Plan {
        Plan {
            mode,
            filter: filter.map(str::to_owned),
        }
    }

    #[test]
    fn check_selects_lavapipe_and_does_not_update() {
        let step = renderer_step(
            &plan(Mode::Check, None),
            Path::new("/icd/lvp.json"),
            &[MODULE.to_owned()],
        );
        assert_eq!(
            step.to_string(),
            "VK_ICD_FILENAMES=\"/icd/lvp.json\" VK_DRIVER_FILES=\"/icd/lvp.json\" \
             cargo test --package eggshell-ui --features snapshots --test it -- --nocapture snapshots::"
        );
    }

    #[test]
    fn the_workspace_run_carries_the_goldens_and_selects_lavapipe() {
        assert_eq!(
            workspace_step(Path::new("/icd/lvp.json")).to_string(),
            "VK_ICD_FILENAMES=\"/icd/lvp.json\" VK_DRIVER_FILES=\"/icd/lvp.json\" \
             cargo test --workspace --all-targets --features eggshell-ui/snapshots"
        );
    }

    #[test]
    fn update_sets_the_variable_for_the_child_and_filter_follows_the_separator() {
        let step = renderer_step(
            &plan(Mode::Update, Some("kaolin_nested")),
            Path::new("/i.json"),
            &["snapshots::kaolin_nested".to_owned()],
        );
        assert!(step.env.contains(&("UPDATE_SNAPSHOTS", "1".to_owned())));
        assert_eq!(
            step.args.last().map(String::as_str),
            Some("snapshots::kaolin_nested")
        );
        assert!(step.args.iter().any(|arg| arg == "--exact"));
        let separator = step.args.iter().position(|arg| arg == "--").unwrap();
        assert!(step.args.len() > separator + 1);
    }

    const LISTING: &str = "\
snapshots::controls_gallery_buttons_dark: test
snapshots::controls_gallery_buttons_light: test
snapshots::lyra::controls_gallery_lyra_buttons_dark: test
snapshots::lyra::controls_gallery_lyra_buttons_light: test
snapshots::lyra::controls_gallery_lyra_choices_light: test
snapshots::kaolin_nested_light: test
other::controls_gallery_buttons_light: test
snapshots::bench_like: benchmark
";

    #[test]
    fn a_filter_reaches_nested_tests_and_variants_of_the_same_golden() {
        assert_eq!(
            selected_tests(LISTING, "controls_gallery_buttons"),
            [
                "snapshots::controls_gallery_buttons_dark",
                "snapshots::controls_gallery_buttons_light",
                "snapshots::lyra::controls_gallery_lyra_buttons_dark",
                "snapshots::lyra::controls_gallery_lyra_buttons_light",
            ]
        );
    }

    #[test]
    fn a_filter_naming_a_nested_golden_selects_it_alone() {
        assert_eq!(
            selected_tests(LISTING, "controls_gallery_lyra_choices"),
            ["snapshots::lyra::controls_gallery_lyra_choices_light"]
        );
        assert_eq!(
            selected_tests(LISTING, "kaolin_nested"),
            ["snapshots::kaolin_nested_light"]
        );
        assert!(selected_tests(LISTING, "nothing_like_it").is_empty());
    }

    #[test]
    fn strays_are_new_and_diff_images_only() {
        assert!(is_stray("a.new.png"));
        assert!(is_stray("a.diff.png"));
        assert!(is_stray("a.old.png"));
        assert!(!is_stray("a.png"));
        assert!(!is_stray("renew.pngx"));
    }

    #[test]
    fn clean_removes_strays_below_the_directory_and_keeps_goldens() {
        let tmp = TempDir::new("strays");
        fs::create_dir(tmp.path().join("sub")).unwrap();
        for name in [
            "a.png",
            "a.new.png",
            "a.diff.png",
            "sub/b.diff.png",
            "notes.txt",
        ] {
            fs::write(tmp.path().join(name), "").unwrap();
        }
        assert_eq!(strays(tmp.path()).unwrap().len(), 3, "precondition");

        assert_eq!(clean(tmp.path()).unwrap().len(), 3);

        assert!(tmp.path().join("a.png").exists());
        assert!(tmp.path().join("notes.txt").exists());
        assert!(strays(tmp.path()).unwrap().is_empty());
    }

    #[test]
    fn a_missing_golden_directory_has_no_strays() {
        let tmp = TempDir::new("no-goldens");
        assert!(strays(&tmp.path().join("nope")).unwrap().is_empty());
    }

    #[test]
    fn porcelain_status_becomes_added_modified_and_removed() {
        let porcelain = "?? tests/snapshots/new.png\n\
                         A  tests/snapshots/staged.png\n \
                         M tests/snapshots/changed.png\n\
                         M  tests/snapshots/staged_change.png\n \
                         D tests/snapshots/gone.png\n\
                         ?? tests/snapshots/x.new.png\n\
                         ?? tests/snapshots/readme.txt\n";
        let kinds: Vec<_> = parse_changes(porcelain)
            .into_iter()
            .map(|change| (change.kind, change.path))
            .collect();
        assert_eq!(
            kinds,
            [
                (ChangeKind::Added, "tests/snapshots/new.png".to_owned()),
                (ChangeKind::Added, "tests/snapshots/staged.png".to_owned()),
                (
                    ChangeKind::Modified,
                    "tests/snapshots/changed.png".to_owned()
                ),
                (
                    ChangeKind::Modified,
                    "tests/snapshots/staged_change.png".to_owned()
                ),
                (ChangeKind::Removed, "tests/snapshots/gone.png".to_owned()),
            ]
        );
    }

    #[test]
    fn icd_directories_follow_xdg_with_the_defaults_and_etc() {
        assert_eq!(
            icd_dirs(Some("/a:/b"))[..3],
            [
                PathBuf::from("/a/vulkan/icd.d"),
                PathBuf::from("/b/vulkan/icd.d"),
                PathBuf::from("/etc/vulkan/icd.d")
            ]
        );
        assert_eq!(icd_dirs(None)[1], PathBuf::from("/usr/share/vulkan/icd.d"));
        assert_eq!(icd_dirs(Some("")).len(), 3 + HOMEBREW_ICDS.len());
    }

    #[test]
    fn a_missing_lavapipe_says_where_it_looked_and_how_to_install_it() {
        let dirs = [
            PathBuf::from("/a/vulkan/icd.d"),
            PathBuf::from("/b/vulkan/icd.d"),
        ];
        let message = missing_lavapipe(&dirs, "aarch64");
        assert!(
            message
                .contains("no lvp_icd.aarch64.json was found in /a/vulkan/icd.d, /b/vulkan/icd.d;"),
            "{message}"
        );
        assert!(
            message.ends_with(&format!("install it with {INSTALL_LAVAPIPE}")),
            "{message}"
        );
        if cfg!(target_os = "macos") {
            assert!(
                message.contains("brew install mesa vulkan-loader"),
                "{message}"
            );
        }
    }

    #[test]
    fn the_icd_of_the_right_architecture_is_found() {
        let tmp = TempDir::new("icd");
        let early = tmp.path().join("early");
        let late = tmp.path().join("late");
        fs::create_dir_all(&early).unwrap();
        fs::create_dir_all(&late).unwrap();
        fs::write(early.join("lvp_icd.i686.json"), "").unwrap();
        fs::write(early.join("radeon_icd.x86_64.json"), "").unwrap();
        fs::write(late.join("lvp_icd.x86_64.json"), "").unwrap();
        let dirs = [early, late.clone()];

        assert_eq!(
            find_lavapipe_icd(&dirs, "x86_64"),
            Some(late.join("lvp_icd.x86_64.json"))
        );
        if cfg!(not(target_os = "macos")) {
            assert_eq!(find_lavapipe_icd(&dirs, "aarch64"), None);
        }
    }
}
