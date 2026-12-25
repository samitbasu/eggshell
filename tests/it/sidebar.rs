//! The sidebar: shadcn's `Sidebar` beside its inset, driven through the
//! real layout, event and draw path.

use core::cell::RefCell;
use core::time::Duration;

use eggshell_ui::owned::sidebar::{Action, ButtonSize, Collapsible, Shortcut, Side, Variant};
use eggshell_ui::prelude::*;
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::theme::{Shadcn, ShadcnStyle};
use eggshell_ui::vlist::RowHeight;
use eggshell_ui::{Builder, Icon, SharedLook, TextStyle, icons, tw};
use egui::{Rect, Role, Theme, Vec2, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::support;

const SIZE: Vec2 = vec2(640.0, 360.0);

const PAGES: [&str; 3] = ["Inbox", "Drafts", "Sent"];

/// Rows of the virtual list that fills a content.
const LINES: [u32; 400] = {
    let mut lines = [0; 400];
    let mut n = 0;
    while n < 400 {
        lines[n] = n as u32;
        n += 1;
    }
    lines
};

struct App {
    page: &'static str,
    side: Side,
    variant: Variant,
    projects: u32,
    open: bool,
    acted: u32,
    /// Whether the collapsing view's sidebar is open, where the app keeps it.
    nav: bool,
    collapsible: Collapsible,
    shortcut: Shortcut,
    keeps: Keeps,
    /// What the collapsing view's provider has asked of the app.
    asked: Vec<bool>,
}

/// Who keeps whether the collapsing view's sidebar is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Keeps {
    App,
    Provider,
}

impl Default for App {
    fn default() -> Self {
        Self {
            page: "Inbox",
            side: Side::Left,
            variant: Variant::Sidebar,
            projects: 2,
            open: true,
            acted: 0,
            nav: true,
            collapsible: Collapsible::Offcanvas,
            shortcut: Shortcut::TOGGLE,
            keeps: Keeps::App,
            asked: Vec::new(),
        }
    }
}

fn driver_in(app: App, view: support::View<App>, style: ShadcnStyle) -> Driver<App> {
    let tokens = Shadcn::new(style).tokens(Theme::Light);
    let mut d = support::driver(
        SIZE,
        TextStyle::new(tokens.text_role(), tokens.foreground),
        app,
        view,
    )
    .look(&SharedLook::new(Shadcn::new(style).themed()))
    .theme(Theme::Light)
    .settle_within(Duration::from_secs(1))
    .build();
    d.frames(6);
    d
}

fn driver(app: App, view: support::View<App>) -> Driver<App> {
    driver_in(app, view, ShadcnStyle::Vega)
}

/// The rect of the first node whose path ends with `end`, from the view's
/// frame's top left.
fn rect_ending(d: &Driver<App>, end: &str) -> Rect {
    let rect = |end: &str| {
        d.frame()
            .nodes()
            .find(|node| node.path().ends_with(end))
            .unwrap_or_else(|| panic!("a node ending {end}"))
            .rect()
    };
    rect(end).translate(-rect("\"frame\"").min.to_vec2())
}

/// The rect of the node built first inside the node whose path ends `end`.
fn after(d: &Driver<App>, end: &str) -> Rect {
    let mut nodes = d.frame().nodes();
    let origin = nodes
        .find(|node| node.path().ends_with("\"frame\""))
        .expect("the frame")
        .rect()
        .min
        .to_vec2();
    nodes
        .find(|node| node.path().ends_with(end))
        .unwrap_or_else(|| panic!("a node ending {end}"));
    let first = nodes
        .next()
        .unwrap_or_else(|| panic!("a node inside {end}"));
    first.rect().translate(-origin)
}

/// A sidebar of mail pages: a header button, a group of links in a
/// content that scrolls, a footer button, and an inset with a button.
fn mail(b: &mut Builder<'_, '_, App>, app: &App) {
    let (page, side, variant) = (app.page, app.side, app.variant);
    b.div_with_key("frame", tw().w_px(SIZE.x).h_px(SIZE.y), |b| {
        b.sidebar_provider("app", |p| {
            p.sidebar(move |s| {
                s.header(|b| {
                    b.sidebar_menu("team", |b| {
                        b.sidebar_menu_item("team", |b| {
                            b.sidebar_menu_button("team", "Acme")
                                .size(ButtonSize::Large)
                                .on_click(|_: &mut App| {});
                        });
                    });
                });
                s.content("nav", |b| {
                    b.sidebar_group("mail", |b| {
                        b.sidebar_menu("pages", |b| {
                            for name in PAGES {
                                b.sidebar_menu_item(name, |b| {
                                    b.sidebar_menu_button(name, name)
                                        .link(format!("#{name}"))
                                        .is_active(name == page)
                                        .on_click(move |app: &mut App| app.page = name);
                                });
                            }
                        });
                    })
                    .label("Mail")
                    .add();
                })
                .add();
                s.footer(|b| {
                    b.sidebar_menu("user", |b| {
                        b.sidebar_menu_item("user", |b| {
                            b.sidebar_menu_button("user", "Me")
                                .on_click(|_: &mut App| {});
                        });
                    });
                });
            })
            .side(side)
            .variant(variant)
            .add();
            p.inset(|b| {
                b.button("compose", "Compose").on_click(|_: &mut App| {});
            });
        })
        .add();
    });
}

