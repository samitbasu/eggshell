//! Which accessibility node a widget is inside: the node of the nearest
//! group around it in the layout, so that a screen reader hears the context
//! ("Sample rate, in Audio") instead of a flat list of controls.
//!
//! egui places a node inside the first ancestor that already has one when
//! the node is made, and never moves it. The draw walk makes a group's node
//! before any of its members', so each `Ui` it opens is put inside the group
//! it is drawn in. This module is the one place that does so.

use egui::{Id, Role, Ui, UiBuilder};

/// Whether a node of `role` holds the nodes of its layout subtree for
/// assistive technology. A control's descendants are its face, not its
/// members, so a control holds none.
pub(crate) fn holds_members(role: Role) -> bool {
    matches!(
        role,
        Role::Group
            | Role::RadioGroup
            | Role::Region
            | Role::Form
            | Role::Toolbar
            | Role::TabList
            | Role::TabPanel
            | Role::Navigation
            | Role::List
            | Role::ListItem
            | Role::MenuBar
            | Role::Menu
            | Role::ListBox
            | Role::Dialog
            | Role::AlertDialog
            | Role::Alert
            | Role::Status
            | Role::Log
            | Role::ScrollView
            | Role::Table
            | Role::RowGroup
            | Role::Row
            | Role::Cell
            | Role::RowHeader
            | Role::ColumnHeader
            | Role::Note
            | Role::Article
            | Role::Section
            | Role::Main
            | Role::Banner
            | Role::ContentInfo
            | Role::Complementary
            | Role::Search
            | Role::Figure
    )
}

/// `builder`, whose `Ui` goes inside `parent` if there is one, else where
/// egui puts it.
#[expect(
    clippy::disallowed_methods,
    reason = "the one place a `Ui` is put inside an accessibility node"
)]
pub(crate) fn inside(builder: UiBuilder, parent: Option<Id>) -> UiBuilder {
    match parent {
        Some(parent) => builder.accessibility_parent(parent),
        None => builder,
    }
}

/// Adds to the tree a group node of `role` named `label`, inside `parent`,
/// that no layout node draws: a run of a table's rows, or of a list's
/// options under one heading. Its id is `id`; its members name it as their
/// parent, and must be made after it.
pub(crate) fn virtual_group(ui: &mut Ui, id: Id, parent: Id, (role, label): (Role, String)) {
    ui.new_child(
        inside(UiBuilder::new(), Some(parent))
            .scope_id(id)
            .max_rect(ui.max_rect())
            .accessibility_role(role)
            .accessibility_label(label),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controls_hold_no_members() {
        for role in [
            Role::Button,
            Role::TextInput,
            Role::MenuItem,
            Role::Tab,
            Role::Link,
            Role::CheckBox,
            Role::RadioButton,
            Role::ListBoxOption,
            Role::Label,
            Role::GenericContainer,
        ] {
            assert!(!holds_members(role), "{role:?}");
        }
    }

    #[test]
    fn groups_hold_members() {
        for role in [Role::Group, Role::RadioGroup, Role::Dialog, Role::Cell] {
            assert!(holds_members(role), "{role:?}");
        }
    }
}
