//! Relations between accessibility nodes: which node controls which, which
//! item a listbox's arrows reached, which label names a control.
//!
//! The platform adapters expect every node a relation names to be in the
//! frame's tree, so relations are gathered during the pass and announced
//! once it has drawn, only between nodes that are there. This module is the
//! one place that writes a relation to a node.

use egui::{Context, Id};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Relation {
    /// `node` controls `target`: the `aria-controls` of the web.
    Controls { node: Id, target: Id },
    /// `target` is the item of `node`'s listbox the keys reached: the
    /// `aria-activedescendant` of the web.
    ActiveDescendant { node: Id, target: Id },
    /// `target` is the visible label that names `node`, in place of the
    /// name `node` gave itself: the `aria-labelledby` of the web.
    LabelledBy { node: Id, target: Id },
    /// `target` is the label of a group whose first control is `node`:
    /// it names `node` unless a [`LabelledBy`](Self::LabelledBy) does.
    LabelledByAround { node: Id, target: Id },
    /// `node` is an option of the choice group `target`: its name begins
    /// with the group's, so a screen reader that lands on it from Tab hears
    /// which field it is part of.
    OptionOf { node: Id, target: Id },
    /// `node` is named as `target` is: by `target` when it has a name of
    /// its own, else by the labels that name `target`. AccessKit reads a
    /// name from a node's labels only, not from its labels' labels: a
    /// combobox's open list named after the combobox, which a form row's
    /// label may name.
    #[cfg(feature = "command")]
    NamedLike { node: Id, target: Id },
}

/// The accessible name of an option of a group named `group`, whose own
/// name is `own`.
pub(crate) fn option_name(group: &str, own: &str) -> String {
    format!("{group}, {own}")
}

/// What on screen names a node: the `aria-labelledby` target a widget
/// declares, by the node it built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NamedBy {
    /// A text node of this id: its text, read as a label.
    Text(Id),
    /// A node announced on its own, such as the tab of a tab panel.
    #[cfg(any(feature = "disclosure", feature = "tabs"))]
    Node(Id),
    /// Whatever names this node, or the widget its draw closure made (a
    /// text field's editor): a combobox, whose list is named after it.
    #[cfg(feature = "command")]
    NameOf(Id),
}

impl NamedBy {
    /// The relation that names `node` by it.
    pub(crate) fn naming(
        self,
        #[cfg_attr(not(feature = "command"), expect(unused_variables))] ctx: &Context,
        node: Id,
    ) -> Relation {
        match self {
            #[cfg(feature = "command")]
            Self::NameOf(target) => Relation::NamedLike {
                node,
                target: crate::draw::drawn_control(ctx, target).unwrap_or(target),
            },
            _ => Relation::LabelledBy {
                node,
                target: self.target(),
            },
        }
    }

    /// The relation that names `node`, the first control of the group it
    /// labels, by it.
    pub(crate) fn naming_control(self, node: Id) -> Relation {
        Relation::LabelledByAround {
            node,
            target: self.target(),
        }
    }

    fn target(self) -> Id {
        match self {
            Self::Text(text) => crate::draw::text_label_id(text),
            #[cfg(any(feature = "disclosure", feature = "tabs"))]
            Self::Node(target) => target,
            #[cfg(feature = "command")]
            Self::NameOf(target) => target,
        }
    }
}

