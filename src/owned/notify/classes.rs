//! What a notice looks like: its card, its stack and its sentence, from the
//! [`Look`].

use std::sync::Arc;

use crate::rule::RuleTw;
use crate::{Tw, tw};

use super::Look;

pub(super) struct Classes {
    pub(super) look: Arc<Look>,
}

impl Classes {
    pub(super) fn new(look: Arc<Look>) -> Self {
        Self { look }
    }

    pub(super) fn stack(&self) -> Tw {
        tw().flex()
            .flex_col()
            .gap_px(self.look.stack_gap.into())
            .sense_hover()
    }

    pub(super) fn sentence(&self) -> Tw {
        tw().flex_1().min_w_0()
    }
}

/// A notice's card, from `look`.
pub(super) fn card(t: RuleTw, look: &Look) -> RuleTw {
    let card = t
        .relative()
        .flex()
        .items_center()
        .gap_px(f32::from(look.gap))
        .w_px(f32::from(look.width))
        .p_px(f32::from(look.padding))
        .border(f32::from(look.border_width))
        .border_color(look.border)
        .bg(look.fill)
        .text_color(look.text)
        .rounded_px(f32::from(look.radius.corner()))
        .role(look.role.clone());
    match look.shadow {
        Some(shadow) => card.shadow(shadow),
        None => card,
    }
}
