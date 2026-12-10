//! What the macOS and Windows screen-reader bridges receive for each node
//! of an AccessKit tree, as text: one line per node, in the order a screen
//! reader steps through them (depth first, in document order), indented by
//! depth.
//!
//! The adapters that make these attributes are private and build only on
//! their own platform, so their mapping is copied here for the roles
//! eggshell emits; any other role prints as `unknown role`. [`MACOS`] and
//! [`WINDOWS`] name the versions copied, and a test fails when `Cargo.lock`
//! moves either, so the copy cannot drift.
//!
//! A line reads
//! `<AXRole>[:<AXSubrole>] [title=…] [value=…] [help=…] | <ControlType> [type=…] [name=…] [value=…] [range=…] [toggle=…] [selected=…] [help=…] [<pos>/<size>]`:
//! macOS's role, subrole, `accessibilityTitle`, `accessibilityValue` and
//! `accessibilityHelp`, then UI Automation's control type, its
//! `LocalizedControlType` where the node sets one (else UIA's default for
//! the control type), name, value, range value, toggle state, selection
//! state, full description, and position in its set.
//!
//! Both adapters filter nodes alike (AccessKit's `common_filter`). A printed
//! node is an accessibility element on macOS and a content and control
//! element on Windows. A node they leave out but whose children they keep
//! (an unnamed container) is not printed, its children taking its place; a
//! subtree they leave out (hidden, or clipped out of view) is one `ignored`
//! line.

use accesskit_consumer::{FilterResult, common_filter, common_filter_with_root_exception};
use egui::accesskit::{Action, ActionRequest, NodeId, Rect, Role, Toggled};
use egui_kittest::kittest::AccessKitNode;

/// The `accesskit_macos` whose `node.rs` the macOS column copies.
pub const MACOS: &str = "0.27.2";
/// The `accesskit_windows` whose `node.rs` the Windows column copies.
pub const WINDOWS: &str = "0.35.2";

