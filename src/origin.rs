//! Where the user was working when a command was activated: the node that
//! had focus on the page, kept while an overlay (an open menu) or a press on
//! a menu trigger or command button has taken focus, so a command run from a
//! menu acts on what had focus before the menu took it.

use egui::{Context, Id, Response};

use crate::commands::EditTarget;
use crate::kept::Handle;
use crate::shell::Shell;

/// What had focus where the user was working, read with
/// [`Shell::focus_origin`]: the focused node on the page or, while an
/// overlay (an open menu) or a press on a menu trigger or command button has
/// taken focus, the node that had it before. Once the page lets focus go
/// nowhere (Esc in a field, a press that takes no focus) there is none.
///
/// A command run from a keyboard shortcut, the system menu bar or an
/// in-window menu item reads the same origin, so one resolver in the
/// application can pick the command's target the same way on every path.
/// Compare [`node`](Self::node) with the ids [`Builder::id_of`] or
/// [`child_id`] give for the application's keys.
///
/// [`Builder::id_of`]: crate::Builder::id_of
/// [`child_id`]: crate::child_id
#[derive(Clone, Debug)]
pub struct FocusOrigin {
    widget: Id,
    node: Id,
    /// The nodes around `node`, the nearest first.
    outer: Box<[Id]>,
    path: String,
    kind: Kind,
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Text(EditTarget),
    Other,
}

impl FocusOrigin {
    /// The deepest node holding the focus: the node itself when
    /// it is focused (a button, a list row), or the node a focused widget
    /// is drawn in (a field's text edit).
    pub fn node(&self) -> Id {
        self.node
    }

    /// Whether [`node`](Self::node) is `node`.
    pub fn is(&self, node: Id) -> bool {
        self.node == node
    }

    /// Whether the focus is on `node` or inside it.
    pub fn is_within(&self, node: Id) -> bool {
        self.widget == node || self.node == node || self.outer.contains(&node)
    }

    /// The readable key path of [`node`](Self::node), for logs
    /// and tests; match on ids, not on this text.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Whether a text field had the keyboard.
    pub fn is_text(&self) -> bool {
        matches!(self.kind, Kind::Text(_))
    }

    /// The text field a menu's edit goes to.
    pub(crate) fn edit_target(&self) -> Option<EditTarget> {
        match self.kind {
            Kind::Text(target) => Some(target),
            Kind::Other => None,
        }
    }
}

impl Shell {
    /// What had focus where the user was working: the focused
    /// node on the page, or, while an overlay or a press on a menu trigger or
    /// command button has taken focus, the one that had it before. `None`
    /// once focus leaves the page for nowhere otherwise: after Esc in a
    /// field, or a press on the page that lands on no text field, menu
    /// trigger or command button, such as an unfocusable canvas. A command's
    /// handler reads what it acts on here.
    pub fn focus_origin(&self) -> Option<FocusOrigin> {
        self.kept
            .viewport(self.ctx.viewport_id(), |here| here.origin.origin.clone())
    }
}

/// What a layout keeps of the origin, per viewport.
#[derive(Default)]
pub(crate) struct Origin {
    origin: Option<FocusOrigin>,
    gesture: Gesture,
    /// Whether this pass's press landed on a node that keeps the origin.
    keeper: Keeper,
    was: Was,
    /// The widget a closing overlay gave the focus back to, while it keeps
    /// it: focus there leaves the origin as it was.
    returned: Option<Id>,
}

/// The pointer press still to be settled against the origin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Gesture {
    #[default]
    Settled,
    /// A press on the page that keeps no origin: unless focus lands on a
    /// page widget by the time the pointer is up, the origin is dropped.
    Clearing,
    /// A press on a menu trigger or a command button: focus the press takes
    /// from the page leaves the origin as it was.
    Keeping,
}

/// Where focus was at the end of the last pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Was {
    OnPage,
    #[default]
    Away,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Keeper {
    #[default]
    NotPressed,
    Pressed,
}

/// Where the press of this pass landed, if the pointer went down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PressOn {
    Overlay,
    Page,
}

/// Notes that `response`, a menu trigger's or a command button's, keeps the
/// origin when this pass's press lands on it.
pub(crate) fn keep_on_press(ctx: &Context, kept: &Handle, response: &Response) {
    let pressed = ctx.input(|input| input.pointer.any_pressed());
    if pressed && response.is_pointer_button_down_on() {
        kept.viewport(ctx.viewport_id(), |here| {
            here.origin.keeper = Keeper::Pressed
        });
    }
}