#[test]
fn a_content_whose_child_scrolls_hands_it_its_height_and_does_not_scroll() {
    fn listed(b: &mut Builder<'_, '_, App>, _: &App) {
        b.div_with_key("frame", tw().w_px(SIZE.x).h_px(SIZE.y), |b| {
            b.sidebar_provider("app", |p| {
                p.sidebar(|s| {
                    s.header(|b| {
                        b.div_with_key("head", tw().h(8.0), |_| {});
                    });
                    s.content("files", |b| {
                        b.virtual_list("tree", tw().flex_1().min_h_0(), &LINES[..])
                            .row_height(RowHeight::fixed_px(20.0))
                            .items(|b, line| b.text(tw(), format!("line {line}")));
                    })
                    .child_scrolls()
                    .add();
                    s.footer(|b| {
                        b.div_with_key("foot", tw().h(8.0), |_| {});
                    });
                })
                .add();
                p.inset(|_| {});
            })
            .add();
        });
    }
    let mut d = driver(App::default(), listed);
    let content = rect_ending(&d, "\"files\"");
    let list = rect_ending(&d, "\"files\"/\"tree\"");
    let head = rect_ending(&d, "\"head\"");
    let foot = rect_ending(&d, "\"foot\"");
    assert!(
        content.height() > 100.0,
        "precondition: the content has room, {content:?}"
    );
    assert_eq!(list, content, "the list fills the content");
    assert!(head.bottom() <= content.top() && content.bottom() <= foot.top());
    assert!(
        !d.painted().shows("line 399"),
        "the list builds only what it shows"
    );
    let scrollers = d.harness().query_all_by_role(Role::ScrollView).count();
    assert_eq!(scrollers, 1, "only the list scrolls");
    d.wheel(Target::suffix("\"tree\""), vec2(0.0, -2000.0))
        .frames(6);
    assert_eq!(
        rect_ending(&d, "\"files\""),
        content,
        "the content stays put"
    );
    assert!(!d.painted().shows("line 0"), "the list scrolled");
}

#[test]
fn the_content_scrolls_while_the_header_and_footer_stay_put() {
    fn long(b: &mut Builder<'_, '_, App>, _: &App) {
        b.div_with_key("frame", tw().w_px(SIZE.x).h_px(SIZE.y), |b| {
            b.sidebar_provider("app", |p| {
                p.sidebar(|s| {
                    s.header(|b| {
                        b.div_with_key("head", tw().h(8.0), |_| {});
                    });
                    s.content("nav", |b| {
                        b.sidebar_menu("rows", |b| {
                            for row in 0..40 {
                                b.sidebar_menu_item(row, |b| {
                                    b.sidebar_menu_button(row, format!("Row {row}"))
                                        .on_click(|_: &mut App| {});
                                });
                            }
                        });
                    })
                    .add();
                    s.footer(|b| {
                        b.div_with_key("foot", tw().h(8.0), |_| {});
                    });
                })
                .add();
                p.inset(|_| {});
            })
            .add();
        });
    }
    let mut d = driver(App::default(), long);
    let head = rect_ending(&d, "\"head\"");
    let foot = rect_ending(&d, "\"foot\"");
    let first = rect_ending(&d, "\"rows\"/0");
    assert_eq!(foot.bottom(), SIZE.y - 8.0, "the footer sits at the foot");
    d.wheel(Target::suffix("\"nav\""), vec2(0.0, -200.0))
        .frames(6);
    assert!(
        rect_ending(&d, "\"rows\"/0").top() < first.top() - 100.0,
        "the content scrolled"
    );
    assert_eq!(rect_ending(&d, "\"head\""), head);
    assert_eq!(rect_ending(&d, "\"foot\""), foot);
}

/// The sidebar's and the inset's rects, for `side` and `variant`.
fn laid_out(side: Side, variant: Variant) -> (Rect, Rect, Rect) {
    let d = driver(
        App {
            side,
            variant,
            ..App::default()
        },
        mail,
    );
    let sidebar = rect_ending(&d, &format!("\"app\"/<Sidebar({side:?})>"));
    let inner = after(&d, &format!("<Sidebar({side:?})>/<Clip>/<Container>"));
    let inset = rect_ending(&d, "\"app\"/<Inset>");
    (sidebar, inner, inset)
}

/// `rect` mirrored across the provider's middle.
fn mirrored(rect: Rect) -> Rect {
    Rect::from_x_y_ranges(SIZE.x - rect.right()..=SIZE.x - rect.left(), rect.y_range())
}

#[test]
fn each_variant_lays_out_as_shadcn_s() {
    let (sidebar, inner, inset) = laid_out(Side::Left, Variant::Sidebar);
    assert_eq!(sidebar.width(), 256.0, "shadcn's 16rem");
    assert_eq!(sidebar.height(), SIZE.y);
    assert_eq!(
        inner.width(),
        255.0,
        "inside the border on the inset's side"
    );
    assert_eq!(inset.left(), sidebar.right());
    assert_eq!(inset.right(), SIZE.x);

    let (sidebar, inner, inset) = laid_out(Side::Left, Variant::Floating);
    assert_eq!(inner, sidebar.shrink(8.0), "a floating box is inset by p-2");
    assert_eq!(inset.left(), sidebar.right());

    let (sidebar, inner, inset) = laid_out(Side::Left, Variant::Inset);
    assert_eq!(inner, sidebar.shrink(8.0));
    assert_eq!(
        inset,
        Rect::from_min_max(
            egui::pos2(sidebar.right(), 8.0),
            egui::pos2(SIZE.x - 8.0, SIZE.y - 8.0)
        ),
        "an inset beside an inset sidebar is a card with m-2 ml-0"
    );
}

#[test]
fn a_sidebar_on_the_right_mirrors_one_on_the_left() {
    for variant in [Variant::Sidebar, Variant::Floating, Variant::Inset] {
        let (left, left_inner, left_inset) = laid_out(Side::Left, variant);
        let (right, right_inner, right_inset) = laid_out(Side::Right, variant);
        assert_eq!(right, mirrored(left), "{variant:?}: the sidebar");
        assert_eq!(right_inner, mirrored(left_inner), "{variant:?}: its box");
        assert_eq!(right_inset, mirrored(left_inset), "{variant:?}: the inset");
    }
}

#[test]
fn the_parts_say_their_roles_names_and_which_is_current() {
    let d = driver(App::default(), mail);
    let h = d.harness();
    let group = h.get_by_role_and_label(Role::Group, "Mail");
    let links: Vec<_> = group
        .query_all_by_role(Role::Link)
        .map(|link| link.accesskit_node().label().unwrap_or_default())
        .collect();
    assert_eq!(
        links, PAGES,
        "the group holds its links, named by its label"
    );
    let current: Vec<_> = group
        .query_all_by_role(Role::Link)
        .filter(|link| link.accesskit_node().aria_current().is_some())
        .map(|link| link.accesskit_node().label().unwrap_or_default())
        .collect();
    assert_eq!(current, ["Inbox"], "only the active page is current");
    assert_eq!(
        h.query_all_by_role(Role::List).count(),
        3,
        "each menu is a list"
    );
    assert_eq!(h.query_all_by_role(Role::ListItem).count(), 5);
    h.get_by_role_and_label(Role::Button, "Acme");
    h.get_by_role_and_label(Role::Button, "Me");
    let main = h
        .query_all_by_role(Role::Main)
        .next()
        .expect("the inset is the page's main content");
    assert_eq!(
        main.query_all_by_role(Role::Button)
            .map(|b| b.accesskit_node().label().unwrap_or_default())
            .collect::<Vec<_>>(),
        ["Compose"]
    );
}

