//! Every group holds its members in the AccessKit tree (#423): a control is
//! inside the nearest group around it in the layout, through the real draw
//! path, so that a screen reader hears it in its context.

use eggshell_ui::overlay::Shown;
use eggshell_ui::owned::accordion::Single;
use eggshell_ui::prelude::*;
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::theme::{ShadcnStyle, Tokens};
use eggshell_ui::{Builder, TextStyle, tw};
use egui::{Role, Theme, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::support::{self, container_of};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum Dir {
    #[default]
    North,
    South,
}

#[derive(Default)]
struct App {
    dir: Dir,
    pick: Dir,
    tab: Dir,
    faq: Option<u8>,
}

const DIRS: [(Dir, &str); 2] = [(Dir::North, "North"), (Dir::South, "South")];

/// ```html
/// <fieldset><legend>Audio</legend>
///   <div role="group" aria-label="Gain"><button>Reset</button></div>
/// </fieldset>
/// <div role="radiogroup" aria-label="Heading">North South</div>
/// <div class="segmented" aria-label="Bearing">North South</div>
/// <div role="tablist">North South</div><div role="tabpanel"><button>In panel</button></div>
/// <div role="group" aria-label="FAQ"><button>Q</button><div role="region"><button>A</button></div></div>
/// <div role="status">Saved <button>Undo</button></div>
/// <select aria-label="Pick">North South</select>
/// <button>Loose</button>
/// ```
fn view<'f>(b: &mut Builder<'_, 'f, App>, app: &'f App) {
    b.div(tw().flex().flex_col().gap(2.0).p(2.0).w_px(380.0), |b| {
        b.form_section("audio").title("Audio").children(|b| {
            b.labeled("Gain", |b| {
                b.button("reset", "Reset").on_click(|_: &mut App| {});
            });
        });
        b.radio_group("heading", app.dir, DIRS)
            .named("Heading")
            .on_change(|app: &mut App, dir| app.dir = dir);
        b.segmented("bearing", app.dir, DIRS)
            .named("Bearing")
            .on_change(|app: &mut App, dir| app.dir = dir);
        b.tabs("tabs", app.tab, DIRS)
            .on_change(|app: &mut App, tab| app.tab = tab)
            .panel(|b, _| {
                b.button("in-panel", "In panel").on_click(|_: &mut App| {});
            });
        b.accordion("faq", Single::collapsible(app.faq))
            .named("FAQ")
            .on_change(|app: &mut App, open| app.faq = open)
            .items(|acc| {
                acc.item(1, "Question")
                    .children(|b| b.button("answer", "Answer").on_click(|_| {}));
            });
        b.alert("saved")
            .title("Saved")
            .action("Undo", |button| button.add())
            .add();
        b.select("pick", app.pick, DIRS)
            .named("Pick")
            .on_change(|app: &mut App, pick| app.pick = pick);
        b.button("loose", "Loose").on_click(|_| {});
    });
}

fn driver() -> Driver<App> {
    let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
    let mut d = support::driver(
        vec2(420.0, 900.0),
        TextStyle::new(tokens.text_role(), tokens.foreground),
        App {
            faq: Some(1),
            ..App::default()
        },
        view,
    )
    .build();
    d.ctx().set_theme(Theme::Light);
    d.frames(8);
    d
}

/// The group the one node of `role` named `label` is in.
fn container(d: &Driver<App>, role: Role, label: &str) -> Option<(Role, Option<String>)> {
    let node = d
        .harness()
        .query_by_role_and_label(role, label)
        .unwrap_or_else(|| panic!("precondition: a {role:?} named {label:?} is in the tree"));
    container_of(node.accesskit_node())
}

fn group(role: Role, label: &str) -> Option<(Role, Option<String>)> {
    Some((role, Some(label.to_owned())))
}

#[test]
fn a_form_rows_control_is_in_its_row_and_the_row_in_its_section() {
    let d = driver();
    assert_eq!(
        container(&d, Role::Button, "Reset"),
        group(Role::Group, "Gain")
    );
    assert_eq!(
        container(&d, Role::Group, "Gain"),
        group(Role::Group, "Audio")
    );
    assert_eq!(container(&d, Role::Group, "Audio"), None);
}