/// Notes that a closing overlay gave the focus back to `widget`.
pub(crate) fn focus_returned(ctx: &Context, kept: &Handle, widget: Id) {
    kept.viewport(ctx.viewport_id(), |here| {
        here.origin.returned = Some(widget)
    });
}

/// What the end of a pass knows of focus and of the layout.
pub(crate) struct Pass<'a> {
    pub(crate) subtrees: &'a [(Id, Box<[Id]>)],
    /// The readable path of a node, by its id.
    pub(crate) path: &'a dyn Fn(Id) -> Option<String>,
    pub(crate) press: Option<PressOn>,
}

/// Brings the origin up to date at the end of a pass: the focused page
/// widget, kept while focus is in an overlay, on the widget a closing
/// overlay gave it back to, or nowhere after leaving an overlay or for a
/// press that keeps the origin; dropped when the page lets focus go
/// nowhere, by a press on the page that keeps no origin once the pointer is
/// up with focus nowhere, or by focus in another layout.
pub(crate) fn note(ctx: &Context, kept: &Handle, pass: &Pass<'_>) {
    let focused = ctx.memory(|memory| memory.focused());
    let down = ctx.input(|input| input.pointer.any_down());
    kept.viewport(ctx.viewport_id(), |here| {
        let keeper = std::mem::take(&mut here.origin.keeper);
        if let Some(press) = pass.press {
            here.origin.gesture = match (press, keeper) {
                (_, Keeper::Pressed) => Gesture::Keeping,
                (PressOn::Page, Keeper::NotPressed) => Gesture::Clearing,
                (PressOn::Overlay, Keeper::NotPressed) => Gesture::Settled,
            };
        }
        let overlays: Vec<Id> = here.stack.ids().collect();
        let origin = &mut here.origin;
        if origin.returned.is_some() && origin.returned != focused {
            origin.returned = None;
        }
        let seat = focused.map(|focused| (focused, Seat::of(focused, pass.subtrees, &overlays)));
        let was = std::mem::replace(
            &mut origin.was,
            match seat {
                Some((_, Seat::Page(_))) => Was::OnPage,
                _ => Was::Away,
            },
        );
        match seat {
            Some((focused, Seat::Page(_)))
                if origin.returned.is_some()
                    && origin
                        .origin
                        .as_ref()
                        .is_none_or(|was| was.widget != focused) =>
            {
                if !down && origin.gesture == Gesture::Clearing {
                    origin.origin = None;
                }
            }
            Some((focused, Seat::Page(chain))) => {
                origin.origin = Some(focus_origin(ctx, focused, chain, origin, pass));
            }
            Some((_, Seat::Overlay)) => return,
            Some((_, Seat::Elsewhere)) => {
                origin.origin = None;
                origin.gesture = Gesture::Settled;
            }
            None => {
                let cleared = !down && origin.gesture == Gesture::Clearing;
                let let_go = was == Was::OnPage && origin.gesture != Gesture::Keeping;
                if cleared || let_go {
                    origin.origin = None;
                }
            }
        }
        if !down {
            origin.gesture = Gesture::Settled;
        }
    });
}

/// Where a focused widget is, among a layout's nodes.
enum Seat {
    /// On the page: the nodes holding it, the deepest first.
    Page(Vec<Id>),
    Overlay,
    /// Not in this layout.
    Elsewhere,
}

impl Seat {
    fn of(focused: Id, subtrees: &[(Id, Box<[Id]>)], overlays: &[Id]) -> Self {
        let chain: Vec<Id> = subtrees
            .iter()
            .filter(|(node, widgets)| *node == focused || widgets.contains(&focused))
            .map(|(node, _)| *node)
            .collect();
        if chain.is_empty() {
            Self::Elsewhere
        } else if chain.iter().any(|node| overlays.contains(node)) {
            Self::Overlay
        } else {
            Self::Page(chain)
        }
    }
}

fn focus_origin(
    ctx: &Context,
    focused: Id,
    chain: Vec<Id>,
    kept: &Origin,
    pass: &Pass<'_>,
) -> FocusOrigin {
    let mut chain = chain.into_iter();
    let node = chain.next().unwrap_or(focused);
    let path = kept
        .origin
        .as_ref()
        .filter(|before| before.node == node)
        .map(|before| before.path.clone())
        .or_else(|| (pass.path)(node))
        .unwrap_or_default();
    let kind = if ctx.text_edit_focused() {
        Kind::Text(EditTarget::of(ctx, focused))
    } else {
        Kind::Other
    };
    FocusOrigin {
        widget: focused,
        node,
        outer: chain.collect(),
        path,
        kind,
    }
}