/// Each role eggshell emits: macOS's `ns_role` and `ns_sub_role`, and
/// Windows's `control_type`. A role not listed prints as unknown.
const ROLES: &[(Role, &str, Option<&str>, &str)] = &[
    (Role::Window, "AXGroup", None, "Window"),
    (Role::GenericContainer, "AXUnknown", None, "Group"),
    (Role::Unknown, "AXUnknown", None, "Custom"),
    (Role::Label, "AXStaticText", None, "Text"),
    (Role::Image, "AXImage", None, "Image"),
    (Role::Link, "AXLink", None, "Hyperlink"),
    (Role::Heading, "Heading", None, "Text"),
    (Role::Button, "AXButton", None, "Button"),
    (Role::CheckBox, "AXCheckBox", None, "CheckBox"),
    (Role::Switch, "AXCheckBox", Some("AXSwitch"), "Button"),
    (Role::RadioButton, "AXRadioButton", None, "RadioButton"),
    (Role::RadioGroup, "AXRadioGroup", None, "Group"),
    (Role::ComboBox, "AXPopUpButton", None, "ComboBox"),
    (Role::ListBox, "AXList", None, "List"),
    (Role::ListBoxOption, "AXStaticText", None, "ListItem"),
    (Role::List, "AXList", None, "List"),
    (Role::ListItem, "AXGroup", None, "ListItem"),
    (Role::Menu, "AXMenu", None, "Menu"),
    (Role::MenuBar, "AXMenuBar", None, "MenuBar"),
    (Role::MenuItem, "AXMenuItem", None, "MenuItem"),
    (Role::MenuItemCheckBox, "AXMenuItem", None, "CheckBox"),
    (Role::MenuItemRadio, "AXMenuItem", None, "RadioButton"),
    (Role::Tab, "AXRadioButton", Some("AXTabButton"), "TabItem"),
    (Role::TabList, "AXTabGroup", None, "Tab"),
    (Role::TabPanel, "AXGroup", Some("AXTabPanel"), "Pane"),
    (Role::TextInput, "AXTextField", None, "Edit"),
    (Role::MultilineTextInput, "AXTextArea", None, "Edit"),
    (
        Role::SearchInput,
        "AXTextField",
        Some("AXSearchField"),
        "Edit",
    ),
    (Role::Slider, "AXSlider", None, "Slider"),
    (Role::SpinButton, "AXIncrementor", None, "Spinner"),
    (
        Role::ProgressIndicator,
        "AXProgressIndicator",
        None,
        "ProgressBar",
    ),
    (Role::Splitter, "AXSplitter", None, "Separator"),
    (Role::ScrollView, "AXUnknown", None, "Pane"),
    (Role::Group, "AXGroup", Some("AXApplicationGroup"), "Group"),
    (Role::Region, "AXGroup", Some("AXLandmarkRegion"), "Group"),
    (Role::Section, "AXGroup", None, "Group"),
    (Role::Figure, "AXGroup", None, "Group"),
    (Role::Article, "AXGroup", Some("AXDocumentArticle"), "Group"),
    (Role::Note, "AXGroup", Some("AXDocumentNote"), "Group"),
    (Role::Code, "AXGroup", Some("AXCodeStyleGroup"), "Text"),
    (Role::Form, "AXGroup", Some("AXLandmarkForm"), "Group"),
    (Role::Main, "AXGroup", Some("AXLandmarkMain"), "Group"),
    (Role::Banner, "AXGroup", Some("AXLandmarkBanner"), "Group"),
    (
        Role::Navigation,
        "AXGroup",
        Some("AXLandmarkNavigation"),
        "Group",
    ),
    (Role::Search, "AXGroup", Some("AXLandmarkSearch"), "Group"),
    (
        Role::Complementary,
        "AXGroup",
        Some("AXLandmarkComplementary"),
        "Group",
    ),
    (
        Role::ContentInfo,
        "AXGroup",
        Some("AXLandmarkContentInfo"),
        "Group",
    ),
    (Role::Toolbar, "AXToolbar", None, "ToolBar"),
    (Role::Dialog, "AXWindow", Some("AXDialog"), "Window"),
    (Role::AlertDialog, "AXWindow", Some("AXDialog"), "Window"),
    (Role::Alert, "AXGroup", Some("AXApplicationAlert"), "Text"),
    (
        Role::Status,
        "AXGroup",
        Some("AXApplicationStatus"),
        "StatusBar",
    ),
    (Role::Log, "AXGroup", Some("AXApplicationLog"), "Group"),
    (Role::Table, "AXTable", None, "Table"),
    (Role::Grid, "AXTable", None, "DataGrid"),
    (Role::RowGroup, "AXGroup", None, "Group"),
    (Role::Row, "AXRow", None, "DataItem"),
    (Role::Cell, "AXCell", None, "DataItem"),
    (Role::GridCell, "AXCell", None, "DataItem"),
    (Role::RowHeader, "AXCell", None, "DataItem"),
    (Role::ColumnHeader, "AXCell", None, "DataItem"),
    (Role::Tree, "AXOutline", None, "Tree"),
    (Role::TreeItem, "AXRow", Some("AXOutlineRow"), "TreeItem"),
];

fn role_entry(
    role: Role,
) -> Option<&'static (Role, &'static str, Option<&'static str>, &'static str)> {
    ROLES.iter().find(|(at, ..)| *at == role)
}

/// `label_is_exposed_in_value` of the macOS adapter.
fn mac_label_is_value(role: Role) -> bool {
    matches!(role, Role::Label | Role::ListBoxOption)
}

fn mac_role(node: &AccessKitNode<'_>) -> String {
    let role = node.role();
    let Some(&(_, ax, sub, _)) = role_entry(role) else {
        return format!("unknown role {role:?}");
    };
    let toggle_button = role == Role::Button && node.toggled().is_some();
    let (ax, sub) = if toggle_button {
        ("AXCheckBox", Some("AXToggle"))
    } else {
        (ax, sub)
    };
    match sub {
        Some(sub) => format!("{ax}:{sub}"),
        None => ax.to_owned(),
    }
}