#[test]
fn radio_buttons_are_in_their_radio_group() {
    let d = driver();
    let mut groups: Vec<_> = d
        .harness()
        .get_all_by_role_and_label(Role::RadioButton, "South")
        .map(|node| container_of(node.accesskit_node()))
        .collect();
    groups.sort();
    assert_eq!(
        groups,
        [
            group(Role::RadioGroup, "Bearing"),
            group(Role::RadioGroup, "Heading")
        ]
    );
}

#[test]
fn tabs_are_in_their_list_and_the_panels_content_in_the_panel() {
    let d = driver();
    let tab = d
        .harness()
        .get_by_role_and_label(Role::Tab, "South")
        .accesskit_node();
    assert_eq!(container_of(tab).map(|(role, _)| role), Some(Role::TabList));
    assert_eq!(
        container(&d, Role::Button, "In panel"),
        group(Role::TabPanel, "North")
    );
}

#[test]
fn an_accordion_holds_its_headers_and_a_region_its_content() {
    let d = driver();
    assert_eq!(
        container(&d, Role::Button, "Question"),
        group(Role::Group, "FAQ")
    );
    let (region, _) = container(&d, Role::Button, "Answer")
        .expect("precondition: the open item's answer is in a group");
    assert_eq!(region, Role::Region);
    assert_eq!(
        container(&d, Role::Region, "Question"),
        group(Role::Group, "FAQ")
    );
}

#[test]
fn an_alerts_action_is_in_the_alert() {
    let d = driver();
    assert_eq!(
        container(&d, Role::Button, "Undo").map(|(role, _)| role),
        Some(Role::Status)
    );
}

#[test]
fn a_control_in_no_group_is_in_none() {
    let d = driver();
    assert_eq!(container(&d, Role::Button, "Loose"), None);
}

#[test]
fn an_open_listboxs_options_are_in_it_and_it_is_in_no_group_of_the_page() {
    let mut d = driver();
    d.click(Target::suffix("/\"pick\""));
    d.frames(4);
    assert_eq!(
        container(&d, Role::ListBoxOption, "South"),
        group(Role::ListBox, "Pick")
    );
    assert_eq!(container(&d, Role::ListBox, "Pick"), None);
}

/// A group scrolled out of view is culled, but still registers its Tab
/// stops: they stay in it.
#[test]
fn a_culled_groups_members_stay_in_it() {
    fn tall(b: &mut Builder<'_, '_, App>, _: &App) {
        b.scroll("scroller", tw().w_px(240.0).h_px(120.0).focusable_none())
            .children(|s| {
                s.div(tw().flex().flex_col(), |s| {
                    s.div(tw().h_px(600.0), |_| {});
                    s.form_section("below").title("Below").children(|b| {
                        b.labeled("Far", |b| {
                            b.button("far", "Far away").on_click(|_: &mut App| {});
                        });
                    });
                });
            });
    }
    let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
    let mut d = support::driver(
        vec2(300.0, 200.0),
        TextStyle::new(tokens.text_role(), tokens.foreground),
        App::default(),
        tall,
    )
    .build();
    d.frames(6);
    let far = d
        .harness()
        .get_by_role_and_label(Role::Button, "Far away")
        .rect();
    assert!(
        far.min.y > 200.0,
        "precondition: the button is scrolled out of view, at {far:?}"
    );
    assert_eq!(
        container(&d, Role::Button, "Far away"),
        group(Role::Group, "Far")
    );
    assert_eq!(
        container(&d, Role::Group, "Far"),
        group(Role::Group, "Below")
    );
}

#[test]
fn a_disclosure_sections_body_is_in_its_region() {
    fn section(b: &mut Builder<'_, '_, App>, _: &App) {
        b.section("env", "Environment", Shown::Open)
            .on_change(|_: &mut App, _| {})
            .children(|b| {
                b.button("inside", "Inside").on_click(|_: &mut App| {});
            });
    }
    let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
    let mut d = support::driver(
        vec2(300.0, 200.0),
        TextStyle::new(tokens.text_role(), tokens.foreground),
        App::default(),
        section,
    )
    .build();
    d.frames(6);
    assert_eq!(
        container(&d, Role::Button, "Inside"),
        group(Role::Region, "Environment")
    );
    assert_eq!(
        container(&d, Role::Button, "Environment"),
        None,
        "the header is outside the region it controls"
    );
}

