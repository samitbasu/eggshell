//! Finger-sized drag targets: a control that is thinner than a fingertip
//! takes the drag of a touch that lands near it, from what would only
//! scroll or block, as a touch screen's own drag handles do.

use egui::response::Flags;
use egui::{Context, Id, Pos2, Rect, Response, Ui, Vec2};

/// The least a finger-sized target measures each way, in points: Apple's
/// 44 pt minimum, a little under Material's 48 dp.
pub(crate) const TARGET: f32 = 44.0;

/// Whether a node's drag reaches past its hit area for a finger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TouchTarget {
    #[default]
    AsHit,
    /// [`TARGET`] each way at least, centred on the hit area.
    Finger,
}

/// The area a finger's press on the node with hit area `hit`, outset by
/// `outset`, lands in.
pub(crate) fn area(hit: Rect, outset: Vec2) -> Rect {
    let short = (Vec2::splat(TARGET) - hit.size()) / 2.0;
    hit.expand2(outset.max(short).max(Vec2::ZERO))
}

/// This pass's claim on a finger's press, by the target nearest it so far.
#[derive(Clone, Copy)]
struct Claim {
    pass: u64,
    id: Id,
    distance: f32,
}

fn claim_key(ctx: &Context) -> Id {
    crate::key::viewport_id(ctx, "finger-claim")
}

/// Where a finger went down this pass, if one did.
fn pressed_at(ctx: &Context) -> Option<Pos2> {
    ctx.input(|input| {
        let touched = input.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::Touch {
                    phase: egui::TouchPhase::Start,
                    ..
                }
            )
        });
        touched
            .then(|| input.pointer.press_origin())
            .flatten()
            .filter(|_| input.pointer.primary_down())
    })
}

/// Gives the drag of a finger that went down this pass in `area` to the
/// node of `response`, whose hit area `hit` is drawn in `ui`, unless the
/// press is already another control's: `yields` says which widgets only
/// scroll or block, and so give it up. Of targets whose areas overlap, the
/// one whose hit area is nearest the press takes it. The press's click stays
/// with what lies beneath, so a tap still taps it. Marks `response` as the
/// drag's start when it takes it.
pub(crate) fn claim_press(
    ui: &Ui,
    response: &mut Response,
    (hit, area): (Rect, Rect),
    yields: impl Fn(Id) -> bool,
) {
    let (ctx, id) = (ui.ctx(), response.id);
    let Some(at) = pressed_at(ctx).filter(|&at| area.intersect(ui.clip_rect()).contains(at)) else {
        return;
    };
    let pass = ctx.cumulative_pass_nr();
    let distance = hit.distance_to_pos(at);
    let key = claim_key(ctx);
    let earlier = ctx
        .data(|data| data.get_temp::<Claim>(key))
        .filter(|claim| claim.pass == pass);
    let owner = ctx
        .dragged_id()
        .or_else(|| ctx.viewport(|viewport| viewport.hits.drag.map(|hit| hit.id)));
    let free = match (owner, earlier) {
        (Some(owner), _) if owner == id => false,
        (Some(owner), Some(earlier)) if owner == earlier.id => distance < earlier.distance,
        (Some(owner), _) => yields(owner) && same_layer(ctx, owner, ui),
        (None, _) => nothing_above(ctx, ui),
    };
    if free {
        ctx.set_dragged_id(id);
        ctx.data_mut(|data| data.insert_temp(key, Claim { pass, id, distance }));
        // egui made the response before the drag was this node's.
        response.flags |= Flags::DRAGGED | Flags::DRAG_STARTED | Flags::IS_POINTER_BUTTON_DOWN_ON;
        response.interact_pointer_pos_or_nan = ctx
            .input(|input| input.pointer.interact_pos())
            .unwrap_or(at);
    }
}

fn same_layer(ctx: &Context, widget: Id, ui: &Ui) -> bool {
    ctx.read_response(widget)
        .is_some_and(|response| response.layer_id == ui.layer_id())
}

/// Whether nothing under the pointer lies in a layer other than `ui`'s.
fn nothing_above(ctx: &Context, ui: &Ui) -> bool {
    ctx.viewport(|viewport| {
        viewport
            .hits
            .contains_pointer
            .iter()
            .all(|hit| hit.layer_id == ui.layer_id())
    })
}

/// Whether the widget `id` only scrolls what it is drawn over, as the
/// content of a scroll area does: it senses drags and not clicks.
pub(crate) fn only_drags(ctx: &Context, id: Id) -> bool {
    ctx.read_response(id)
        .is_some_and(|response| response.sense.senses_drag() && !response.sense.senses_click())
}