fn mac_title(node: &AccessKitNode<'_>) -> Option<String> {
    if node.is_root() && node.role() == Role::Window || mac_label_is_value(node.role()) {
        return None;
    }
    node.label()
}

fn mac_value(node: &AccessKitNode<'_>) -> Option<String> {
    if let Some(toggled) = node.toggled() {
        return Some((toggled != Toggled::False).to_string());
    }
    if node.role() == Role::Tab {
        return Some(node.is_selected().unwrap_or(false).to_string());
    }
    if mac_label_is_value(node.role())
        && let Some(label) = node.label()
    {
        return Some(format!("{label:?}"));
    }
    if let Some(value) = node.value() {
        return Some(format!("{value:?}"));
    }
    node.numeric_value().map(|value| value.to_string())
}

fn mac(node: &AccessKitNode<'_>) -> String {
    let mut out = mac_role(node);
    if let Some(title) = mac_title(node) {
        out.push_str(&format!(" title={title:?}"));
    }
    if let Some(value) = mac_value(node) {
        out.push_str(&format!(" value={value}"));
    }
    if let Some(help) = node.description() {
        out.push_str(&format!(" help={help:?}"));
    }
    out
}

/// `is_selection_item_pattern_supported` of the Windows adapter.
fn uia_selection_item(node: &AccessKitNode<'_>) -> bool {
    match node.role() {
        Role::RadioButton | Role::MenuItemRadio => {
            matches!(node.toggled(), Some(Toggled::True | Toggled::False))
        }
        Role::ListBoxOption | Role::ListItem | Role::Tab | Role::TreeItem => {
            node.is_selected().is_some()
        }
        Role::GridCell => true,
        _ => false,
    }
}

fn uia(node: &AccessKitNode<'_>) -> String {
    let role = node.role();
    let mut out = match role_entry(role) {
        Some(&(.., control_type)) => control_type.to_owned(),
        None => format!("unknown role {role:?}"),
    };
    if let Some(localized) = node.role_description() {
        out.push_str(&format!(" type={localized:?}"));
    }
    let name = if node.label_comes_from_value() {
        node.value()
    } else {
        node.label()
    };
    if let Some(name) = name {
        out.push_str(&format!(" name={name:?}"));
    }
    if node.has_value()
        && !node.label_comes_from_value()
        && let Some(value) = node.value()
    {
        out.push_str(&format!(" value={value:?}"));
    }
    if let Some(value) = node.numeric_value() {
        out.push_str(&format!(" range={value}"));
    }
    let selection_item = uia_selection_item(node);
    if let Some(toggled) = node.toggled().filter(|_| !selection_item) {
        out.push_str(&format!(" toggle={toggled:?}"));
    }
    if selection_item {
        let selected = match role {
            Role::RadioButton | Role::MenuItemRadio => node.toggled() == Some(Toggled::True),
            _ => node.is_selected().unwrap_or(false),
        };
        out.push_str(&format!(" selected={selected}"));
    }
    if let Some(help) = node.description() {
        out.push_str(&format!(" help={help:?}"));
    }
    if let (Some(at), Some(of)) = (
        node.position_in_set(),
        node.size_of_set_from_container(&common_filter),
    ) {
        out.push_str(&format!(" {}/{of}", at + 1));
    }
    out
}

/// The tree under `root` as macOS and Windows receive it.
pub fn platform_outline(root: AccessKitNode<'_>) -> String {
    fn walk(node: AccessKitNode<'_>, depth: usize, out: &mut String) {
        for child in node.children() {
            match common_filter(&child) {
                FilterResult::ExcludeNode => walk(child, depth, out),
                FilterResult::ExcludeSubtree => {
                    out.push_str(&format!(
                        "{}ignored {:?} {:?}\n",
                        "  ".repeat(depth),
                        child.role(),
                        child.label().unwrap_or_default()
                    ));
                }
                FilterResult::Include => {
                    out.push_str(&format!(
                        "{}{} | {}\n",
                        "  ".repeat(depth),
                        mac(&child),
                        uia(&child)
                    ));
                    walk(child, depth + 1, out);
                }
            }
        }
    }
    let mut out = String::new();
    walk(root, 0, &mut out);
    out
}