#[test]
fn a_controls_face_is_no_text_of_its_own() {
    let d = driver();
    assert!(
        d.harness()
            .query_by_role_and_label(Role::Button, "Reset")
            .is_some(),
        "precondition: the button is named by its face"
    );
    assert!(
        d.harness().query_by_value("Reset").is_none(),
        "its face is not read again as text"
    );
}

#[test]
fn a_groups_title_is_a_label_in_it_that_names_it() {
    let d = driver();
    let gain = d.harness().get_by_role_and_label(Role::Group, "Gain");
    let title = gain
        .accesskit_node()
        .labelled_by()
        .next()
        .expect("the row is named by its label");
    assert_eq!(title.role(), Role::Label);
    assert_eq!(title.value().as_deref(), Some("Gain"));
    assert_eq!(
        container_of(title),
        group(Role::Group, "Gain"),
        "the title is read in its group"
    );
}

/// The name of each control [`every_control`] puts in a row of its own, and
/// the row's label.
const CONTROLS: [&str; 26] = [
    "Button",
    "Toggle",
    "Toggle item",
    "Checkbox",
    "Labelled checkbox",
    "Switch",
    "Labelled switch",
    "Radio group",
    "Segmented",
    "Select",
    "Slider",
    "Number field",
    "Text field",
    "Splitter",
    "Custom",
    "Number",
    "Dropdown",
    "Disclosure",
    "Section",
    "Accordion",
    "Tabs",
    "Command list",
    "Combobox",
    "Autosuggest",
    "Progress",
    "Spinner",
];

const ABC: [(u8, &str); 2] = [(0, "A"), (1, "B")];

/// Every kind of control, each alone in a labelled row of a section,
/// named as the row is labelled.
fn every_control<'f>(b: &mut Builder<'_, 'f, App>, _: &'f App) {
    use eggshell_ui::owned::splitter::PaneSize;
    use eggshell_ui::owned::toggle_group;
    let mut names = CONTROLS.into_iter();
    let mut name = move || names.next().expect("a name for each control");
    b.form_section("every").title("Every").children(|b| {
        let n = name();
        b.labeled(n, |b| b.button("button", n).add());
        let n = name();
        b.labeled(n, |b| b.toggle("toggle", n, false).on_change(|_, _| {}));
        let n = name();
        b.labeled(n, |b| {
            let group = toggle_group::Group::new("tools", 0u8).on_change(|_: &mut App, _| {});
            b.toggle_item(&group, 0, n).add();
        });
        let n = name();
        b.labeled(n, |b| {
            b.checkbox_unlabelled("checkbox", false)
                .named(n)
                .on_change(|_, _| {});
        });
        let n = name();
        b.labeled(n, |b| b.checkbox("labelled-checkbox", n, false).on_change(|_, _| {}));
        let n = name();
        b.labeled(n, |b| {
            b.switch_unlabelled("switch", false)
                .named(n)
                .on_change(|_, _| {});
        });
        let n = name();
        b.labeled(n, |b| b.switch("labelled-switch", n, false).on_change(|_, _| {}));
        let n = name();
        b.labeled(n, |b| {
            b.radio_group("radio", 0u8, ABC).named(n).on_change(|_, _| {});
        });
        let n = name();
        b.labeled(n, |b| {
            b.segmented("segmented", 0u8, ABC).named(n).on_change(|_, _| {});
        });
        let n = name();
        b.labeled(n, |b| b.select("select", 0u8, ABC).named(n).on_change(|_, _| {}));
        let n = name();
        b.labeled(n, |b| {
            b.slider("slider", 4.0, 0.0..=10.0)
                .named(n)
                .classes(tw().w_px(120.0))
                .on_change(|_, _| {});
        });
        let n = name();
        b.labeled(n, |b| {
            b.number_field("number-field", 4.0, 0.0..=10.0)
                .named(n)
                .on_change(|_, _| {});
        });
        let n = name();
        b.labeled(n, |b| {
            b.text_field("text-field", "Text").named(n).on_change(|_, _| {});
        });
        let n = name();
        b.labeled(n, |b| {
            b.div(tw().flex().h_px(20.0).w_px(120.0), |b| {
                b.div(tw().w_px(40.0), |_| {});
                b.splitter("splitter")
                    .before(PaneSize::new(40.0))
                    .named(n)
                    .on_resize(|_, _| {});
                b.div(tw().flex_1(), |_| {});
            });
        });
        let n = name();
        b.labeled(n, |b| {
            b.custom("custom", tw().w_px(20.0).h_px(20.0).sense_click())
                .named(n)
                .ui(|_, _| {});
        });
        let n = name();
        b.labeled(n, |b| {
            b.number("number", 4.0, 0.0..=10.0)
                .named(n)
                .editable(|text| text.parse().ok())
                .on_change(|_, _| {});
        });
        let n = name();
        b.labeled(n, |b| {
            b.dropdown_menu("dropdown", n).items(|m| {
                m.item("copy", "Copy").on_click(|_| {});
            });
        });
        let n = name();
        b.labeled(n, |b| {
            b.disclosure("disclosure", Shown::Closed)
                .named(n)
                .on_change(|_, _| {});
        });
        let n = name();
        b.labeled(n, |b| {
            b.section("section", n, Shown::Closed)
                .on_change(|_, _| {})
                .children(|_| {});
        });
        let n = name();
        b.labeled(n, |b| {
            b.accordion("accordion", Single::collapsible(None::<&str>))
                .named(n)
                .on_change(|_, _| {})
                .items(|items| items.item("item", n).children(|_| {}));
        });
        let n = name();
        b.labeled(n, |b| {
            b.tabs("tabs", 0u8, ABC)
                .named(n)
                .on_change(|_, _| {})
                .panel(|_, _| {});
        });
        let n = name();
        b.labeled(n, |b| {
            b.command_list("command-list").named(n).items(|items| {
                items.item("alpha", "Alpha").on_pick(|_| {});
            });
        });
        let n = name();
        b.labeled(n, |b| {
            let options = ABC.map(|(value, label)| (value, label.to_owned()));
            b.combobox("combobox", Some(0u8), options)
                .named(n)
                .on_change(|_, _| {});
        });
        let n = name();
        b.labeled(n, |b| {
            b.autosuggest("autosuggest", "Text", ["Texts".to_owned()])
                .named(n)
                .on_change(|_, _| {});
        });
        let n = name();
        b.labeled(n, |b| {
            b.progress("progress", eggshell_ui::Progress::new(0.4))
                .named(n)
                .classes(tw().w_px(120.0))
                .add();
        });
        let n = name();
        b.labeled(n, |b| b.spinner("spinner").named(n).add());
    });
}