/// The label of the view's button or link that has the keyboard focus, if
/// one has.
fn focused(d: &Driver<App>) -> Option<String> {
    let h = d.harness();
    [Role::Button, Role::Link]
        .into_iter()
        .flat_map(|role| h.query_all_by_role(role))
        .find(|node| node.accesskit_node().is_focused())
        .and_then(|node| node.accesskit_node().label())
        .filter(|label| LABELS.contains(&label.as_str()))
}

/// The labels of the mail view's controls.
const LABELS: [&str; 6] = ["Acme", "Inbox", "Drafts", "Sent", "Me", "Compose"];

/// The labels Tab visits from the start, in order.
fn tab_order(side: Side) -> Vec<String> {
    let mut d = driver(
        App {
            side,
            ..App::default()
        },
        mail,
    );
    let mut order = Vec::new();
    for _ in 0..10 {
        d.press(egui::Key::Tab).frames(2);
        order.extend(focused(&d).filter(|label| order.last() != Some(label)));
    }
    order
}

#[test]
fn tab_follows_the_tree_and_a_right_sidebar_comes_after_the_inset() {
    assert_eq!(
        tab_order(Side::Left),
        ["Acme", "Inbox", "Drafts", "Sent", "Me", "Compose"]
    );
    assert_eq!(
        tab_order(Side::Right),
        ["Compose", "Acme", "Inbox", "Drafts", "Sent", "Me"]
    );
}

#[test]
fn a_menu_button_runs_its_click_and_takes_the_active_look() {
    let mut d = driver(App::default(), mail);
    let fill = |d: &Driver<App>, name: &str| {
        let rect = d.rect(Target::role(Role::Link, name));
        d.frame()
            .nodes()
            .filter(|node| node.rect() == rect)
            .any(|node| node.paint().background.is_some())
    };
    assert!(fill(&d, "Inbox"), "the active page is filled");
    assert!(!fill(&d, "Drafts"));
    d.click(Target::role(Role::Link, "Drafts")).frames(4);
    assert_eq!(d.app().page, "Drafts");
    d.hover(egui::pos2(SIZE.x - 10.0, SIZE.y - 10.0)).frames(4);
    assert!(fill(&d, "Drafts"), "the new page is filled");
    assert!(!fill(&d, "Inbox"));
}

/// Projects whose actions show on hover, under a folding group.
fn projects(b: &mut Builder<'_, '_, App>, app: &App) {
    let (count, open) = (app.projects, app.open);
    b.div_with_key("frame", tw().w_px(SIZE.x).h_px(SIZE.y), |b| {
        b.sidebar_provider("app", |p| {
            p.sidebar(move |s| {
                s.content("nav", |b| {
                    b.sidebar_group("projects", |b| {
                        b.sidebar_menu("projects", |b| {
                            for n in 0..count {
                                b.sidebar_menu_item(n, |b| {
                                    b.sidebar_menu_button(n, format!("Project {n}"))
                                        .badge("7")
                                        .action(
                                            Action::new(
                                                Icon::new(icons::CLOSE),
                                                format!("Remove {n}"),
                                                |app: &mut App| app.acted += 1,
                                            )
                                            .show_on_hover(),
                                        )
                                        .on_click(|_: &mut App| {});
                                });
                            }
                        });
                    })
                    .label("Projects")
                    .collapsible(open.into(), |app: &mut App, open| app.open = open)
                    .action(Icon::new(icons::PLUS), "Add Project", |app: &mut App| {
                        app.projects += 1;
                    })
                    .add();
                })
                .add();
            })
            .add();
            p.inset(|_| {});
        })
        .add();
    });
}

/// How opaque the icon painted inside `rect` is: 0 for none.
fn opacity(d: &Driver<App>, rect: Rect) -> f32 {
    support::textured(d)
        .iter()
        .filter(|mesh| rect.contains_rect(mesh.calc_bounds()))
        .flat_map(|mesh| mesh.vertices.iter())
        .map(|vertex| f32::from(vertex.color.a()) / 255.0)
        .fold(0.0, f32::max)
}

#[test]
fn an_action_shown_on_hover_appears_with_its_items_hover_and_its_button_leaves_it_room() {
    let mut d = driver(App::default(), projects);
    let action = d.rect(Target::role(Role::Button, "Remove 0"));
    let button = d.rect(Target::role(Role::Button, "Project 0"));
    assert!(
        button.contains_rect(action),
        "precondition: the action sits over the end of its button"
    );
    assert_eq!(
        opacity(&d, action),
        0.0,
        "hidden while its item is not hovered"
    );
    d.hover(button.left_center() + vec2(4.0, 0.0)).frames(4);
    assert_eq!(opacity(&d, action), 1.0, "shown while its item is hovered");
    let label = d.painted().expect("Project 0").rect();
    assert!(
        label.right() <= button.right() - 32.0,
        "the button keeps pr-8 for its action: {label:?} in {button:?}"
    );
    d.click(Target::role(Role::Button, "Remove 0")).frames(4);
    assert_eq!(d.app().acted, 1, "the action runs");
    d.click(Target::role(Role::Button, "Add Project")).frames(4);
    assert_eq!(d.app().projects, 3, "the group's action runs");
}

#[test]
fn an_action_shown_on_hover_shows_while_its_item_holds_the_focus() {
    let mut d = driver(App::default(), projects);
    let action = d.rect(Target::role(Role::Button, "Remove 1"));
    let on_project = |d: &Driver<App>| matches!(d.focused(), Some(eggshell_ui::testing::Focused::Node(path)) if path.ends_with("\"projects\"/1/1"));
    for _ in 0..12 {
        if on_project(&d) {
            break;
        }
        d.press(egui::Key::Tab).frames(2);
    }
    assert!(on_project(&d), "precondition: Tab reaches Project 1");
    d.frames(4);
    assert_eq!(opacity(&d, action), 1.0);
}

