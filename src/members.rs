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

/// Where a node goes for assistive technology, in place of the group it is
/// drawn in.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Parent {
    /// Inside the node of this id: a table's cell inside its row.
    Node(Id),
    /// Inside a group that no layout node draws, made by its first member.
    Virtual(VirtualGroup),
}

/// A group node that no layout node draws: a run of a table's rows under a
/// group row, a palette's commands under a heading, the members of a toggle
/// group wherever they sit. Its first member to be drawn adds it, inside
/// the group that member is drawn in, so every member names all of it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct VirtualGroup {
    pub(crate) id: Id,
    pub(crate) role: Role,
    /// Its name: a copy of the heading's text, which the list may have
    /// left out of view, or none.
    pub(crate) name: Option<String>,
}

impl VirtualGroup {
    /// Adds the group inside `parent`, unless it is in the tree already,
    /// and returns its id. With AccessKit off there is no tree to add it to.
    pub(crate) fn add(&self, ui: &mut Ui, parent: Option<Id>) -> Option<Id> {
        let ctx = ui.ctx().clone();
        if !crate::builder::accesskit_is_on(&ctx) {
            return parent;
        }
        if !ctx.has_accesskit_node(self.id) {
            let builder = inside(UiBuilder::new(), parent)
                .scope_id(self.id)
                .max_rect(ui.max_rect())
                .accessibility_role(self.role);
            let builder = match &self.name {
                Some(name) => builder.accessibility_label(name.clone()),
                None => builder,
            };
            ui.new_child(builder);
        }
        Some(self.id)
    }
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
