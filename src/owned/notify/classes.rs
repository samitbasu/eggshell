//! What a notice looks like: its card, its stack and its sentence, from the
//! [`Look`].

use std::sync::Arc;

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
            .gap_px(self.look.stack_gap)
            .sense_hover()
    }

    pub(super) fn card(&self) -> Tw {
        let look = &self.look;
        let card = tw()
            .relative()
            .flex()
            .items_center()
            .gap_px(look.gap)
            .w_px(look.width)
            .p_px(look.padding)
            .border(look.border_width)
            .border_color(look.border)
            .bg(look.fill)
            .text(look.text)
            .rounded_px(f32::from(look.radius))
            .role(look.role.clone());
        match look.shadow {
            Some(shadow) => card.shadow(shadow),
            None => card,
        }
    }

    pub(super) fn sentence(&self) -> Tw {
        tw().flex_1().min_w_0()
    }
}
