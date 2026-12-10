//! AI Elements' components, the registry shadcn lists for what its own
//! registry lacks: a file tree. Their sources are vendored in
//! `xtask/ai-elements/`, copied unchanged from `vercel/ai-elements` at the
//! commit in `xtask/ai-elements.pin`, with the licence beside them.
//!
//! An AI Elements component has no `data-slot` and no `cn-*` class, so each
//! class list is named a slot here, by the component that renders it, its
//! element and the classes it begins with. A class written behind a
//! condition (`isSelected && "bg-muted"`) carries that state as a key
//! (`aria-selected:bg-muted`).

use std::path::Path;

use anyhow::{Result, bail};

use super::Row;
use super::classes::Classifier;
use super::source::{self, Class, Origin, Sources};

/// Where the vendored sources are, from the workspace root.
pub const DIR: &str = "xtask/ai-elements";

/// The file tree, as AI Elements names its registry item.
pub const FILE_TREE: &str = "file-tree";

/// An element of a component, and the slot its classes style.
struct Slot {
    /// The component that renders it: `export const FileTreeFolder`.
    function: &'static str,
    /// Its JSX tag.
    element: &'static str,
    /// What its class list begins with, where the tag alone is ambiguous.
    begins: &'static str,
    slot: &'static str,
}

const fn slot(
    function: &'static str,
    element: &'static str,
    begins: &'static str,
    slot: &'static str,
) -> Slot {
    Slot {
        function,
        element,
        begins,
        slot,
    }
}

/// `file-tree.tsx`'s elements. A folder's chevron and name are buttons
/// inside its row; the folder icons are one part, open or closed.
const FILE_TREE_SLOTS: [Slot; 15] = [
    slot("FileTree", "div", "rounded-lg", "file-tree"),
    slot("FileTree", "div", "p-2", "file-tree-content"),
    slot("FileTreeIcon", "span", "", "file-tree-icon"),
    slot("FileTreeName", "span", "", "file-tree-name"),
    slot("FileTreeFolder", "div", "flex", "file-tree-folder"),
    slot(
        "FileTreeFolder",
        "button",
        "flex shrink-0",
        "file-tree-trigger",
    ),
    slot(
        "FileTreeFolder",
        "ChevronRightIcon",
        "",
        "file-tree-chevron",
    ),
    slot(
        "FileTreeFolder",
        "button",
        "flex min-w-0",
        "file-tree-label",
    ),
    slot(
        "FileTreeFolder",
        "FolderOpenIcon",
        "",
        "file-tree-folder-icon",
    ),
    slot("FileTreeFolder", "FolderIcon", "", "file-tree-folder-icon"),
    slot("FileTreeFolder", "div", "ml-4", "file-tree-group"),
    slot("FileTreeFile", "div", "flex", "file-tree-file"),
    slot("FileTreeFile", "span", "", "file-tree-spacer"),
    slot("FileTreeFile", "FileIcon", "", "file-tree-file-icon"),
    slot("FileTreeActions", "div", "", "file-tree-actions"),
];

/// The conditions the components add classes behind, as the state each
/// stands for.
const CONDITIONS: [(&str, &str); 2] = [
    ("isSelected", "aria-selected"),
    ("isExpanded", "aria-expanded"),
];

/// The component `export const` declares around `at`.
fn component_at(text: &str, at: usize) -> Option<&str> {
    let start = text[..at].rfind("export const ")? + "export const ".len();
    text[start..].split(|c: char| !c.is_alphanumeric()).next()
}

/// The JSX tag of the element whose attributes hold `at`.
fn element_at(text: &str, at: usize) -> Option<&str> {
    let open = text[..at].rfind('<')? + 1;
    text[open..]
        .split(|c: char| !(c.is_alphanumeric() || c == '.'))
        .next()
}