/// The text of the first label in `group`, outside any group in it.
fn label_in(group: egui_kittest::kittest::AccessKitNode<'_>) -> Option<String> {
    group.children().find_map(|child| match child.role() {
        Role::Label => child.value(),
        Role::GenericContainer => label_in(child),
        _ => None,
    })
}

/// The label text of the row `node` is in: the text of the label inside
/// the nearest group around it that holds one.
fn row_of(node: egui_kittest::kittest::AccessKitNode<'_>) -> Option<String> {
    let mut at = node.parent();
    while let Some(node) = at {
        if node.role() == Role::Group
            && let Some(label) = label_in(node)
        {
            return Some(label);
        }
        at = node.parent();
    }
    None
}

/// Each kind of control sits inside its labelled row in every pass, and
/// the row inside its section: none escapes to the root of the tree.
#[test]
fn every_control_is_in_its_row() {
    let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
    let mut d = support::driver(
        vec2(420.0, 2400.0),
        TextStyle::new(tokens.text_role(), tokens.foreground),
        App::default(),
        every_control,
    )
    .build();
    let mut escaped = Vec::new();
    // egui reads a widget's response from the last pass when this one has
    // none, so a widget can escape in every other pass only.
    for pass in 0..4 {
        d.frames(1);
        for name in CONTROLS {
            let nodes: Vec<_> = d
                .harness()
                .query_all(egui_kittest::kittest::by().label_contains(name))
                .map(|node| node.accesskit_node())
                .filter(|node| {
                    let label = node.label().unwrap_or_default();
                    let row = node.role() == Role::Group && label_in(*node).as_deref() == Some(name);
                    (label == name || label.ends_with(&format!(" {name}")))
                        && node.role() != Role::GenericContainer
                        && !row
                })
                .collect();
            assert!(
                !nodes.is_empty(),
                "precondition: {name} is in the tree in pass {pass}"
            );
            for node in nodes {
                let row = row_of(node);
                if row.as_deref() != Some(name) {
                    escaped.push(format!("pass {pass}: {:?} {name:?} in {row:?}", node.role()));
                }
            }
        }
    }
    assert!(escaped.is_empty(), "{escaped:#?}");
}
