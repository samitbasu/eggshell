//! `cargo xtask shadcn-import`: reads shadcn's components (the registry
//! `.tsx` and each style's CSS) at the pinned commit (`xtask/shadcn.pin`),
//! maps every Tailwind class onto eggshell, and writes each widget's `Sheet`
//! rules with a report of how each class mapped and what does not yet.
//! `--write` puts the rules of the migrated widgets into the shadcn preset's
//! crate (`src/sheets/`); `--check` fails if those are not what the pinned
//! source gives.

mod ai_elements;
mod classes;
mod emit;
mod registry;
mod source;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use miette::{GraphicalReportHandler, GraphicalTheme, LabeledSpan, MietteDiagnostic, NamedSource};

use classes::{Classifier, Fate, Gap, Radius, TwTable};
use emit::{Home, Upstream};
use registry::Style;
use source::{Class, Origin, Sources};

/// The components of the spike, by their registry file name.
const COMPONENTS: [&str; 37] = [
    "accordion",
    "alert",
    "alert-dialog",
    "button",
    "badge",
    "card",
    "checkbox",
    "combobox",
    "command",
    "dialog",
    "dropdown-menu",
    "field",
    "hover-card",
    "input",
    "input-group",
    "item",
    "menubar",
    "navigation-menu",
    "popover",
    "radio-group",
    "select",
    "separator",
    "sheet",
    "slider",
    "sonner",
    "switch",
    "table",
    "tabs",
    "textarea",
    "toggle",
    "tooltip",
    "skeleton",
    "spinner",
    "progress",
    "resizable",
    "button-group",
    "sidebar",
];