#[test]
fn a_collapsible_groups_label_folds_it() {
    let mut d = driver(App::default(), projects);
    let label = d
        .harness()
        .get_by_role_and_label(Role::Button, "Projects")
        .accesskit_node()
        .data()
        .is_expanded();
    assert_eq!(label, Some(true));
    d.click(Target::role(Role::Button, "Projects")).frames(30);
    assert!(!d.app().open);
    assert!(
        !d.exists(Target::role(Role::Button, "Project 0")),
        "a folded group's menu is gone"
    );
    let named = d.harness().get_by_role_and_label(Role::Group, "Projects");
    assert!(named.accesskit_node().role() == Role::Group);
}

#[test]
fn every_style_draws_every_part_with_no_missing_look_entry() {
    for style in ShadcnStyle::ALL.iter().copied() {
        for variant in [Variant::Sidebar, Variant::Floating, Variant::Inset] {
            let d = driver_in(
                App {
                    variant,
                    ..App::default()
                },
                mail,
                style,
            );
            assert!(
                d.reports().is_empty(),
                "{style:?} {variant:?}: {:?}",
                d.reports()
            );
        }
        let d = driver_in(App::default(), projects, style);
        assert!(d.reports().is_empty(), "{style:?}: {:?}", d.reports());
    }
}

/// A tap at `at`: a touch, then the click egui makes of it.
fn tap(d: &mut Driver<App>, at: egui::Pos2) {
    d.event(egui::Event::Touch {
        device_id: egui::TouchDeviceId(0),
        id: egui::TouchId(0),
        phase: egui::TouchPhase::Start,
        pos: at,
        force: None,
    });
    d.click(at).frames(4);
}

/// Projects whose "More" actions, shown on hover, open a menu.
fn project_menus(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div_with_key("frame", tw().w_px(SIZE.x).h_px(SIZE.y), |b| {
        b.sidebar_provider("app", |p| {
            p.sidebar(|s| {
                s.content("nav", |b| {
                    b.sidebar_menu("projects", |b| {
                        for n in 0..2 {
                            b.sidebar_menu_item(n, |b| {
                                b.sidebar_menu_button(n, format!("Project {n}"))
                                    .action(
                                        Action::menu(Icon::new(icons::PLUS), "More", |m| {
                                            m.item("share", "Share").on_click(|app: &mut App| {
                                                app.acted += 1;
                                            });
                                        })
                                        .show_on_hover(),
                                    )
                                    .on_click(|_: &mut App| {});
                            });
                        }
                    });
                })
                .add();
            })
            .add();
            p.inset(|b| {
                b.div_with_key("page", tw().size_full(), |_| {});
            });
        })
        .add();
    });
}

#[test]
fn an_action_shown_on_hover_shows_on_a_touch_screen_and_its_menu_works_by_touch() {
    let mut d = driver(App::default(), project_menus);
    let more = |d: &Driver<App>| {
        d.frame()
            .nodes()
            .filter(|node| node.path().ends_with("/0/Action"))
            .map(|node| node.rect())
            .next()
            .expect("the first project's action")
    };
    let action = more(&d);
    assert_eq!(
        opacity(&d, action),
        0.0,
        "precondition: hidden with a mouse"
    );
    let page = d.rect(Target::suffix("\"page\""));
    tap(&mut d, page.center());
    assert_eq!(
        opacity(&d, action),
        1.0,
        "shown once input is by touch, with no item hovered"
    );
    tap(&mut d, action.center());
    let share = Target::role(Role::MenuItem, "Share");
    assert!(d.exists(share.clone()), "a tap opens its menu");
    d.frames(10);
    assert!(d.exists(share.clone()), "the menu stays open");
    assert_eq!(opacity(&d, more(&d)), 1.0, "the action stays shown");
    let at = d.rect(share).center();
    tap(&mut d, at);
    assert_eq!(d.app().acted, 1, "a tap on its item runs it");
}

/// Text fields in a left and a right sidebar's headers and in the inset.
fn fields(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div_with_key("frame", tw().w_px(SIZE.x).h_px(SIZE.y), |b| {
        b.sidebar_provider("app", |p| {
            for (side, name) in [(Side::Left, "Left"), (Side::Right, "Right")] {
                p.sidebar(move |s| {
                    s.header(|b| {
                        b.text_field(name, "")
                            .named(name)
                            .on_change(|_: &mut App, _| {});
                    });
                })
                .side(side)
                .variant(Variant::Floating)
                .add();
            }
            p.inset(|b| {
                b.text_field("Inset", "")
                    .named("Inset")
                    .on_change(|_: &mut App, _| {});
            });
        })
        .add();
    });
}

/// A sidebar whose header holds a search field with an icon, as shadcn's
/// sidebar-01 search form.
fn search(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div_with_key("frame", tw().w_px(SIZE.x).h_px(SIZE.y), |b| {
        b.sidebar_provider("app", |p| {
            p.sidebar(|s| {
                s.header(|b| {
                    b.sidebar_input("search", "")
                        .placeholder("Search the docs...")
                        .leading(Icon::new(icons::SEARCH))
                        .named("Search")
                        .on_change(|_: &mut App, _| {});
                });
            })
            .add();
            p.inset(|_| {});
        })
        .add();
    });
}

#[test]
fn a_sidebar_input_is_shadcns_h_8_field_with_its_icon_over_the_padding() {
    let mut d = driver(App::default(), search);
    let field = d.rect(Target::role(Role::TextInput, "Search"));
    assert_eq!(field.height(), 32.0, "h-8");
    assert_eq!(
        field.width(),
        256.0 - 1.0 - 16.0,
        "w-full in the p-2 header of the 16rem sidebar inside its border-r"
    );
    let placeholder = d
        .painted()
        .text("Search the docs...")
        .expect("the placeholder is painted")
        .rect();
    assert!(
        (placeholder.left() - (field.left() + 32.0)).abs() < 1.0,
        "the text starts after pl-8: {placeholder:?} in {field:?}"
    );
    d.click(egui::pos2(field.left() + 16.0, field.center().y))
        .frames(3);
    assert!(
        field_focused(&d, "Search"),
        "a press on the icon lands in the field"
    );
}