/// The state a class is written behind: `isSelected && "bg-muted"`.
fn condition_of(text: &str, class: &Class) -> Result<Option<&'static str>> {
    let Some(quote) = text[..class.span.start].rfind(['"', '\'', '`']) else {
        return Ok(None);
    };
    let before = text[..quote].trim_end();
    let Some(guarded) = before.strip_suffix("&&") else {
        return Ok(None);
    };
    let name = guarded
        .trim_end()
        .rsplit(|c: char| !c.is_alphanumeric())
        .next()
        .unwrap_or_default();
    match CONDITIONS.iter().find(|(condition, _)| *condition == name) {
        Some((_, state)) => Ok(Some(state)),
        None => bail!(
            "`{}` is added behind `{name}`, which names no state",
            class.text
        ),
    }
}

/// The slot of the class list `classes`, written on `element` in `function`.
fn slot_of(function: &str, element: &str, classes: &[Class]) -> Result<&'static str> {
    let list = classes
        .iter()
        .map(|c| c.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    FILE_TREE_SLOTS
        .iter()
        .find(|s| s.function == function && s.element == element && list.starts_with(s.begins))
        .map(|s| s.slot)
        .ok_or_else(|| {
            anyhow::anyhow!("`<{element} className=\"{list}\">` in {function} names no slot")
        })
}

/// Every class of `component`, read from its vendored source, with its fate.
pub fn rows(
    root: &Path,
    component: &'static str,
    classifier: &Classifier<'_>,
    sources: &mut Sources,
) -> Result<Vec<Row>> {
    let path = format!("{DIR}/{component}.tsx");
    let text = super::read(&root.join(&path))?;
    let file = sources.add(path, text.clone());
    let mut rows = Vec::new();
    for (_, _, classes) in source::component(&text, file).parts {
        let Some(first) = classes.first() else {
            continue;
        };
        let at = first.span.start;
        let (Some(function), Some(element)) = (component_at(&text, at), element_at(&text, at))
        else {
            bail!(
                "{component}.tsx: `{}` is in no component's element",
                first.text
            );
        };
        let slot = slot_of(function, element, &classes)?;
        for class in classes {
            let class = match condition_of(&text, &class)? {
                Some(state) => Class {
                    text: format!("{state}:{}", class.text),
                    ..class
                },
                None => class,
            };
            rows.push(Row {
                component,
                origin: Origin::Slot {
                    function: function.to_owned(),
                },
                slot: slot.to_owned(),
                via: None,
                fate: classifier.classify(&class.text),
                class,
            });
        }
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = r#"export const FileTreeFile = ({ isSelected }) => (
  <div
    className={cn(
      "flex rounded px-2",
      isSelected && "bg-muted",
      className
    )}
  >
    <span className="size-4 shrink-0" />
  </div>
);"#;

    #[test]
    fn a_class_behind_a_condition_carries_its_state_and_each_list_its_slot() {
        let parts = source::component(TEXT, 0).parts;
        let lists: Vec<(String, Vec<String>)> = parts
            .iter()
            .map(|(_, _, classes)| {
                let at = classes[0].span.start;
                let slot = slot_of(
                    component_at(TEXT, at).unwrap(),
                    element_at(TEXT, at).unwrap(),
                    classes,
                )
                .unwrap();
                let texts = classes
                    .iter()
                    .map(|c| match condition_of(TEXT, c).unwrap() {
                        Some(state) => format!("{state}:{}", c.text),
                        None => c.text.clone(),
                    })
                    .collect();
                (slot.to_owned(), texts)
            })
            .collect();
        assert_eq!(
            lists,
            [
                (
                    "file-tree-file".to_owned(),
                    ["flex", "rounded", "px-2", "aria-selected:bg-muted"]
                        .map(str::to_owned)
                        .to_vec()
                ),
                (
                    "file-tree-spacer".to_owned(),
                    ["size-4", "shrink-0"].map(str::to_owned).to_vec()
                ),
            ]
        );
    }

    #[test]
    fn a_class_behind_an_unknown_condition_is_an_error() {
        let text = TEXT.replace("isSelected &&", "isHovered &&");
        let parts = source::component(&text, 0).parts;
        let muted = parts[0].2.iter().find(|c| c.text == "bg-muted").unwrap();
        assert!(condition_of(&text, muted).is_err());
    }
}