/// The widgets whose `Sheet` rules are emitted, and how eggshell names
/// their shadcn variants and sizes where it names them differently.
const WIDGETS: [emit::Widget; 36] = [
    emit::Widget {
        component: "button",
        home: Home::Core("button"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[("in-data-[slot=button-group]", "data-[within=button-group]")],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "input",
        home: Home::Core("input"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "input-group",
        home: Home::Core("input"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[
            emit::Base {
                part: "Input",
                component: "input",
            },
            emit::Base {
                part: "Textarea",
                component: "textarea",
            },
        ],
        aliases: &[("input", "input-group-control")],
        relations: &[
            emit::Relation {
                variants: "has-[>[data-align=inline-start]]:[&>input]",
                part: "Input",
                key: ("addon", "inline-start"),
            },
            emit::Relation {
                variants: "has-[>[data-align=inline-end]]:[&>input]",
                part: "Input",
                key: ("addon", "inline-end"),
            },
        ],
        slot_aliases: &[("input-group-control", &["input-group-textarea"])],
        inherited: &[("group-data-[disabled=true]/input-group", "disabled")],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "select",
        home: Home::Core("select"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &SELECT,
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &SELECT_ABSENT,
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "combobox",
        home: Home::Feature {
            module: "command",
            feature: "command",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &COMBOBOX,
        parts: None,
        bases: &[emit::Base {
            part: "Input",
            component: "input-group",
        }],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &COMBOBOX_ABSENT,
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "command",
        home: Home::Feature {
            module: "command",
            feature: "command",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &COMMAND,
        parts: None,
        bases: &[emit::Base {
            part: "InputGroup",
            component: "input-group",
        }],
        aliases: &[("cmdk-group-heading", "command-group-heading")],
        relations: &[],
        slot_aliases: &[],
        inherited: &[(
            "group-data-[checked=true]/command-item",
            "data-[checked=true]",
        )],
        absent: &[],
        // A palette's list is flat, with no element for a group: the list is
        // its one group, whose `p-1` sits inside the scrolling list as shadcn's.
        copies: &[("Group", &["List"])],
        guards: &[],
    },
    emit::Widget {
        component: "dropdown-menu",
        home: Home::Core("menu"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &MENU,
        parts: Some("Part"),
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &MENU_ABSENT,
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "separator",
        home: Home::Core("separator"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "toggle",
        home: Home::Core("toggle"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[emit::Assumed {
            variant: "aria-invalid",
            fact: emit::Fact::Never,
            why: "a toggle is never invalid",
        }],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        // Radix marks a pressed toggle both ways; eggshell keys it once.
        inherited: &[("data-[state=on]", "aria-pressed")],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "tooltip",
        home: Home::Core("tooltip"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &[(
            "tooltip-arrow",
            "the overlay draws the arrow, filled like the content",
        )],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "checkbox",
        home: Home::Core("checkbox"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[
            // A card holds its one control, so the card has a focused
            // control when this one is focused.
            (
                "group-has-[:focus-visible]/field-label",
                "data-[card=true]:focus-visible",
            ),
            ("group-has-disabled/field", "disabled"),
        ],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "radio-group",
        home: Home::Core("radio"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: Some("Part"),
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[
            // A card holds its one control, so the card has a focused
            // control when this one is focused.
            (
                "group-has-[:focus-visible]/field-label",
                "data-[card=true]:focus-visible",
            ),
        ],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "switch",
        home: Home::Core("switch"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[
            // A card holds its one control, so the card has a focused
            // control when this one is focused.
            (
                "group-has-[:focus-visible]/field-label",
                "data-[card=true]:focus-visible",
            ),
            ("group-data-[size=default]/switch", "data-[size=default]"),
            ("group-data-[size=sm]/switch", "data-[size=sm]"),
        ],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "field",
        home: Home::Core("field"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[
            ("group-data-[disabled=true]/field", "disabled"),
            // A label that holds its field is a choice card, which eggshell
            // knows as it builds it.
            ("has-[>[data-slot=field]]", "data-[card=true]"),
            (
                "not-has-[:disabled,[data-disabled]]",
                "not-data-[disabled-control=true]",
            ),
        ],
        absent: &FIELD_ABSENT,
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "table",
        home: Home::Core("table"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[("table-cell", &["table-footer-cell"])],
        inherited: &[("data-[state=selected]", "aria-selected")],
        absent: &[
            ("table-container", "the table scrolls in its own scroller"),
            ("table-caption", "eggshell's table has no caption"),
        ],
        copies: &[("Cell", &["FooterCell"])],
        guards: &[],
    },
    emit::Widget {
        component: "hover-card",
        home: Home::Feature {
            module: "hover_card",
            feature: "hover-card",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "dialog",
        home: Home::Feature {
            module: "dialog",
            feature: "dialog",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &DIALOG_ABSENT,
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "alert-dialog",
        home: Home::Feature {
            module: "dialog",
            feature: "dialog",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &ALERT_DIALOG,
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &ALERT_DIALOG_ABSENT,
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "sheet",
        home: Home::Feature {
            module: "dialog",
            feature: "dialog",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &SHEET_ABSENT,
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "popover",
        home: Home::Feature {
            module: "dialog",
            feature: "dialog",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &POPOVER_ABSENT,
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "alert",
        home: Home::Feature {
            module: "alert",
            feature: "alert",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "menubar",
        home: Home::Feature {
            module: "menubar",
            feature: "menubar",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &MENU,
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &MENUBAR_ABSENT,
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "navigation-menu",
        home: Home::Feature {
            module: "navigation_menu",
            feature: "navigation-menu",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &NAVIGATION_MENU,
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &NAVIGATION_MENU_ABSENT,
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "badge",
        home: Home::Feature {
            module: "badge",
            feature: "badge",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        // A chip that can be clicked is shadcn's badge rendered as a link.
        inherited: &[("[a]", "data-[link=true]")],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "card",
        home: Home::Feature {
            module: "form",
            feature: "form",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &CARD_ABSENT,
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "item",
        home: Home::Feature {
            module: "form",
            feature: "form",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &ITEM_ABSENT,
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "slider",
        home: Home::Core("slider"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &SLIDER,
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "accordion",
        home: Home::Feature {
            module: "accordion",
            feature: "disclosure",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &ACCORDION,
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "sonner",
        home: Home::Feature {
            module: "notify",
            feature: "notify",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: Some("Part"),
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "skeleton",
        home: Home::Feature {
            module: "skeleton",
            feature: "skeleton",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "spinner",
        home: Home::Feature {
            module: "spinner",
            feature: "spinner",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "progress",
        home: Home::Core("progress"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &[(
            "progress-indicator",
            "eggshell paints the fill, to end straight at the value and follow the track's rounded end, in the look's range colour",
        )],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "tabs",
        home: Home::Core("tabs"),
        checked_in: true,
        variants: &[("line", &[])],
        sizes: &[],
        facts: &TABS,
        parts: None,
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "resizable",
        home: Home::Core("splitter"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &RESIZABLE,
        parts: Some("Part"),
        bases: &[],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        // Radix's separator says its own orientation in ARIA, and has the
        // keyboard focus itself; the splitter's line carries both as
        // attributes, since its hit area around it takes the focus.
        inherited: &[
            ("aria-[orientation=horizontal]", "data-horizontal"),
            ("focus-visible", "data-[focus-visible=true]"),
        ],
        absent: &RESIZABLE_ABSENT,
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "button-group",
        home: Home::Core("button_group"),
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &[],
        parts: None,
        bases: &[emit::Base {
            part: "Separator",
            component: "separator",
        }],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &[],
        absent: &[],
        copies: &[],
        guards: &[],
    },
    emit::Widget {
        component: "sidebar",
        home: Home::Feature {
            module: "sidebar",
            feature: "sidebar",
        },
        checked_in: true,
        variants: &[],
        sizes: &[],
        facts: &SIDEBAR,
        parts: None,
        bases: &[
            emit::Base {
                part: "Separator",
                component: "separator",
            },
            emit::Base {
                part: "MenuSkeletonIcon",
                component: "skeleton",
            },
            emit::Base {
                part: "MenuSkeletonText",
                component: "skeleton",
            },
        ],
        aliases: &[],
        relations: &[],
        slot_aliases: &[],
        inherited: &SIDEBAR_INHERITED,
        absent: &SIDEBAR_ABSENT,
        copies: &[],
        guards: &SIDEBAR_GUARDS,
    },
];

/// The states of the sidebar's other parts that a part carries as its own:
/// the sidebar's side, variant and collapse on its container and inner box,
/// and a menu button's size, mark and hover on its badge and action, which
/// it builds beside itself in its item.
const SIDEBAR_INHERITED: [(&str, &str); 15] = [
    ("has-data-[variant=inset]", "data-[variant=inset]"),
    ("group-data-[variant=floating]", "data-[variant=floating]"),
    ("group-data-[side=left]", "data-[side=left]"),
    ("group-data-[side=right]", "data-[side=right]"),
    ("group-data-[collapsible=icon]", "data-[collapsible=icon]"),
    (
        "group-data-[collapsible=offcanvas]",
        "data-[collapsible=offcanvas]",
    ),
    ("peer-data-[variant=inset]", "data-[variant=inset]"),
    ("peer-data-[state=collapsed]", "data-[state=collapsed]"),
    (
        "peer-data-[size=default]/menu-button",
        "data-[size=default]",
    ),
    ("peer-data-[size=sm]/menu-button", "data-[size=sm]"),
    ("peer-data-[size=lg]/menu-button", "data-[size=lg]"),
    ("peer-data-active/menu-button", "data-active"),
    // The item is the group its button and action are hovered in.
    ("peer-hover/menu-button", "group-hover"),
    ("group-hover/menu-item", "group-hover"),
    (
        "group-has-data-[sidebar=menu-action]/menu-item",
        "data-[action=true]",
    ),
];

/// The conditions shadcn's sidebar adds classes behind: its container is
/// padded around a floating or inset box and bordered beside a plain one,
/// and a menu action may show only while its item is hovered.
const SIDEBAR_GUARDS: [emit::Guarded; 2] = [
    emit::Guarded {
        test: r#"variant === "floating" || variant === "inset""#,
        holds: &["data-[variant=floating]", "data-[variant=inset]"],
        fails: &["data-[variant=sidebar]"],
    },
    emit::Guarded {
        test: "showOnHover",
        holds: &["data-[show-on-hover=true]"],
        fails: &[],
    },
];

/// The sidebar's states eggshell settles: a menu action shown on hover
/// stays shown while its item holds the focus, which the widget decides.
const SIDEBAR: [emit::Assumed; 1] = [emit::Assumed {
    variant: "group-focus-within/menu-item",
    fact: emit::Fact::Never,
    why: "a menu action shown on hover is shown, not hidden, while its item holds the focus",
}];

/// The parts of shadcn's sidebar that eggshell's does not draw: its box is
/// in the flow beside the inset, not fixed over a gap, its search field is a
/// text field, and its trigger is a ghost icon button, whose
/// `cn-sidebar-trigger` no style gives a rule.
const SIDEBAR_ABSENT: [(&str, &str); 4] = {
    const FLOW: &str = "eggshell's sidebar box is in the flow: it needs no fixed root or gap";
    [
        (
            "sidebar-input",
            "a sidebar's search field is a text field, which draws its own frame in the input's look",
        ),
        ("sidebar", FLOW),
        ("sidebar-gap", FLOW),
        (
            "sidebar-trigger",
            "the trigger is a ghost `icon-sm` button, drawn in the button's look",
        ),
    ]
};

/// eggshell's splitter turns its grip by swapping its width and height, and
/// its hit area, shadcn's `after:`, is a node of its own around its line.
const RESIZABLE: [emit::Assumed; 2] = {
    use emit::{Assumed, Fact::*};
    [
        Assumed {
            variant: "after",
            fact: Never,
            why: "the hit area is the splitter's `Area` part, around the line, a recorded exception",
        },
        Assumed {
            variant: "[&[aria-orientation=horizontal]>div]",
            fact: Never,
            why: "the grip of a splitter between stacked panes swaps its width and height, a recorded exception",
        },
    ]
};

/// The parts of shadcn's resizable that eggshell's splitter does not draw:
/// it is a handle only, between panes the app lays out.
const RESIZABLE_ABSENT: [(&str, &str); 1] = [(
    "resizable-panel-group",
    "the app lays out the panes; the splitter is a handle only",
)];

/// The parts of shadcn's item that a form's row does not draw: a row is an
/// item's content and actions, alone in its section.
const ITEM_ABSENT: [(&str, &str); 5] = {
    const ROW: &str = "a form's row is a title and its value";
    [
        ("item-group", ROW),
        ("item-separator", ROW),
        ("item-media", ROW),
        ("item-header", ROW),
        ("item-footer", ROW),
    ]
};

/// The parts of shadcn's field that eggshell does not draw: its choice
/// controls stand alone or in a card, not in sets and groups.
const FIELD_ABSENT: [(&str, &str); 5] = {
    const UNGROUPED: &str = "eggshell's choice fields are not set in groups";
    [
        ("field-set", UNGROUPED),
        ("field-group", UNGROUPED),
        ("field-separator", UNGROUPED),
        ("field-separator-content", UNGROUPED),
        ("field-error", "eggshell's choice fields show no error"),
    ]
};

/// eggshell's combobox says nothing matches only while nothing does.
const COMBOBOX: [emit::Assumed; 1] = [emit::Assumed {
    variant: "group-data-empty/combobox-content",
    fact: emit::Fact::Holds,
    why: "eggshell draws the empty note only while the list is empty",
}];

/// The parts of shadcn's combobox that eggshell's does not name: one value,
/// no chips or groups, and its own end buttons.
const COMBOBOX_ABSENT: [(&str, &str); 10] = {
    const ONE: &str = "eggshell's combobox picks one value, shown in its field";
    const BUTTON: &str = "shadcn's is an input-group button, whose look the combobox's sheet does not carry; the widget draws its own";
    [
        ("combobox-value", ONE),
        ("combobox-chips", ONE),
        ("combobox-chip", ONE),
        ("combobox-chip-remove", ONE),
        ("combobox-chip-input", ONE),
        ("combobox-chip-indicator-icon", ONE),
        ("input-group-button", BUTTON),
        (
            "combobox-group",
            "eggshell's combobox lists its options in one run",
        ),
        (
            "combobox-separator",
            "eggshell's combobox lists its options in one run",
        ),
        ("combobox-collection", "a list of the options, not drawn"),
    ]
};

/// The scrim behind a modal surface is the overlay's.
const SCRIM: &str = "the overlay draws the scrim behind a modal surface";

/// The parts of shadcn's dialog that eggshell's surface does not draw.
const DIALOG_ABSENT: [(&str, &str); 1] = [("dialog-overlay", SCRIM)];

/// eggshell's alert dialog has shadcn's default size only.
const ALERT_DIALOG: [emit::Assumed; 4] = {
    use emit::{Assumed, Fact::*};
    const DEFAULT: &str = "eggshell's alert dialog has the default size only";
    [
        Assumed {
            variant: "data-[size=default]",
            fact: Holds,
            why: DEFAULT,
        },
        Assumed {
            variant: "data-[size=sm]",
            fact: Never,
            why: DEFAULT,
        },
        Assumed {
            variant: "group-data-[size=default]/alert-dialog-content",
            fact: Holds,
            why: DEFAULT,
        },
        Assumed {
            variant: "group-data-[size=sm]/alert-dialog-content",
            fact: Never,
            why: DEFAULT,
        },
    ]
};

/// The parts of shadcn's alert dialog that eggshell's surface does not draw.
const ALERT_DIALOG_ABSENT: [(&str, &str); 4] = {
    const BUTTON: &str = "the footer's buttons are core buttons, in the look's variants";
    [
        ("alert-dialog-overlay", SCRIM),
        ("alert-dialog-media", "eggshell's alert dialog has no media"),
        ("alert-dialog-action", BUTTON),
        ("alert-dialog-cancel", BUTTON),
    ]
};

/// The parts of shadcn's sheet that eggshell's surface does not draw.
const SHEET_ABSENT: [(&str, &str); 1] = [("sheet-overlay", SCRIM)];

/// eggshell's navigation menu opens each panel under its own trigger
/// (shadcn's `viewport={false}`), and is built on Radix, whose open trigger is
/// `data-open`, not Base UI's `data-popup-open`.
const NAVIGATION_MENU: [emit::Assumed; 3] = {
    use emit::{Assumed, Fact::*};
    const RADIX: &str = "eggshell's navigation menu is Radix's: an open trigger is `data-open`";
    [
        Assumed {
            variant: "group-data-[viewport=false]/navigation-menu",
            fact: Holds,
            why: "eggshell's navigation menu has no shared viewport yet",
        },
        Assumed {
            variant: "data-popup-open",
            fact: Never,
            why: RADIX,
        },
        Assumed {
            variant: "group-data-popup-open/navigation-menu-trigger",
            fact: Never,
            why: RADIX,
        },
    ]
};

/// The parts of shadcn's navigation menu that eggshell's does not draw.
const NAVIGATION_MENU_ABSENT: [(&str, &str); 2] = {
    const VIEWPORT: &str = "eggshell's navigation menu has no shared viewport yet";
    [
        ("navigation-menu-viewport", VIEWPORT),
        ("navigation-menu-viewport-wrapper", VIEWPORT),
    ]
};

/// The parts of shadcn's popover that eggshell's does not draw: it holds
/// what the app builds.
const POPOVER_ABSENT: [(&str, &str); 3] = {
    const BODY: &str = "eggshell's popover holds what the app builds";
    [
        ("popover-header", BODY),
        ("popover-title", BODY),
        ("popover-description", BODY),
    ]
};

/// The parts of shadcn's card a form section does not draw: the section's
/// rows and title are its own.
const CARD_ABSENT: [(&str, &str); 6] = {
    const ROWS: &str = "a form section's rows and title are its own";
    [
        ("card-header", ROWS),
        ("card-title", ROWS),
        ("card-description", ROWS),
        ("card-action", ROWS),
        ("card-content", ROWS),
        ("card-footer", ROWS),
    ]
};

/// eggshell's sliders are horizontal, and Radix's thumb is a `<span>`,
/// which `:disabled` never matches: a disabled slider fades once, at its root.
const SLIDER: [emit::Assumed; 3] = {
    use emit::{Assumed, Fact::*};
    const HORIZONTAL: &str = "eggshell's sliders are horizontal only";
    [
        Assumed {
            variant: "disabled",
            fact: Never,
            why: "Radix's thumb is a span, which `:disabled` never matches",
        },
        Assumed {
            variant: "data-horizontal",
            fact: Holds,
            why: HORIZONTAL,
        },
        Assumed {
            variant: "data-vertical",
            fact: Never,
            why: HORIZONTAL,
        },
    ]
};

/// A checked command shows its mark, its shortcut too (#345): shadcn's
/// palette hides the mark beside a shortcut.
const COMMAND: [emit::Assumed; 1] = [emit::Assumed {
    variant: "group-has-data-[slot=command-shortcut]/command-item",
    fact: emit::Fact::Never,
    why: "a checked command shows its mark beside its shortcut (#345)",
}];

/// eggshell turns the accordion's one chevron rather than hiding it.
const ACCORDION: [emit::Assumed; 1] = [emit::Assumed {
    variant: "group-aria-expanded/accordion-trigger",
    fact: emit::Fact::Never,
    why: "eggshell turns the accordion's one chevron, never hides it",
}];

/// eggshell draws an open menu only: a closed one is gone.
const MENU: [emit::Assumed; 1] = [emit::Assumed {
    variant: "data-[state=closed]",
    fact: emit::Fact::Never,
    why: "eggshell draws a menu only while it is open",
}];

/// The parts of shadcn's dropdown menu that eggshell's does not name.
const MENU_ABSENT: [(&str, &str); 1] = [(
    "rtl-flip",
    "a submenu's chevron is a glyph of its trigger, last in the row",
)];

/// The parts of shadcn's menubar that eggshell's does not name: its menus
/// are dropdown menus, with one indicator part.
const MENUBAR_ABSENT: [(&str, &str); 2] = [
    MENU_ABSENT[0],
    (
        "menubar-radio-item-indicator",
        "a radio item's mark is drawn in the check item's indicator, whose classes are the same",
    ),
];

/// eggshell's select places its list in code, as either of Radix's
/// positions does, and keeps a `popper` list off the trigger by the menu's
/// offset.
const SELECT: [emit::Assumed; 5] = {
    use emit::{Assumed, Fact::*};
    const ALIGNED: &str = "the select's `Position` places the list, and an item-aligned \
                           list opens without motion in code";
    const OFFSET: &str = "the overlay keeps the list off its trigger by `MenuLook::gap`";
    [
        Assumed {
            variant: "data-[align-trigger=true]",
            fact: Never,
            why: ALIGNED,
        },
        Assumed {
            variant: "data-[side=bottom]",
            fact: Never,
            why: OFFSET,
        },
        Assumed {
            variant: "data-[side=top]",
            fact: Never,
            why: OFFSET,
        },
        Assumed {
            variant: "data-[side=left]",
            fact: Never,
            why: OFFSET,
        },
        Assumed {
            variant: "data-[side=right]",
            fact: Never,
            why: OFFSET,
        },
    ]
};

/// The parts of shadcn's select that eggshell's does not draw. Its options
/// are one group, `select-group`.
const SELECT_ABSENT: [(&str, &str); 3] = {
    const UNGROUPED: &str = "eggshell's select lists its options without groups";
    const SCROLLS: &str = "a list taller than its room scrolls in the overlay's own scroller";
    [
        ("select-label", UNGROUPED),
        ("select-separator", UNGROUPED),
        ("select-viewport", SCROLLS),
    ]
};

/// eggshell's tabs are horizontal, and their list has only the default look:
/// the `line` variant names no eggshell variant.
const TABS: [emit::Assumed; 7] = {
    use emit::{Assumed, Fact::*};
    const HORIZONTAL: &str = "eggshell's tabs are horizontal only";
    const DEFAULT: &str = "eggshell's tab list has only the default look";
    [
        Assumed {
            variant: "data-horizontal",
            fact: Holds,
            why: HORIZONTAL,
        },
        Assumed {
            variant: "data-vertical",
            fact: Never,
            why: HORIZONTAL,
        },
        Assumed {
            variant: "group-data-horizontal/tabs",
            fact: Holds,
            why: HORIZONTAL,
        },
        Assumed {
            variant: "group-data-vertical/tabs",
            fact: Never,
            why: HORIZONTAL,
        },
        Assumed {
            variant: "group-data-[variant=default]/tabs-list",
            fact: Holds,
            why: DEFAULT,
        },
        Assumed {
            variant: "group-data-[variant=line]/tabs-list",
            fact: Never,
            why: DEFAULT,
        },
        Assumed {
            variant: "data-[variant=line]",
            fact: Never,
            why: DEFAULT,
        },
    ]
};

/// The `sheets` module: `ShadcnStyle`, a variant per style in `styles`, a
/// module per migrated `component` and style, and `write`, which writes them
/// all for a style and theme, in the order of `components`. Each style's
/// variant and modules are behind its `style-*` feature.
fn index(styles: &[Style], components: &[(&str, Home)], shared: &[(&str, Home)]) -> String {
    let module = |style: &str, component: &str| format!("{style}_{}", component.replace('-', "_"));
    let mut out = String::from(
        "//! The widgets' rules in each shadcn style, generated from the pinned shadcn\n\
         //! source by `cargo xtask shadcn-import --write`; CI fails if they drift\n\
         //! (`--check`). Each rule's classes carry the shadcn class they came from.\n\
         //!\n\
         //! This file is generated too. Do not edit.\n\n\
         use crate::sheet::Sheet;\n\
         use egui::Theme;\n",
    );
    let features: Vec<String> = styles
        .iter()
        .map(|s| format!("feature = \"{}\"", feature(s)))
        .collect();
    let _ = write!(
        out,
        "\n#[cfg(not(any({})))]\n\
         compile_error!(\n\
         \x20   \"{NO_STYLE}, such as `{}`\"\n\
         );\n",
        features.join(", "),
        feature(&styles[0])
    );
    out.push_str(&style_enum(styles));
    out.push_str(
        "\n/// One half of a widget's rules: its light or its dark theme.\n\
         type Half = fn(&mut Sheet);\n",
    );
    for style in styles {
        for (component, home) in components {
            let _ = write!(
                out,
                "\n{}mod {};",
                home.cfg(&feature(style)),
                module(&style.name, component)
            );
        }
    }
    for (component, home) in shared {
        let _ = write!(out, "\n{}mod {};", home.cfg(""), ai_module(component));
    }
    out.push_str(
        "\n\n/// Writes the rules of `style` for `theme` into `sheet`. Their colours are\n\
         /// the style's core tokens, which the sheet is resolved with.\n\
         pub(crate) fn write(sheet: &mut Sheet, style: ShadcnStyle, theme: Theme) {\n\
         \x20   let halves: &[(Half, Half)] = match style {\n",
    );
    for style in styles {
        let _ = writeln!(
            out,
            "        #[cfg(feature = \"{}\")]\n        ShadcnStyle::{} => &[",
            feature(style),
            style.title
        );
        for (component, home) in components {
            let m = module(&style.name, component);
            let _ = writeln!(out, "            {}({m}::light, {m}::dark),", home.cfg(""));
        }
        out.push_str("        ],\n");
    }
    out.push_str("    };\n    let shared: &[(Half, Half)] = &[\n");
    for (component, home) in shared {
        let m = ai_module(component);
        let _ = writeln!(out, "        {}({m}::light, {m}::dark),", home.cfg(""));
    }
    out.push_str(
        "    ];\n\
         \x20   for (light, dark) in halves.iter().chain(shared) {\n\
         \x20       match theme {\n\
         \x20           Theme::Light => light(sheet),\n\
         \x20           Theme::Dark => dark(sheet),\n\
         \x20       }\n\
         \x20   }\n\
         }\n",
    );
    out
}

/// What the build says when no style is enabled.
pub const NO_STYLE: &str =
    "eggshell-ui draws in a shadcn style: enable at least one `style-*` feature";

/// The cargo feature that compiles `style`.
fn feature(style: &Style) -> String {
    format!("style-{}", style.name)
}

/// `ShadcnStyle`: a variant per style, each behind its feature, with `ALL`
/// and `name`.
fn style_enum(styles: &[Style]) -> String {
    let mut out = String::from(
        "\n/// One of shadcn's styles, from `apps/v4/registry/styles.tsx` and\n\
         /// `styles/style-*.css`. A style is a parameter set (radii, control height,\n\
         /// text size, ring width and a few choices of surface); it is independent of\n\
         /// the [`Palette`](crate::theme::Palette) and of light or dark, and of the font:\n\
         /// each variant names the font shadcn's preset pairs it with, which\n\
         /// [`FontSet`](crate::theme::FontSet) chooses separately.\n\
         ///\n\
         /// Each style is compiled only with its `style-*` cargo feature, and at least\n\
         /// one must be enabled; `style-vega` is on by default.\n\
         #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\n\
         #[non_exhaustive]\n\
         pub enum ShadcnStyle {\n",
    );
    for style in styles {
        let _ = write!(
            out,
            "    /// `style-{}`: {}.\n    ///\n    /// {}\n    #[cfg(feature = \"{}\")]\n    {},\n",
            style.name,
            style.description,
            pairing(style),
            feature(style),
            style.title
        );
    }
    out.push_str(
        "}\n\n\
         impl ShadcnStyle {\n\
         \x20   /// Every enabled style, in the order of shadcn's registry.\n\
         \x20   pub const ALL: &'static [Self] = &[\n",
    );
    for style in styles {
        let _ = writeln!(
            out,
            "        #[cfg(feature = \"{}\")]\n        Self::{},",
            feature(style),
            style.title
        );
    }
    out.push_str(
        "    ];\n\n\
         \x20   /// The style's name, as shadcn spells it.\n\
         \x20   pub fn name(self) -> &'static str {\n\
         \x20       match self {\n",
    );
    for style in styles {
        let _ = writeln!(
            out,
            "            #[cfg(feature = \"{}\")]\n            Self::{} => \"{}\",",
            feature(style),
            style.title,
            style.title
        );
    }
    out.push_str(
        "        }\n    }\n\n\
         \x20   /// The first enabled style, for what lays out before any is chosen. It\n\
         \x20   /// depends on the enabled features, so nothing an application sees\n\
         \x20   /// should rest on it.\n\
         \x20   #[allow(clippy::needless_return)]\n\
         \x20   pub(crate) fn first_enabled() -> Self {\n",
    );
    for (at, style) in styles.iter().enumerate() {
        let earlier: Vec<String> = styles[..at]
            .iter()
            .map(|s| format!("feature = \"{}\"", feature(s)))
            .collect();
        let cfg = if earlier.is_empty() {
            format!("feature = \"{}\"", feature(style))
        } else {
            format!(
                "all(feature = \"{}\", not(any({})))",
                feature(style),
                earlier.join(", ")
            )
        };
        let _ = writeln!(
            out,
            "        #[cfg({cfg})]\n        return Self::{};",
            style.title
        );
    }
    out.push_str("    }\n}\n");
    out
}

/// What shadcn's Radix preset of `style` sets it in.
fn pairing(style: &Style) -> String {
    let mut out = format!("Designed for the `{}` font", style.font);
    if let Some(heading) = &style.font_heading {
        let _ = write!(out, " with `{heading}` headings");
    }
    if style.base_color != "neutral" {
        let _ = write!(out, " and the `{}` base colour", style.base_color);
    }
    let _ = write!(out, " (shadcn's `radix-{}` preset).", style.name);
    out
}

/// Where a widget's checked-in rules for `style` live.
fn checked_in(root: &Path, style: &str, component: &str) -> PathBuf {
    root.join(SHEETS)
        .join(format!("{style}_{}.rs", component.replace('-', "_")))
}

/// Where the generated sheets are checked in, from the workspace root.
const SHEETS: &str = "src/sheets";

/// What the run does besides the report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The report and every widget's rules, under `out`.
    Report,
    /// The migrated widgets' rules into the preset's crate.
    Write,
    /// Fail if the preset's crate holds other rules than the source gives.
    Check,
}

/// The commit the reference must be at.
fn pin(root: &Path) -> Result<String> {
    Ok(read(&root.join("xtask/shadcn.pin"))?.trim().to_owned())
}

/// Fails unless the shadcn checkout at `reference` is at the pinned commit.
fn check_pin(root: &Path, reference: &Path) -> Result<()> {
    let want = pin(root)?;
    let head = std::process::Command::new("git")
        .arg("-C")
        .arg(reference)
        .args(["rev-parse", "HEAD"])
        .output()
        .with_context(|| {
            format!(
                "reading the commit of {}; check out shadcn-ui/ui at {want} there \
                 (a sparse checkout of apps/v4/registry is enough)",
                reference.display()
            )
        })?;
    let have = String::from_utf8_lossy(&head.stdout).trim().to_owned();
    anyhow::ensure!(
        head.status.success() && have == want,
        "{} is at `{have}`, not the pinned {want} (xtask/shadcn.pin)",
        reference.display()
    );
    Ok(())
}

/// The migrated widgets' rules for every style, written or compared.
fn sheets(
    root: &Path,
    registry: &Path,
    styles: &[Style],
    classifier: &Classifier<'_>,
    mode: Mode,
) -> Result<()> {
    check_features(root, styles)?;
    let migrated: Vec<(&str, Home)> = WIDGETS
        .iter()
        .filter(|w| w.checked_in)
        .map(|w| (w.component, w.home))
        .collect();
    let shared: Vec<(&str, Home)> = AI_ELEMENTS.iter().map(|w| (w.component, w.home)).collect();
    let mut files = vec![(
        root.join(SHEETS).join("mod.rs"),
        index(styles, &migrated, &shared),
    )];
    for widget in &AI_ELEMENTS {
        let mut scratch = Sources::default();
        let rows = ai_elements::rows(root, widget.component, classifier, &mut scratch)?;
        let emitted = emit::emit(classifier, &rows, &scratch, widget, Upstream::AiElements);
        files.push((
            root.join(SHEETS)
                .join(format!("{}.rs", ai_module(widget.component))),
            emitted.rust,
        ));
    }
    for style in styles {
        let mut scratch = Sources::default();
        let (rows, _) = extract(registry, &style.name, classifier, &mut scratch)?;
        for widget in WIDGETS.iter().filter(|w| w.checked_in) {
            let emitted = emit::emit(
                classifier,
                &rows,
                &scratch,
                widget,
                Upstream::Shadcn { style: &style.name },
            );
            files.push((
                checked_in(root, &style.name, widget.component),
                emitted.rust,
            ));
        }
    }
    let mut stale = Vec::new();
    for (path, rust) in files {
        match mode {
            Mode::Write => fs::write(&path, &rust)?,
            Mode::Check | Mode::Report => {
                if fs::read_to_string(&path).ok().as_deref() != Some(rust.as_str()) {
                    stale.push(path.display().to_string());
                }
            }
        }
    }
    anyhow::ensure!(
        stale.is_empty(),
        "the generated sheets differ from the pinned shadcn source; run `cargo xtask shadcn-import --write`:\n  {}",
        stale.join("\n  ")
    );
    Ok(())
}

pub struct Plan {
    /// What the run does besides the report.
    pub mode: Mode,
    /// The shadcn checkout.
    pub reference: PathBuf,
    /// The style, as `style-<name>.css`.
    pub style: String,
    /// Where the report goes.
    pub out: PathBuf,
}

/// One class of one component, as the style expands it.
struct Row {
    component: &'static str,
    origin: Origin,
    /// The part it styles, as shadcn's `data-slot` names it.
    slot: String,
    /// The `cn-*` class it came from, if it came through the CSS.
    via: Option<String>,
    class: Class,
    fate: Fate,
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

/// The theme's `--radius` in points, from `registry/themes.ts`.
fn theme_radius(themes: &str) -> Option<f32> {
    let at = themes.find("radius: \"")? + "radius: \"".len();
    let value = &themes[at..at + themes[at..].find('"')?];
    value
        .strip_suffix("rem")?
        .parse::<f32>()
        .ok()
        .map(|r| r * 16.0)
}

/// The widgets drawn after AI Elements' components, whose rules are the same
/// in every style: one module each, written into every style's sheet.
const AI_ELEMENTS: [emit::Widget; 1] = [emit::Widget {
    component: ai_elements::FILE_TREE,
    home: Home::Feature {
        module: "disclosure",
        feature: "disclosure",
    },
    checked_in: true,
    variants: &[],
    sizes: &[],
    facts: &[],
    parts: Some("FileTreePart"),
    bases: &[],
    aliases: &[],
    relations: &[],
    slot_aliases: &[],
    inherited: &[],
    absent: &[
        (
            "file-tree-trigger",
            "the row is the button: its chevron is no button of its own",
        ),
        (
            "file-tree-actions",
            "eggshell's tree row has no actions yet",
        ),
    ],
    copies: &[],
    guards: &[],
}];

/// The module of a widget drawn after an AI Elements component.
fn ai_module(component: &str) -> String {
    format!("ai_{}", component.replace('-', "_"))
}

/// `cn-*` rules that only a theme setting other than the default applies:
/// `menuColor` defaults to `"default"` (`registry/config.ts:186`), and
/// `cn-menu-translucent` styles the `*-translucent` menu colours.
const OFF_BY_DEFAULT: [&str; 1] = ["cn-menu-translucent"];

/// The registry's styles the preset has, as shadcn names their CSS.
const IMPORTED: [&str; 8] = [
    "vega", "nova", "lyra", "rhea", "maia", "mira", "luma", "sera",
];

/// The registry's styles not imported yet (#521). A style in neither list
/// fails the import, so a new upstream style is not missed.
const NOT_YET: [&str; 0] = [];

/// The imported styles, in the order of shadcn's registry. Fails if the
/// registry has a style that is neither imported nor waiting, or lacks one
/// that is.
fn imported_styles(registry: &Path) -> Result<Vec<Style>> {
    let styles = registry::styles(
        &read(&registry.join("styles.tsx"))?,
        &read(&registry.join("config.ts"))?,
    )?;
    if let Some(new) = styles
        .iter()
        .find(|s| !IMPORTED.contains(&s.name.as_str()) && !NOT_YET.contains(&s.name.as_str()))
    {
        anyhow::bail!(
            "shadcn registers the style `{}`, which the importer neither imports \
             (`IMPORTED`) nor lists as waiting (`NOT_YET`)",
            new.name
        );
    }
    if let Some(gone) = IMPORTED
        .iter()
        .chain(&NOT_YET)
        .find(|name| !styles.iter().any(|s| s.name == **name))
    {
        anyhow::bail!("shadcn no longer registers the style `{gone}`");
    }
    Ok(styles
        .into_iter()
        .filter(|s| IMPORTED.contains(&s.name.as_str()))
        .collect())
}

/// Fails unless the crate's `Cargo.toml` declares a `style-*` feature for
/// each of `styles` and for no other.
fn check_features(root: &Path, styles: &[Style]) -> Result<()> {
    let manifest = read(&root.join("Cargo.toml"))?;
    let declared = style_features(&manifest);
    let wanted: BTreeSet<String> = styles.iter().map(feature).collect();
    anyhow::ensure!(
        declared == wanted,
        "Cargo.toml's `style-*` features are {declared:?}; the imported styles want {wanted:?}"
    );
    Ok(())
}

/// The `style-*` features of `manifest`'s `[features]` table.
fn style_features(manifest: &str) -> BTreeSet<String> {
    manifest
        .lines()
        .skip_while(|line| line.trim() != "[features]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('=').map(|(name, _)| name.trim()))
        .filter(|name| name.starts_with("style-"))
        .map(str::to_owned)
        .collect()
}

/// Every class of the components in `style`'s CSS, with its fate, and the
/// style's `@apply` rules.
fn extract(
    registry: &Path,
    style: &str,
    classifier: &Classifier<'_>,
    sources: &mut Sources,
) -> Result<(Vec<Row>, source::Rules)> {
    let css = read(&registry.join(format!("styles/style-{style}.css")))?;
    let css_file = sources.add(format!("registry/styles/style-{style}.css"), css.clone());
    let rules = source::apply_rules(&css, css_file);
    let mut rows = Vec::new();
    for name in COMPONENTS {
        let text = read(&registry.join(format!("bases/radix/ui/{name}.tsx")))?;
        let file = sources.add(format!("registry/bases/radix/ui/{name}.tsx"), text.clone());
        for (origin, slot, classes) in source::component(&text, file).parts {
            if is_hidden_twin(name, &slot, &classes) {
                continue;
            }
            let mut expanded = Vec::new();
            for class in classes {
                if OFF_BY_DEFAULT.contains(&class.text.as_str()) {
                    continue;
                }
                match rules.get(&class.text) {
                    Some(applied) => expanded.extend(applied.iter().map(|inner| {
                        let inner = source::Class {
                            guard: class.guard.clone(),
                            ..inner.clone()
                        };
                        (Some(class.text.clone()), inner)
                    })),
                    None => expanded.push((None, class)),
                }
            }
            rows.extend(
                with_spacing_resolved(expanded)
                    .into_iter()
                    .map(|(via, class)| Row {
                        component: name,
                        origin: origin.clone(),
                        slot: slot.clone(),
                        via,
                        fate: classifier.classify(&class.text),
                        class,
                    }),
            );
        }
    }
    Ok((rows, rules))
}

/// An element's classes with the spacing properties it sets resolved where
/// it uses them: shadcn's card sets `[--card-spacing:--spacing(6)]` and
/// `data-[size=sm]:[--card-spacing:--spacing(4)]` and pads itself with
/// `py-(--card-spacing)`, which becomes `py-6` and `data-[size=sm]:py-4`.
/// The settings it uses go; a use of a property the element does not set
/// is kept as written.
fn with_spacing_resolved(classes: Vec<(Option<String>, Class)>) -> Vec<(Option<String>, Class)> {
    let settings: Vec<SpacingSetting> = classes
        .iter()
        .filter_map(|(_, class)| SpacingSetting::of(&class.text))
        .collect();
    let used = |name: &str| {
        classes
            .iter()
            .any(|(_, class)| spacing_use(&class.text).is_some_and(|(_, _, used)| used == name))
    };
    let mut out = Vec::new();
    for (via, class) in &classes {
        if SpacingSetting::of(&class.text).is_some_and(|set| used(&set.name)) {
            continue;
        }
        let Some((variants, utility, name)) = spacing_use(&class.text) else {
            out.push((via.clone(), class.clone()));
            continue;
        };
        let mut set = settings.iter().filter(|set| set.name == name).peekable();
        if set.peek().is_none() {
            out.push((via.clone(), class.clone()));
        }
        for set in set {
            let text = format!("{}{variants}{utility}-{}", set.variants, set.units);
            out.push((
                via.clone(),
                Class {
                    text,
                    ..class.clone()
                },
            ));
        }
    }
    out
}

/// A class that sets a spacing property: `data-[size=sm]:[--card-spacing:--spacing(4)]`.
struct SpacingSetting {
    /// Its variants, each with its `:`.
    variants: String,
    name: String,
    /// The spacing units, as Tailwind writes them: `4`, `2.5`.
    units: String,
}

impl SpacingSetting {
    fn of(class: &str) -> Option<Self> {
        let at = class.find("[--")?;
        let (variants, body) = class.split_at(at);
        let (name, value) = body.strip_prefix('[')?.strip_suffix(']')?.split_once(':')?;
        let units = value.strip_prefix("--spacing(")?.strip_suffix(')')?;
        Some(Self {
            variants: variants.to_owned(),
            name: name.to_owned(),
            units: units.to_owned(),
        })
    }
}

/// A class that uses a property, as its variants, its utility and the
/// property: `[.border-b]:pb-(--card-spacing)`.
fn spacing_use(class: &str) -> Option<(&str, &str, &str)> {
    let open = class.rfind("-(--")?;
    let name = class[open + 2..].strip_suffix(')')?;
    let head = &class[..open];
    let (variants, utility) = head.split_at(head.rfind(':').map_or(0, |at| at + 1));
    Some((variants, utility, name))
}

/// Slots shadcn renders twice, the second `hidden` until a state shows it
/// in place of the first, where eggshell draws one element and turns it:
/// accordion's up chevron is its down chevron turned. The hidden twin's
/// classes are dropped.
const TURNED_TWINS: [(&str, &str); 1] = [("accordion", "accordion-trigger-icon")];

/// Whether an element of `component` is the hidden twin of a turned slot.
fn is_hidden_twin(component: &str, slot: &str, classes: &[source::Class]) -> bool {
    TURNED_TWINS.contains(&(component, slot)) && classes.iter().any(|c| c.text == "hidden")
}

/// `--check` with the defaults, for `cargo xtask ci`.
pub fn check() -> Result<()> {
    run(&Plan {
        mode: Mode::Check,
        reference: PathBuf::from("../ref/shadcn"),
        style: "vega".to_owned(),
        out: PathBuf::from("target/shadcn-import"),
    })
}

/// The `Tw` classes and methods, as `src/tw/*.rs` documents them.
fn tw_table(root: &Path) -> Result<TwTable> {
    let tw_sources = fs::read_dir(root.join("src/tw"))?
        .map(|entry| Ok(entry?.path()))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .map(|p| read(&p))
        .collect::<Result<Vec<_>>>()?;
    Ok(TwTable::read(&tw_sources))
}

/// The `Tw` methods that take spacing units.
pub fn unit_methods(root: &Path) -> Result<BTreeSet<String>> {
    Ok(tw_table(root)?.units)
}

pub fn run(plan: &Plan) -> Result<()> {
    let root = crate::process::workspace_root();
    let registry = root.join(&plan.reference).join("apps/v4/registry");
    let tw = tw_table(&root)?;
    let tokens = classes::token_names(&read(&root.join("src/theme/tokens.rs"))?);
    let radius = theme_radius(&read(&registry.join("themes.ts"))?)
        .context("no `radius` in registry/themes.ts")?;
    let classifier = Classifier {
        tw: &tw,
        tokens: &tokens,
        radius: Radius { base: radius },
    };
    check_pin(&root, &root.join(&plan.reference))?;
    let styles = imported_styles(&registry)?;
    if plan.mode != Mode::Report {
        sheets(&root, &registry, &styles, &classifier, plan.mode)?;
        println!(
            "sheets: {}",
            if plan.mode == Mode::Write {
                "written"
            } else {
                "up to date"
            }
        );
        return Ok(());
    }
    let mut sources = Sources::default();
    let (rows, _) = extract(&registry, &plan.style, &classifier, &mut sources)?;
    let diagnostics = diagnostics(&rows, &sources);
    eprint!("{diagnostics}");
    let mut report = report(plan, &rows, &tw, radius);
    for style in styles.iter().map(|s| s.name.as_str()) {
        let mut scratch = Sources::default();
        let (rows, _) = extract(&registry, style, &classifier, &mut scratch)?;
        let _ = writeln!(
            report,
            "## 3. `{style}`: sheets
"
        );
        let sheets = root.join(&plan.out).join("sheets").join(style);
        fs::create_dir_all(&sheets)?;
        for widget in &WIDGETS {
            let emitted = emit::emit(
                &classifier,
                &rows,
                &scratch,
                widget,
                Upstream::Shadcn { style },
            );
            let file = format!("{}.rs", widget.component.replace('-', "_"));
            fs::write(sheets.join(&file), &emitted.rust)?;
            sheet_section(&mut report, style, widget, &file, &emitted);
        }
    }
    report.push_str(&listings(&rows));
    let out = root.join(&plan.out);
    fs::create_dir_all(&out)?;
    let report_path = out.join("report.md");
    fs::write(&report_path, &report)?;
    fs::write(out.join("diagnostics.txt"), &diagnostics)?;
    println!("{}", summary_line(&rows));
    println!("report: {}", report_path.display());
    Ok(())
}

/// The report's account of a generated sheet: how each class got there,
/// what it settles for the widget, and what is not there yet.
fn sheet_section(
    report: &mut String,
    style: &str,
    widget: &emit::Widget,
    file: &str,
    emitted: &emit::Emitted,
) {
    let _ = writeln!(
        report,
        "### The `Sheet` rules for `{}` (`sheets/{style}/{file}`, `{}`)\n",
        widget.component,
        widget.part_enum()
    );
    let _ = writeln!(report, "| mapping kind | classes |\n|---|---|");
    for (kind, count) in &emitted.kinds {
        let _ = writeln!(report, "| {} | {count} |", kind.label());
    }
    let _ = writeln!(report, "\nUnmapped, once each:\n");
    for (source, why) in &emitted.unmapped {
        let _ = writeln!(report, "- `{source}`: {why}");
    }
    if !emitted.assumed.is_empty() {
        let _ = writeln!(report, "\nTaken to hold:\n");
        for (variant, why) in &emitted.assumed {
            let _ = writeln!(report, "- `{variant}:`: {why}");
        }
    }
    if !emitted.dropped.is_empty() {
        let _ = writeln!(
            report,
            "\nDropped, a state the widget never has, once each:\n"
        );
        for (source, why) in &emitted.dropped {
            let _ = writeln!(report, "- `{source}`: {why}");
        }
    }
    let _ = writeln!(report);
}

fn is_clean(fate: &Fate) -> bool {
    !matches!(fate, Fate::Gap { .. } | Fate::Marker)
}

fn summary_line(rows: &[Row]) -> String {
    let counted: Vec<_> = rows.iter().filter(|r| r.fate != Fate::Marker).collect();
    let clean = counted.iter().filter(|r| is_clean(&r.fate)).count();
    format!(
        "{clean} of {} classes map ({}%); {} have no equivalent yet",
        counted.len(),
        clean * 100 / counted.len().max(1),
        counted.len() - clean
    )
}

/// One miette diagnostic per distinct unsupported class, at its first
/// occurrence, rendered without colour.
fn diagnostics(rows: &[Row], sources: &Sources) -> String {
    let mut first: BTreeMap<&str, (&Row, usize)> = BTreeMap::new();
    for row in rows {
        if let Fate::Gap { .. } = row.fate {
            first.entry(&row.class.text).or_insert((row, 0)).1 += 1;
        }
    }
    let handler = GraphicalReportHandler::new_themed(GraphicalTheme::unicode_nocolor());
    let mut out = String::new();
    for (class, (row, count)) in first {
        let Fate::Gap { gap, why } = &row.fate else {
            continue;
        };
        let file = &sources.files[row.class.file];
        let help = match count {
            1 => gap.label().to_owned(),
            n => format!("{}; {n} occurrences", gap.label()),
        };
        let diagnostic = MietteDiagnostic::new(format!("`{class}` has no eggshell equivalent"))
            .with_code(format!("shadcn_import::{gap:?}"))
            .with_label(LabeledSpan::at(row.class.span.clone(), why.clone()))
            .with_help(help);
        let report = miette::Report::new(diagnostic)
            .with_source_code(NamedSource::new(file.name.clone(), file.text.clone()));
        let _ = handler.render_report(&mut out, report.as_ref());
        out.push('\n');
    }
    out
}

fn report(plan: &Plan, rows: &[Row], tw: &TwTable, radius: f32) -> String {
    let mut r = String::new();
    let _ = writeln!(
        r,
        "# shadcn-import: Button, Badge, Combobox (`style-{}`)\n",
        plan.style
    );
    let _ = writeln!(
        r,
        "Read from `{}`. `Tw`'s table: {} class patterns and {} state variants, read from `src/tw/*.rs`'s docs. Theme radius: {radius} pt (`themes.ts`); the `--radius-*` scale (sm ×0.6, md ×0.8, lg ×1, xl ×1.4) is shadcn's `globals.css`, not in the snapshot.\n",
        plan.reference.display(),
        tw.len(),
        tw.variants.len()
    );
    let _ = writeln!(r, "**{}**\n", summary_line(rows));

    let _ = writeln!(r, "## 1. How much maps\n");
    let _ = writeln!(
        r,
        "| component | classes | `Tw` call | preset token | preset state (`dark:`, `disabled:`) | no equivalent | maps |"
    );
    let _ = writeln!(r, "|---|---|---|---|---|---|---|");
    for name in COMPONENTS {
        let of: Vec<_> = rows
            .iter()
            .filter(|row| row.component == name && row.fate != Fate::Marker)
            .collect();
        let count = |f: fn(&Fate) -> bool| of.iter().filter(|row| f(&row.fate)).count();
        let tw = count(|f| matches!(f, Fate::Tw { .. }));
        let token = count(|f| matches!(f, Fate::Token { .. }));
        let preset = count(|f| matches!(f, Fate::Preset { .. }));
        let gap = count(|f| matches!(f, Fate::Gap { .. }));
        let _ = writeln!(
            r,
            "| {name} | {} | {tw} | {token} | {preset} | {gap} | {}% |",
            of.len(),
            (tw + token + preset) * 100 / of.len().max(1)
        );
    }

    let _ = writeln!(r, "\n## 2. No equivalent yet, grouped\n");
    let _ = writeln!(
        r,
        "Each distinct class once, with its count; the spans are in `diagnostics.txt`.\n"
    );
    let mut groups: BTreeMap<Gap, BTreeMap<&str, (usize, BTreeSet<&str>)>> = BTreeMap::new();
    for row in rows {
        if let Fate::Gap { gap, .. } = &row.fate {
            let entry = groups
                .entry(*gap)
                .or_default()
                .entry(row.class.text.as_str())
                .or_default();
            entry.0 += 1;
            entry.1.insert(row.component);
        }
    }
    for (gap, classes) in &groups {
        let total: usize = classes.values().map(|(n, _)| n).sum();
        let _ = writeln!(
            r,
            "### {} — {total} uses, {} distinct\n",
            gap.label(),
            classes.len()
        );
        for (class, (n, components)) in classes {
            let components: Vec<_> = components.iter().copied().collect();
            let _ = writeln!(r, "- `{class}` ×{n} ({})", components.join(", "));
        }
        let _ = writeln!(r);
    }

    r
}

/// What each variant's classes of the button and badge map to.
fn listings(rows: &[Row]) -> String {
    let mut r = String::new();
    for name in ["button", "badge"] {
        let _ = writeln!(r, "## Generated `{name}` looks, by variant\n");
        let _ = writeln!(
            r,
            "What each variant's classes map to (the selected style's CSS).\n"
        );
        let mut by_origin: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for row in rows
            .iter()
            .filter(|row| row.component == name && row.fate != Fate::Marker)
        {
            let key = match &row.origin {
                Origin::Base { .. } => "base".to_owned(),
                Origin::Variant { variant, name, .. } => format!("{variant}={name}"),
                Origin::Slot { function } => format!("slot {function}"),
            };
            let mark = if is_clean(&row.fate) { "" } else { "✗ " };
            by_origin.entry(key).or_default().push(match &row.via {
                Some(via) => format!("{mark}`{}` → {} (from `{via}`)", row.class.text, row.fate),
                None => format!("{mark}`{}` → {}", row.class.text, row.fate),
            });
        }
        for (origin, lines) in by_origin {
            let _ = writeln!(
                r,
                "<details><summary><code>{origin}</code> ({} classes)</summary>\n",
                lines.len()
            );
            for line in lines {
                let _ = writeln!(r, "- {line}");
            }
            let _ = writeln!(r, "\n</details>\n");
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style(name: &str, title: &str) -> Style {
        Style {
            name: name.into(),
            title: title.into(),
            description: format!("{title}'s look"),
            font: "inter".into(),
            font_heading: None,
            base_color: "neutral".into(),
        }
    }

    #[test]
    fn a_spacing_property_is_resolved_where_the_element_that_sets_it_uses_it() {
        let class = |text: &str| {
            (
                Some("cn-card".to_owned()),
                Class {
                    text: text.to_owned(),
                    file: 0,
                    span: 0..0,
                    guard: None,
                },
            )
        };
        let resolved: Vec<String> = with_spacing_resolved(
            [
                "py-(--card-spacing)",
                "[--card-spacing:--spacing(6)]",
                "data-[size=sm]:[--card-spacing:--spacing(4)]",
                "[.border-b]:pb-(--card-spacing)",
                "px-(--other)",
                "text-sm",
            ]
            .map(class)
            .into(),
        )
        .into_iter()
        .map(|(_, class)| class.text)
        .collect();
        assert_eq!(
            resolved,
            [
                "py-6",
                "data-[size=sm]:py-4",
                "[.border-b]:pb-6",
                "data-[size=sm]:[.border-b]:pb-4",
                "px-(--other)",
                "text-sm",
            ]
        );
    }

    #[test]
    fn the_sheets_index_declares_and_writes_every_migrated_widget_in_each_style() {
        let index = index(
            &[style("vega", "Vega"), style("lyra", "Lyra")],
            &[
                ("button", Home::Core("button")),
                ("input-group", Home::Core("input")),
                (
                    "combobox",
                    Home::Feature {
                        module: "command",
                        feature: "command",
                    },
                ),
            ],
            &[(
                "file-tree",
                Home::Feature {
                    module: "disclosure",
                    feature: "disclosure",
                },
            )],
        );
        assert!(
            index.contains("\n#[cfg(feature = \"disclosure\")] mod ai_file_tree;"),
            "an AI Elements widget's module is declared once, whatever the style"
        );
        let shared = index.find("let shared").expect("the shared table");
        assert!(
            index[shared..].contains(
                "#[cfg(feature = \"disclosure\")] (ai_file_tree::light, ai_file_tree::dark),"
            ),
            "and written in every style"
        );
        assert!(index.contains(
            "\n#[cfg(all(feature = \"style-vega\", feature = \"command\"))] mod vega_combobox;"
        ));
        assert!(index.contains(
            "#[cfg(feature = \"command\")] (vega_combobox::light, vega_combobox::dark),"
        ));
        for (module, feature) in [
            ("vega_button", "style-vega"),
            ("vega_input_group", "style-vega"),
            ("lyra_button", "style-lyra"),
            ("lyra_input_group", "style-lyra"),
        ] {
            assert!(
                index.contains(&format!("\n#[cfg(feature = \"{feature}\")] mod {module};")),
                "{module}"
            );
            assert!(
                index.contains(&format!("({module}::light, {module}::dark),")),
                "{module} is written"
            );
        }
        let vega = index
            .find("#[cfg(feature = \"style-vega\")]\n        ShadcnStyle::Vega => &[")
            .expect("vega");
        let lyra = index
            .find("#[cfg(feature = \"style-lyra\")]\n        ShadcnStyle::Lyra => &[")
            .expect("lyra");
        assert!(index[vega..lyra].contains("vega_input_group::light"));
        assert!(
            !index[vega..lyra].contains("lyra_"),
            "each style writes its own"
        );
        assert!(
            index.find("(vega_button::light").expect("button")
                < index.find("(vega_input_group::light").expect("group"),
            "in the table's order"
        );
    }

    #[test]
    fn each_style_is_a_variant_behind_its_feature_and_none_is_a_compile_error() {
        let index = index(&[style("vega", "Vega"), style("lyra", "Lyra")], &[], &[]);
        assert!(index.contains(
            "#[cfg(not(any(feature = \"style-vega\", feature = \"style-lyra\")))]\ncompile_error!("
        ));
        assert!(index.contains(&format!("\"{NO_STYLE}, such as `style-vega`\"")));
        for (name, title) in [("vega", "Vega"), ("lyra", "Lyra")] {
            assert!(
                index.contains(&format!(
                    "    #[cfg(feature = \"style-{name}\")]\n    {title},\n"
                )),
                "{title} is a variant"
            );
            assert!(index.contains(&format!(
                "        #[cfg(feature = \"style-{name}\")]\n        Self::{title},\n"
            )));
            assert!(index.contains(&format!("Self::{title} => \"{title}\",")));
        }
        assert!(!index.contains("Default"), "no style is the default");
        assert!(index.contains(
            "        #[cfg(feature = \"style-vega\")]\n        return Self::Vega;\n\
             \x20       #[cfg(all(feature = \"style-lyra\", not(any(feature = \"style-vega\"))))]\n\
             \x20       return Self::Lyra;\n"
        ));
    }

    #[test]
    fn a_style_names_the_fonts_and_color_its_preset_pairs_it_with() {
        assert_eq!(
            pairing(&style("vega", "Vega")),
            "Designed for the `inter` font (shadcn's `radix-vega` preset)."
        );
        let sera = Style {
            font: "noto-sans".into(),
            font_heading: Some("playfair-display".into()),
            base_color: "taupe".into(),
            ..style("sera", "Sera")
        };
        assert_eq!(
            pairing(&sera),
            "Designed for the `noto-sans` font with `playfair-display` headings and \
             the `taupe` base colour (shadcn's `radix-sera` preset)."
        );
    }

    #[test]
    fn the_style_features_are_read_from_the_features_table_alone() {
        let manifest = "[package]\nname = \"style-not\"\n\n[features]\ndefault = []\n\
                        style-vega = []\nstyle-lyra = []\nbadge = []\n\n[dependencies]\n\
                        style-dep = \"1\"\n";
        assert_eq!(
            style_features(manifest),
            BTreeSet::from(["style-lyra".to_owned(), "style-vega".to_owned()])
        );
    }
}