/// Whether the text field named `name` holds the keyboard focus.
fn field_focused(d: &Driver<App>, name: &str) -> bool {
    d.harness()
        .get_by_role_and_label(Role::TextInput, name)
        .accesskit_node()
        .is_focused()
}

#[test]
fn every_text_field_beside_and_in_sidebars_takes_the_focus_by_click_tap_and_tab() {
    for name in ["Left", "Inset", "Right"] {
        let field = Target::role(Role::TextInput, name);
        let mut d = driver(App::default(), fields);
        d.click(field.clone()).frames(3);
        assert!(field_focused(&d, name), "{name}: a click focuses it");
        let mut d = driver(App::default(), fields);
        let at = d.rect(field).center();
        tap(&mut d, at);
        assert!(field_focused(&d, name), "{name}: a tap focuses it");
    }
    let mut d = driver(App::default(), fields);
    let mut order = Vec::new();
    for _ in 0..8 {
        d.press(egui::Key::Tab).frames(2);
        for name in ["Left", "Inset", "Right"] {
            if field_focused(&d, name) && order.last() != Some(&name) {
                order.push(name);
            }
        }
    }
    assert_eq!(
        order,
        ["Left", "Inset", "Right"],
        "Tab reaches each in turn"
    );
}

/// The width of the collapsing view's row, which leaves the window room
/// for the frame's offset.
const ROW: f32 = SIZE.x - 16.0;

/// A sidebar of pages with icons and a rail, collapsing as the app says,
/// beside an inset holding a trigger, a search field and the page.
fn collapsing(b: &mut Builder<'_, '_, App>, app: &App) {
    let (page, side, variant, collapsible) = (app.page, app.side, app.variant, app.collapsible);
    let (nav, keeps, shortcut) = (app.nav, app.keeps, app.shortcut);
    b.div_with_key("frame", tw().w_px(ROW).h_px(SIZE.y), |b| {
        let provider = b
            .sidebar_provider("app", |p| {
                p.sidebar(move |s| {
                    s.content("nav", |b| {
                        b.sidebar_group("mail", |b| {
                            b.sidebar_menu("pages", |b| {
                                for name in PAGES {
                                    b.sidebar_menu_item(name, |b| {
                                        b.sidebar_menu_button(name, name)
                                            .icon(Icon::new(icons::FILE))
                                            .is_active(name == page)
                                            .badge("3")
                                            .on_click(move |app: &mut App| app.page = name);
                                    });
                                }
                            });
                        })
                        .label("Mail")
                        .add();
                    })
                    .add();
                })
                .side(side)
                .variant(variant)
                .collapsible(collapsible)
                .rail()
                .add();
                p.inset(|b| {
                    b.div(tw().flex().items_center().gap(2.0).p(2.0), |b| {
                        b.sidebar_trigger("toggle").add();
                        b.text_field("search", "")
                            .named("Search")
                            .on_change(|_: &mut App, _| {});
                    });
                    b.div_with_key("page", tw().flex_1().w_full(), |_| {});
                });
            })
            .shortcut(shortcut);
        match keeps {
            Keeps::App => provider
                .open(nav.into(), |app: &mut App, open| {
                    app.asked.push(open);
                    app.nav = open;
                })
                .add(),
            Keeps::Provider => provider.add(),
        }
    });
}

/// The collapsing view's driver for `app`.
fn collapsing_driver(app: App) -> Driver<App> {
    driver(app, collapsing)
}

/// The sidebar's column, its box and the inset.
fn columns(d: &Driver<App>, side: Side) -> (Rect, Option<Rect>, Rect) {
    let column = rect_ending(d, &format!("\"app\"/<Sidebar({side:?})>"));
    let container = d
        .frame()
        .nodes()
        .any(|node| node.path().ends_with("/<Clip>/<Container>"))
        .then(|| rect_ending(d, "/<Clip>/<Container>"));
    (column, container, rect_ending(d, "\"app\"/<Inset>"))
}

/// The rects of every node of the frame, by path.
fn layout(d: &Driver<App>) -> Vec<(String, Rect)> {
    support::nodes(d)
}

/// The trigger.
fn trigger() -> Target {
    Target::suffix("\"toggle\"")
}

/// Ctrl+B, Cmd+B on macOS.
fn ctrl_b() -> eggshell_ui::Chord {
    eggshell_ui::Chord::new(egui::Modifiers::COMMAND, egui::Key::B).expect("a chord")
}

#[test]
fn each_collapse_mode_narrows_the_column_and_the_inset_follows() {
    for (collapsible, variant, closed) in [
        (Collapsible::Offcanvas, Variant::Sidebar, 0.0),
        (Collapsible::Icon, Variant::Sidebar, 48.0),
        (Collapsible::Icon, Variant::Floating, 64.0),
        (Collapsible::Icon, Variant::Inset, 64.0),
        (Collapsible::None, Variant::Sidebar, 256.0),
    ] {
        let mut d = collapsing_driver(App {
            collapsible,
            variant,
            ..App::default()
        });
        let (column, _, inset) = columns(&d, Side::Left);
        assert_eq!(column.width(), 256.0, "{collapsible:?}: open");
        assert!(inset.left() >= column.right(), "{collapsible:?}: open");
        d.click(trigger()).settle();
        let (column, container, inset) = columns(&d, Side::Left);
        assert_eq!(
            column.width(),
            closed,
            "{collapsible:?} {variant:?}: closed"
        );
        let gap = if variant == Variant::Inset { 8.0 } else { 0.0 };
        let shut = if collapsible == Collapsible::None {
            0.0
        } else {
            gap
        };
        assert_eq!(
            inset.left(),
            column.right() + shut,
            "{collapsible:?} {variant:?}: the inset follows the column"
        );
        let page = rect_ending(&d, "\"app\"/\"page\"");
        assert!(
            page.left() >= inset.left() && page.right() <= inset.right(),
            "{collapsible:?}: the inset's content is inside it"
        );
        match collapsible {
            Collapsible::Offcanvas => assert!(container.is_none(), "a closed box is not built"),
            _ => {
                let ring = if collapsible == Collapsible::Icon && variant != Variant::Sidebar {
                    2.0
                } else {
                    0.0
                };
                assert_eq!(
                    container.map(|c| c.width()),
                    Some(closed + ring),
                    "{collapsible:?} {variant:?}: the box is as wide as the column, and its ring"
                );
            }
        }
    }
}