/// What VoiceOver asks of the app when its cursor reaches `node`, as
/// accesskit_macos passes it on: with "keyboard focus follows the VoiceOver
/// cursor" it focuses the node (`setAccessibilityFocused:`), and in a list
/// it selects the item (`setAccessibilitySelected:`), which the adapter
/// turns into a click.
pub fn voiceover_reaches(node: &AccessKitNode<'_>) -> Vec<ActionRequest> {
    let mut requests = Vec::new();
    if node.is_focusable(&common_filter) {
        requests.push(request(node, Action::Focus));
    }
    let item_like = node.is_item_like() && node.role() != Role::Tab;
    if node.is_clickable(&common_filter)
        && item_like
        && node.is_selectable()
        && node.is_selected() != Some(true)
    {
        requests.push(request(node, Action::Click));
    }
    requests
}

/// What VoiceOver asks of the app on VO-Space over `node`
/// (`accessibilityPerformPress`), as accesskit_macos passes it on.
pub fn voiceover_presses(node: &AccessKitNode<'_>) -> Option<ActionRequest> {
    node.is_clickable(&common_filter)
        .then(|| request(node, Action::Click))
}

fn request(node: &AccessKitNode<'_>, action: Action) -> ActionRequest {
    let (target_node, target_tree) = node.locate();
    ActionRequest {
        action,
        target_tree,
        target_node,
        data: None,
    }
}

/// The screen-reader bridge a walk goes through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    /// VoiceOver's next item (VO-Right) over `accessibilityChildren`.
    MacOs,
    /// A UI Automation `TreeWalker` over the control view, through
    /// `Navigate` as accesskit_windows answers it.
    Windows,
}

/// One place a screen reader's next-item command stops.
#[derive(Clone, Debug)]
pub struct Stop {
    /// The node as the platform reads it.
    pub read: String,
    /// Its name, or its value where the name is the value.
    pub name: String,
    /// Its frame: `None` where the node has no bounds, which macOS reads
    /// as `NSRect::ZERO` and Windows as an empty rectangle.
    pub frame: Option<Rect>,
    pub id: NodeId,
    /// The stops it is inside, outermost first.
    pub inside: Vec<NodeId>,
    /// Whether any stop is inside it.
    pub holds: bool,
}

/// The stops of a screen reader's next-item command from the first node
/// under `root` to the last, as `platform` hands the tree over.
pub fn next_items<'a>(root: AccessKitNode<'a>, platform: Platform) -> Vec<Stop> {
    let read = |node: &AccessKitNode<'_>| match platform {
        Platform::MacOs => mac(node),
        Platform::Windows => uia(node),
    };
    let inside = |node: &AccessKitNode<'_>| {
        let mut inside = Vec::new();
        let mut at = node.filtered_parent(&common_filter_with_root_exception);
        while let Some(parent) = at.filter(|parent| parent.id() != root.id()) {
            inside.push(parent.locate().0);
            at = parent.filtered_parent(&common_filter_with_root_exception);
        }
        inside.reverse();
        inside
    };
    let stop = |node: AccessKitNode<'_>| Stop {
        read: read(&node),
        name: node.label().or_else(|| node.value()).unwrap_or_default(),
        frame: node.bounding_box(),
        id: node.locate().0,
        inside: inside(&node),
        holds: node.filtered_children(common_filter).next().is_some(),
    };
    let mut stops = Vec::new();
    match platform {
        Platform::MacOs => {
            fn walk<'n>(node: AccessKitNode<'n>, out: &mut Vec<AccessKitNode<'n>>) {
                for child in node.filtered_children(common_filter) {
                    out.push(child);
                    walk(child, out);
                }
            }
            let mut nodes = Vec::new();
            walk(root, &mut nodes);
            stops.extend(nodes.into_iter().map(stop));
        }
        Platform::Windows => {
            let next = |node: AccessKitNode<'a>| -> Option<AccessKitNode<'a>> {
                if let Some(child) = node.filtered_children(common_filter).next() {
                    return Some(child);
                }
                let mut at = node;
                loop {
                    if let Some(sibling) = at.following_filtered_siblings(common_filter).next() {
                        return Some(sibling);
                    }
                    at = at
                        .filtered_parent(&common_filter_with_root_exception)
                        .filter(|parent| parent.id() != root.id())?;
                }
            };
            let mut at = root.filtered_children(common_filter).next();
            while let Some(node) = at {
                stops.push(stop(node));
                at = next(node);
            }
        }
    }
    stops
}