impl Relation {
    fn ends(self) -> (Id, Id) {
        match self {
            Self::Controls { node, target }
            | Self::ActiveDescendant { node, target }
            | Self::LabelledBy { node, target }
            | Self::LabelledByAround { node, target }
            | Self::OptionOf { node, target } => (node, target),
            #[cfg(feature = "command")]
            Self::NamedLike { node, target } => (node, target),
        }
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the one writer of relations, behind the check that both ends are in the tree"
    )]
    fn apply(self, ctx: &Context, written: &[Relation]) {
        let (node, target) = self.ends();
        let write = |f: &dyn Fn(&mut egui::accesskit::Node)| {
            ctx.accesskit_node_builder(node, f);
        };
        let target = target.accesskit_id();
        match self {
            Self::Controls { .. } => write(&|built| built.push_controlled(target)),
            Self::ActiveDescendant { .. } => write(&|built| built.set_active_descendant(target)),
            Self::LabelledBy { .. } => write(&|built| {
                built.clear_label();
                built.push_labelled_by(target);
            }),
            Self::LabelledByAround { .. } => write(&|built| {
                if built.labelled_by().is_empty() {
                    built.clear_label();
                    built.push_labelled_by(target);
                }
            }),
            Self::OptionOf { node, target } => name_option(ctx, node, target, written),
            #[cfg(feature = "command")]
            Self::NamedLike { node, target: of } => name_like(ctx, node, of),
        }
    }

    /// The order in which relations are written: a node's own label before
    /// the label around it, and both before an option reads the names they
    /// give.
    fn stage(self) -> u8 {
        match self {
            Self::Controls { .. } | Self::ActiveDescendant { .. } | Self::LabelledBy { .. } => 0,
            Self::LabelledByAround { .. } => 1,
            Self::OptionOf { .. } => 2,
            #[cfg(feature = "command")]
            Self::NamedLike { .. } => 2,
        }
    }

    fn labels(self) -> Option<(Id, Id)> {
        match self {
            Self::LabelledBy { node, target } | Self::LabelledByAround { node, target } => {
                Some((node, target))
            }
            _ => None,
        }
    }
}

/// The name of `node` as AccessKit reads it: its own label, else the text
/// of the nodes that `written` label it by.
fn name_of(ctx: &Context, node: Id, written: &[Relation]) -> Option<String> {
    let (label, labelled_by) = ctx.accesskit_node_builder(node, |built| {
        (
            built.label().map(str::to_owned),
            built.labelled_by().to_vec(),
        )
    })?;
    if label.is_some() {
        return label;
    }
    let text_of = |target: Id| {
        ctx.accesskit_node_builder(target, |built| {
            if built.role() == egui::Role::Label {
                built.value().map(str::to_owned)
            } else {
                built.label().map(str::to_owned)
            }
        })
        .flatten()
    };
    let parts: Vec<String> = labelled_by
        .iter()
        .filter_map(|&wanted| {
            written
                .iter()
                .filter_map(|relation| relation.labels())
                .find(|&(of, target)| of == node && target.accesskit_id() == wanted)
                .and_then(|(_, target)| text_of(target))
        })
        .collect();
    (!parts.is_empty()).then(|| parts.join(" "))
}

/// Names the option `option` of the group `group` by both their names.
fn name_option(ctx: &Context, option: Id, group: Id, written: &[Relation]) {
    let (Some(group), Some(own)) = (name_of(ctx, group, written), name_of(ctx, option, written))
    else {
        return;
    };
    ctx.accesskit_node_builder(option, |built| {
        built.set_label(option_name(&group, &own));
    });
}

/// Names `node` by `of` when `of` has a name of its own, else by the
/// labels that name `of`, once they are written.
#[cfg(feature = "command")]
#[expect(
    clippy::disallowed_methods,
    reason = "part of the one writer of relations, behind the check that both ends are in the tree"
)]
fn name_like(ctx: &Context, node: Id, of: Id) {
    let Some(labels) = ctx.accesskit_node_builder(of, |built| match built.label() {
        Some(_) => vec![of.accesskit_id()],
        None => built.labelled_by().to_vec(),
    }) else {
        return;
    };
    if labels.is_empty() {
        return;
    }
    ctx.accesskit_node_builder(node, |built| {
        built.clear_label();
        for label in labels {
            built.push_labelled_by(label);
        }
    });
}

/// Runs `f` on the relations noted in the viewport's collection: `None`
/// when no collection is open.
fn with_noted<R>(ctx: &Context, f: impl FnOnce(&mut Option<Vec<Relation>>) -> R) -> R {
    let key = crate::key::viewport_id(ctx, "relations");
    ctx.data_mut(|data| f(data.get_temp_mut_or_default(key)))
}

/// The relations noted while it lives, for [`Collecting::announce`].
/// Collections nest: a layout drawn from a draw closure of another collects
/// its own, and the outer one's resume when it ends.
pub(crate) struct Collecting {
    ctx: Context,
    outer: Option<Vec<Relation>>,
}