#[test]
fn a_sidebar_slides_toward_its_own_edge() {
    for side in [Side::Left, Side::Right] {
        let mut d = collapsing_driver(App {
            side,
            ..App::default()
        });
        d.click(trigger()).advance(Duration::from_millis(100));
        let (column, container, _) = columns(&d, side);
        let container = container.expect("the box is built while it moves");
        assert!(
            column.width() > 0.0 && column.width() < 256.0,
            "{side:?}: precondition: halfway, {column:?}"
        );
        assert_eq!(
            container.width(),
            256.0,
            "{side:?}: the box keeps its width"
        );
        match side {
            Side::Left => {
                assert_eq!(column.left(), 0.0);
                assert_eq!(container.right(), column.right(), "slides out to the left");
            }
            Side::Right => {
                assert_eq!(column.right(), ROW);
                assert_eq!(container.left(), column.left(), "slides out to the right");
            }
        }
    }
}

#[test]
fn the_layout_holds_still_once_the_sidebar_has_moved() {
    for collapsible in [Collapsible::Offcanvas, Collapsible::Icon] {
        for side in [Side::Left, Side::Right] {
            let mut d = collapsing_driver(App {
                side,
                collapsible,
                ..App::default()
            });
            for _ in 0..2 {
                d.click(trigger());
                let settled = d.try_settle();
                assert!(
                    settled.is_ok(),
                    "{collapsible:?} {side:?}: nothing keeps repainting"
                );
                let before = layout(&d);
                d.frames(5);
                assert_eq!(
                    layout(&d),
                    before,
                    "{collapsible:?} {side:?}: frame to frame"
                );
            }
        }
    }
}

#[test]
fn the_trigger_and_the_rail_toggle_by_click_and_by_tap() {
    for side in [Side::Left, Side::Right] {
        let mut d = collapsing_driver(App {
            side,
            ..App::default()
        });
        d.click(trigger()).settle();
        assert_eq!(d.app().asked, [false], "{side:?}: the trigger closes");
        let at = d.rect(trigger()).center();
        tap(&mut d, at);
        d.settle();
        assert_eq!(d.app().asked, [false, true], "{side:?}: a tap on it opens");
        let rail = rect_ending(&d, &format!("<Sidebar({side:?})>/<Rail>"));
        let column = rect_ending(&d, &format!("\"app\"/<Sidebar({side:?})>"));
        assert_eq!(rail.width(), 16.0, "{side:?}: w-4");
        let edge = match side {
            Side::Left => column.right(),
            Side::Right => column.left(),
        };
        assert_eq!(
            rail.center().x,
            edge,
            "{side:?}: the rail straddles the edge"
        );
        let over_inset = match side {
            Side::Left => edge + 4.0,
            Side::Right => edge - 4.0,
        };
        let origin = d.rect(Target::suffix("\"frame\"")).min.to_vec2();
        d.click(egui::pos2(over_inset, SIZE.y / 2.0) + origin)
            .settle();
        assert_eq!(
            d.app().asked,
            [false, true, false],
            "{side:?}: the rail closes"
        );
        let rail = rect_ending(&d, &format!("<Sidebar({side:?})>/<Rail>"));
        let within = match side {
            Side::Left => rail.right() - 2.0,
            Side::Right => rail.left() + 2.0,
        };
        assert!(
            (0.0..ROW).contains(&within),
            "{side:?}: a closed sidebar's rail stays at the row's edge: {rail:?}"
        );
        tap(&mut d, egui::pos2(within, SIZE.y / 2.0) + origin);
        d.settle();
        assert_eq!(
            d.app().asked,
            [false, true, false, true],
            "{side:?}: a tap on the rail opens"
        );
    }
}

#[test]
fn the_rail_is_a_button_tab_passes_by() {
    let mut d = collapsing_driver(App::default());
    let rails = d
        .harness()
        .query_all_by_role(Role::Button)
        .filter(|node| node.accesskit_node().label().as_deref() == Some("Toggle Sidebar"))
        .count();
    assert_eq!(rails, 2, "the trigger and the rail are named buttons");
    for _ in 0..12 {
        d.press(egui::Key::Tab).frames(2);
        let on_rail = matches!(
            d.focused(),
            Some(eggshell_ui::testing::Focused::Node(path)) if path.ends_with("/<Rail>")
        );
        assert!(!on_rail, "Tab never reaches the rail");
    }
}

#[test]
fn the_shortcut_toggles_unless_a_text_field_has_the_keyboard() {
    let mut d = collapsing_driver(App::default());
    d.press(ctrl_b()).settle();
    assert_eq!(d.app().asked, [false], "Ctrl+B closes");
    d.press(ctrl_b()).settle();
    assert_eq!(d.app().asked, [false, true], "and opens");
    d.click(Target::role(Role::TextInput, "Search")).frames(3);
    assert!(
        field_focused(&d, "Search"),
        "precondition: the field has the keyboard"
    );
    d.press(ctrl_b()).settle();
    assert_eq!(d.app().asked, [false, true], "ignored while typing");
    assert!(d.app().nav);
}

#[test]
fn the_shortcut_can_be_rebound_or_turned_off() {
    let alt_s = eggshell_ui::Chord::new(egui::Modifiers::ALT, egui::Key::S).expect("a chord");
    let mut d = collapsing_driver(App {
        shortcut: Shortcut::Chord(alt_s),
        ..App::default()
    });
    d.press(ctrl_b()).settle();
    assert!(d.app().asked.is_empty(), "Ctrl+B is the app's once rebound");
    d.press(alt_s).settle();
    assert_eq!(d.app().asked, [false], "the new chord toggles");
    let mut d = collapsing_driver(App {
        shortcut: Shortcut::Off,
        ..App::default()
    });
    d.press(ctrl_b()).settle();
    assert!(
        d.app().asked.is_empty(),
        "no key toggles a provider turned off"
    );
}