/// The stops from the first named `first` to the last named `last`.
pub fn stops_between<'s>(stops: &'s [Stop], first: &str, last: &str) -> &'s [Stop] {
    let from = stops
        .iter()
        .position(|stop| stop.name == first)
        .unwrap_or_else(|| panic!("a stop named {first:?}"));
    let to = stops
        .iter()
        .rposition(|stop| stop.name == last)
        .unwrap_or_else(|| panic!("a stop named {last:?}"));
    &stops[from..=to]
}

/// What would lead a screen reader's next item astray among `walked`, a
/// run of `all`: a stop with no frame, one outside the frame of a stop it
/// is in, one inside the frame of a group it is not in, and a control met
/// before one that is above it or to its left on the same line.
pub fn wayward(all: &[Stop], walked: &[Stop]) -> Vec<String> {
    const SLACK: f64 = 0.5;
    let within = |inner: Rect, outer: Rect| {
        inner.x0 >= outer.x0 - SLACK
            && inner.y0 >= outer.y0 - SLACK
            && inner.x1 <= outer.x1 + SLACK
            && inner.y1 <= outer.y1 + SLACK
    };
    let frame = |id: NodeId| {
        all.iter()
            .find(|stop| stop.id == id)
            .and_then(|stop| stop.frame)
    };
    let name = |id: NodeId| {
        all.iter()
            .find(|stop| stop.id == id)
            .map_or_else(String::new, |stop| stop.read.clone())
    };
    let mut problems = Vec::new();
    for stop in walked {
        let Some(own) = stop.frame.filter(|frame| frame.area() > 0.0) else {
            problems.push(format!("{} has no frame", stop.read));
            continue;
        };
        for &parent in &stop.inside {
            if let Some(outer) = frame(parent).filter(|outer| !within(own, *outer)) {
                problems.push(format!(
                    "{} {own:?} is outside {} {outer:?}, which it is in",
                    stop.read,
                    name(parent)
                ));
            }
        }
        for group in all.iter().filter(|other| {
            other.holds
                && other.id != stop.id
                && !stop.inside.contains(&other.id)
                && !other.inside.contains(&stop.id)
        }) {
            if group
                .frame
                .is_some_and(|outer| outer.area() > 0.0 && within(own, outer))
            {
                problems.push(format!(
                    "{} lies inside {}, which it is not in",
                    stop.read, group.read
                ));
            }
        }
    }
    let controls: Vec<(&Stop, Rect)> = walked
        .iter()
        .filter(|stop| !stop.holds)
        .filter_map(|stop| stop.frame.map(|frame| (stop, frame)))
        .collect();
    for pair in controls.windows(2) {
        let [(a, at), (b, bt)] = pair else { continue };
        let above = bt.y1 <= at.y0 + SLACK;
        let same_line = bt.y0 < at.y1 && at.y0 < bt.y1;
        if above || (same_line && bt.x1 <= at.x0 + SLACK) {
            problems.push(format!(
                "{} comes after {}, which is below it or to its right",
                b.read, a.read
            ));
        }
    }
    problems
}

/// The walk as text: one stop a line, indented by how many stops it is in.
pub fn walked(stops: &[Stop]) -> String {
    stops
        .iter()
        .map(|stop| format!("{}{}\n", "  ".repeat(stop.inside.len()), stop.read))
        .collect()
}