impl Collecting {
    pub(crate) fn enter(ctx: &Context) -> Self {
        let outer = with_noted(ctx, |noted| noted.replace(Vec::new()));
        Self {
            ctx: ctx.clone(),
            outer,
        }
    }

    /// Announces the relations noted since the collection began, and `more`,
    /// each whose two nodes are in this pass's accessibility tree, and drops
    /// the others.
    pub(crate) fn announce(self, more: impl IntoIterator<Item = Relation>) {
        let ctx = &self.ctx;
        let noted = with_noted(ctx, |noted| noted.take().unwrap_or_default());
        let mut relations: Vec<Relation> = noted
            .into_iter()
            .chain(more)
            .filter(|relation| {
                let (node, target) = relation.ends();
                ctx.has_accesskit_node(node) && ctx.has_accesskit_node(target)
            })
            .collect();
        relations.sort_by_key(|relation| relation.stage());
        for &relation in &relations {
            relation.apply(ctx, &relations);
        }
    }
}

impl Drop for Collecting {
    fn drop(&mut self) {
        let outer = self.outer.take();
        with_noted(&self.ctx, |noted| *noted = outer);
    }
}

/// Notes `relation` for the collection the pass is drawing in, to announce
/// once the pass has drawn. Outside of one it is dropped.
pub(crate) fn note(ctx: &Context, relation: Relation) {
    with_noted(ctx, |noted| {
        if let Some(noted) = noted {
            noted.push(relation);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::accesskit::{NodeId, TreeUpdate};
    use egui::{Rect, Sense, pos2, vec2};

    fn id(name: &str) -> Id {
        Id::NULL.with(name)
    }

    /// The tree of a pass that notes `relations` and then builds a widget,
    /// named after it, for each of `built`.
    fn tree(built: &[&str], relations: &[Relation]) -> TreeUpdate {
        let ctx = Context::default();
        ctx.enable_accesskit();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let collecting = Collecting::enter(ui.ctx());
            for &relation in relations {
                note(ui.ctx(), relation);
            }
            for (at, name) in built.iter().enumerate() {
                let rect = Rect::from_min_size(pos2(0.0, at as f32 * 20.0), vec2(20.0, 20.0));
                ui.interact(rect, id(name), Sense::click())
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, *name));
            }
            collecting.announce([]);
        });
        output.textures_delta.clear();
        output
            .platform_output
            .accesskit_update
            .expect("accesskit is on")
    }

    fn node(tree: &TreeUpdate, name: &str) -> Option<egui::accesskit::Node> {
        let wanted = id(name).accesskit_id();
        tree.nodes
            .iter()
            .find(|(at, _)| *at == wanted)
            .map(|(_, node)| node.clone())
    }

    /// Each kind of relation, from "field" to "target".
    fn every_kind() -> [Relation; 4] {
        let (node, target) = (id("field"), id("target"));
        [
            Relation::Controls { node, target },
            Relation::ActiveDescendant { node, target },
            Relation::LabelledBy { node, target },
            Relation::LabelledByAround { node, target },
        ]
    }

    /// The ids `relation`'s kind names on `field`.
    fn named(field: &egui::accesskit::Node, relation: Relation) -> Vec<NodeId> {
        match relation {
            Relation::Controls { .. } => field.controls().to_vec(),
            Relation::ActiveDescendant { .. } => field.active_descendant().into_iter().collect(),
            Relation::LabelledBy { .. } | Relation::LabelledByAround { .. } => {
                field.labelled_by().to_vec()
            }
            Relation::OptionOf { .. } => Vec::new(),
            #[cfg(feature = "command")]
            Relation::NamedLike { .. } => field.labelled_by().to_vec(),
        }
    }

    /// Every id any node of `tree` names in a relation.
    fn every_named(tree: &TreeUpdate) -> Vec<NodeId> {
        tree.nodes
            .iter()
            .flat_map(|(_, node)| {
                every_kind()
                    .into_iter()
                    .flat_map(move |relation| named(node, relation))
            })
            .collect()
    }

    #[test]
    fn each_relation_between_built_nodes_is_announced() {
        for relation in every_kind() {
            let tree = tree(&["field", "target"], &[relation]);
            let field = node(&tree, "field").expect("precondition: the field is in the tree");
            assert!(
                node(&tree, "target").is_some(),
                "precondition: {relation:?}"
            );
            assert_eq!(named(&field, relation), [id("target").accesskit_id()]);
        }
    }

    #[test]
    fn each_relation_to_a_node_not_built_is_dropped() {
        for relation in every_kind() {
            let tree = tree(&["field"], &[relation]);
            let field = node(&tree, "field").expect("precondition: the field is in the tree");
            assert!(
                node(&tree, "target").is_none(),
                "precondition: {relation:?}"
            );
            assert!(named(&field, relation).is_empty(), "{relation:?}");
            assert!(every_named(&tree).is_empty(), "{relation:?}");
        }
    }

    #[test]
    fn each_relation_from_a_node_not_built_adds_no_node() {
        for relation in every_kind() {
            let tree = tree(&["target"], &[relation]);
            assert!(
                node(&tree, "target").is_some(),
                "precondition: {relation:?}"
            );
            assert!(node(&tree, "field").is_none(), "{relation:?}");
            assert!(every_named(&tree).is_empty(), "{relation:?}");
        }
    }

    #[test]
    fn a_label_replaces_the_name_the_control_gave_itself() {
        let unlabelled = tree(&["field", "target"], &[]);
        let field = node(&unlabelled, "field").expect("precondition: the field is in the tree");
        assert_eq!(
            field.label(),
            Some("field"),
            "precondition: the field names itself"
        );
        let tree = tree(
            &["field", "target"],
            &[Relation::LabelledBy {
                node: id("field"),
                target: id("target"),
            }],
        );
        let field = node(&tree, "field").expect("precondition: the field is in the tree");
        assert_eq!(field.label(), None);
    }

    #[test]
    fn a_label_of_its_own_wins_over_the_label_around_noted_before_it() {
        let field = id("field");
        let tree = tree(
            &["field", "own", "around"],
            &[
                Relation::LabelledByAround {
                    node: field,
                    target: id("around"),
                },
                Relation::LabelledBy {
                    node: field,
                    target: id("own"),
                },
            ],
        );
        let field = node(&tree, "field").expect("precondition: the field is in the tree");
        assert_eq!(field.labelled_by(), [id("own").accesskit_id()]);
    }

    #[test]
    fn an_option_is_named_by_its_group_then_itself_once_the_group_is_named() {
        let option = |group: &str| Relation::OptionOf {
            node: id("option"),
            target: id(group),
        };
        let tree = tree(
            &["option", "group", "title"],
            &[
                option("group"),
                Relation::LabelledBy {
                    node: id("group"),
                    target: id("title"),
                },
            ],
        );
        let option = node(&tree, "option").expect("precondition: the option is in the tree");
        assert_eq!(option.label(), Some("title, option"));
    }

    #[test]
    fn a_nested_collection_keeps_the_outer_ones_relations() {
        let ctx = Context::default();
        ctx.enable_accesskit();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let outer = Collecting::enter(ui.ctx());
            note(
                ui.ctx(),
                Relation::Controls {
                    node: id("field"),
                    target: id("target"),
                },
            );
            Collecting::enter(ui.ctx()).announce([]);
            for (at, name) in ["field", "target"].into_iter().enumerate() {
                let rect = Rect::from_min_size(pos2(0.0, at as f32 * 20.0), vec2(20.0, 20.0));
                ui.interact(rect, id(name), Sense::click());
            }
            outer.announce([]);
        });
        output.textures_delta.clear();
        let tree = output
            .platform_output
            .accesskit_update
            .expect("accesskit is on");
        let field = node(&tree, "field").expect("precondition: the field is in the tree");
        assert_eq!(field.controls(), [id("target").accesskit_id()]);
    }

    #[test]
    fn a_relation_noted_outside_a_collection_is_dropped() {
        let ctx = Context::default();
        let relation = Relation::Controls {
            node: id("field"),
            target: id("target"),
        };
        note(&ctx, relation);
        assert_eq!(with_noted(&ctx, |noted| noted.clone()), None);
    }
}