#[test]
fn a_controlled_sidebar_follows_the_app_and_an_uncontrolled_one_keeps_its_own() {
    let mut d = collapsing_driver(App {
        nav: false,
        ..App::default()
    });
    let (column, ..) = columns(&d, Side::Left);
    assert_eq!(column.width(), 0.0, "the app says closed");
    d.app_mut().nav = true;
    d.settle();
    let (column, ..) = columns(&d, Side::Left);
    assert_eq!(column.width(), 256.0, "the app opens it");

    let mut d = collapsing_driver(App {
        keeps: Keeps::Provider,
        ..App::default()
    });
    d.click(trigger()).settle();
    let (column, ..) = columns(&d, Side::Left);
    assert_eq!(column.width(), 0.0, "it closed itself");
    d.frames(10);
    assert_eq!(columns(&d, Side::Left).0.width(), 0.0, "and stays closed");
    d.click(trigger()).settle();
    assert_eq!(columns(&d, Side::Left).0.width(), 256.0, "and opens again");
    assert!(d.app().asked.is_empty(), "nothing asks the app");
}

#[test]
fn a_sidebar_closed_off_its_edge_is_not_tabbed_to() {
    let mut d = collapsing_driver(App {
        nav: false,
        ..App::default()
    });
    for _ in 0..8 {
        d.press(egui::Key::Tab).frames(2);
        assert!(
            focused(&d).is_none_or(|label| !PAGES.contains(&label.as_str())),
            "Tab skips the closed sidebar's links"
        );
    }
}

/// Whether a tooltip is shown.
fn tooltip_shown(d: &Driver<App>) -> bool {
    support::nodes(d)
        .iter()
        .any(|(path, _)| path.contains("Tooltip("))
}

/// Whether hovering the menu button `name` shows a tooltip.
fn hover_tips(d: &mut Driver<App>, name: &str) -> bool {
    d.hover(egui::pos2(SIZE.x - 10.0, SIZE.y - 10.0))
        .advance(Duration::from_secs(2));
    assert!(!tooltip_shown(d), "precondition: no tooltip");
    d.hover(Target::role(Role::Button, name))
        .advance(Duration::from_secs(2));
    tooltip_shown(d)
}

#[test]
fn menu_buttons_show_their_tooltips_only_while_collapsed_to_icons() {
    for side in [Side::Left, Side::Right] {
        let mut d = collapsing_driver(App {
            side,
            collapsible: Collapsible::Icon,
            ..App::default()
        });
        assert!(!hover_tips(&mut d, "Drafts"), "{side:?}: open, no tooltip");
        d.click(trigger()).settle();
        for name in PAGES {
            assert!(
                hover_tips(&mut d, name),
                "{side:?}: {name} shows its tooltip"
            );
            assert!(d.painted().shows(name), "{side:?}: the tooltip says {name}");
        }
        let button = d.rect(Target::role(Role::Button, "Sent"));
        let tip = support::nodes(&d)
            .into_iter()
            .find(|(path, _)| path.contains("Tooltip(") && path.ends_with("/\"Box\""))
            .map(|(_, rect)| rect)
            .expect("the tooltip's box");
        match side {
            Side::Left => assert!(tip.left() >= button.right(), "beside, toward the inset"),
            Side::Right => assert!(tip.right() <= button.left(), "beside, toward the inset"),
        }
    }
    let mut d = collapsing_driver(App::default());
    d.click(trigger()).settle();
    d.click(trigger()).settle();
    assert!(!hover_tips(&mut d, "Drafts"), "offcanvas: no tooltip");
}

/// Whether `text` is painted where its clip lets it show.
fn visible(d: &Driver<App>, text: &str) -> bool {
    d.painted().texts().any(|painted| {
        let shown = painted.rect().intersect(painted.clip());
        painted.text() == text && shown.width() > 0.5 && shown.height() > 0.5
    })
}

#[test]
fn collapsed_to_icons_the_buttons_are_icons_and_the_rest_hides() {
    let mut d = collapsing_driver(App {
        collapsible: Collapsible::Icon,
        ..App::default()
    });
    assert!(visible(&d, "Mail") && visible(&d, "3") && visible(&d, "Inbox"));
    d.click(trigger()).settle();
    let button = d.rect(Target::role(Role::Button, "Inbox"));
    assert_eq!(button.size(), vec2(32.0, 32.0), "size-8");
    assert!(!visible(&d, "3"), "the badges hide");
    assert!(!visible(&d, "Inbox"), "the labels hide");
    d.click(Target::role(Role::Button, "Drafts")).frames(4);
    assert_eq!(d.app().page, "Drafts", "an icon still presses");
    let at = d.rect(Target::role(Role::Button, "Sent")).center();
    tap(&mut d, at);
    assert_eq!(d.app().page, "Sent", "and taps");
}

#[test]
fn a_trigger_outside_a_provider_is_reported() {
    fn alone(b: &mut Builder<'_, '_, App>, _: &App) {
        b.sidebar_trigger("toggle").add();
    }
    let mut d = driver(App::default(), alone);
    d.expect_reported(eggshell_ui::Problem::TriggerWithoutSidebar);
}

#[test]
fn every_style_draws_the_collapsed_states_with_no_missing_look_entry() {
    for style in ShadcnStyle::ALL.iter().copied() {
        for collapsible in [Collapsible::Offcanvas, Collapsible::Icon] {
            for variant in [Variant::Sidebar, Variant::Floating, Variant::Inset] {
                let d = driver_in(
                    App {
                        collapsible,
                        variant,
                        nav: false,
                        ..App::default()
                    },
                    collapsing,
                    style,
                );
                assert!(
                    d.reports().is_empty(),
                    "{style:?} {variant:?}: {:?}",
                    d.reports()
                );
            }
        }
    }
}

/// A sidebar collapsed to its icons whose menu holds every size, an
/// active button and an outline one, and a large button with custom
/// content in its header.
fn icon_column(b: &mut Builder<'_, '_, App>, app: &App) {
    let (side, variant) = (app.side, app.variant);
    b.div_with_key("frame", tw().w_px(ROW).h_px(SIZE.y), |b| {
        b.sidebar_provider("app", |p| {
            p.sidebar(move |s| {
                s.content("nav", |b| {
                    b.sidebar_group("sizes", |b| {
                        b.sidebar_menu("sizes", |b| {
                            for (name, size) in [
                                ("Small", ButtonSize::Small),
                                ("Default", ButtonSize::Default),
                                ("Large", ButtonSize::Large),
                            ] {
                                b.sidebar_menu_item(name, |b| {
                                    b.sidebar_menu_button(name, name)
                                        .icon(Icon::new(icons::INFO))
                                        .size(size)
                                        .is_active(name == "Default")
                                        .badge("3")
                                        .on_click(|_: &mut App| {});
                                });
                            }
                            b.sidebar_menu_item("Outline", |b| {
                                b.sidebar_menu_button("Outline", "Outline")
                                    .icon(Icon::new(icons::FILE))
                                    .outline()
                                    .on_click(|_: &mut App| {});
                            });
                        });
                    })
                    .label("Sizes")
                    .add();
                })
                .add();
            })
            .side(side)
            .variant(variant)
            .collapsible(Collapsible::Icon)
            .add();
            p.inset(|_| {});
        })
        .open(eggshell_ui::overlay::Shown::Closed, |_: &mut App, _| {})
        .add();
    });
}

#[test]
fn collapsed_to_icons_every_icon_sits_on_the_column_s_center_line() {
    const BUTTONS: [&str; 4] = ["Small", "Default", "Large", "Outline"];
    let mut misses = Vec::new();
    for style in ShadcnStyle::ALL.iter().copied() {
        for side in [Side::Left, Side::Right] {
            for variant in [Variant::Sidebar, Variant::Floating, Variant::Inset] {
                let at = format!("{style:?} {side:?} {variant:?}");
                let d = driver_in(
                    App {
                        side,
                        variant,
                        ..App::default()
                    },
                    icon_column,
                    style,
                );
                let column = d.rect(Target::suffix(&format!("\"app\"/<Sidebar({side:?})>")));
                let meshes = support::textured(&d);
                let mut boxes = Vec::new();
                for name in BUTTONS {
                    let button = d.rect(Target::role(Role::Button, name));
                    let icon = meshes
                        .iter()
                        .map(|mesh| mesh.calc_bounds())
                        .find(|bounds| button.contains_rect(*bounds))
                        .unwrap_or_else(|| panic!("{at}: {name}'s icon"));
                    if (icon.center().x - column.center().x).abs() > 0.5 {
                        misses.push(format!(
                            "{at}: {name}'s icon at {} off the column's center {}",
                            icon.center().x,
                            column.center().x
                        ));
                    }
                    if (icon.center().y - button.center().y).abs() > 0.5 {
                        misses.push(format!("{at}: {name}'s icon is not centered in its box"));
                    }
                    boxes.push((name, button));
                }
                for (name, button) in &boxes {
                    if button.size() != vec2(32.0, 32.0) {
                        misses.push(format!("{at}: {name} is {:?}, not size-8", button.size()));
                    }
                    if button.left() != boxes[0].1.left() {
                        misses.push(format!("{at}: {name} does not line up with the others"));
                    }
                }
            }
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("\n"));
}

/// A provider keyed `"app"` whose sidebar holds `in_sidebar` and whose
/// inset holds a scope `"viewport"` around `in_inset`, laid out headless.
fn keyed_inside(
    headless: &mut eggshell_ui::testing::Headless,
    in_sidebar: &'static str,
    in_inset: &'static str,
    ids: &RefCell<Vec<egui::Id>>,
) -> eggshell_ui::Placed<()> {
    headless.layout(&(), |b: &mut Builder<'_, '_, ()>, _| {
        b.div_with_key("frame", tw().w_px(SIZE.x).h_px(SIZE.y), |b| {
            b.sidebar_provider("app", |p| {
                p.sidebar(|s| {
                    s.header(|b| {
                        ids.borrow_mut().push(b.id_of(in_sidebar));
                        b.div_with_key(in_sidebar, tw().h(8.0), |_| {});
                    });
                })
                .add();
                p.inset(|b| {
                    b.scope("viewport", |b| {
                        ids.borrow_mut().push(b.id_of(in_inset));
                        b.div_with_key(in_inset, tw().h(8.0), |_| {});
                    });
                });
            })
            .add();
        });
    })
}

#[test]
fn the_app_s_keys_inside_the_provider_are_found_from_the_provider() {
    let mut headless = eggshell_ui::testing::Headless::new(SIZE);
    let ids = RefCell::new(Vec::new());
    let placed = keyed_inside(&mut headless, "head", "page", &ids);
    let provider = placed.at("frame").at("app");
    let provider_id = provider.id().expect("the provider has an id");
    let head = provider.at("head");
    let page = provider.at("viewport").at("page");
    assert_eq!(head.id(), Some(eggshell_ui::child_id(provider_id, "head")));
    let viewport = eggshell_ui::child_id(provider_id, "viewport");
    assert_eq!(page.id(), Some(eggshell_ui::child_id(viewport, "page")));
    assert_eq!(
        ids.take().into_iter().map(Some).collect::<Vec<_>>(),
        [head.id(), page.id()],
        "id_of inside agrees"
    );
}

#[cfg(debug_assertions)]
#[test]
fn a_key_in_both_the_sidebar_and_the_inset_is_a_reported_repeat() {
    let mut headless = eggshell_ui::testing::Headless::new(SIZE);
    let ids = RefCell::new(Vec::new());
    headless.layout(&(), |b: &mut Builder<'_, '_, ()>, _| {
        b.sidebar_provider("app", |p| {
            p.sidebar(|s| {
                s.header(|b| {
                    b.div_with_key("twice", tw().h(8.0), |b| {
                        ids.borrow_mut().push(b.id_of("in"))
                    });
                });
            })
            .add();
            p.inset(|b| {
                b.div_with_key("twice", tw().h(8.0), |b| {
                    ids.borrow_mut().push(b.id_of("in"))
                });
            });
        })
        .add();
    });
    let report =
        eggshell_ui::testing::assert_reported(headless.ctx(), eggshell_ui::Problem::DuplicateKey);
    assert!(
        report.message.contains(r#"/"app"/"twice""#),
        "{}",
        report.message
    );
    let ids = ids.take();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1], "the repeat keeps a state of its own");
}
