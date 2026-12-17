//! How notifications look: the card and the stack.

use crate::contract::{Points, Radius};
use crate::{Distance, TextSpec};
use egui::Color32;
use egui::epaint::Shadow;

/// TODO(prose): how a notice and its stack look, after sonner's toast and
/// the shadcn skin of it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Look {
    /// TODO(prose): the card's fill.
    pub fill: Color32,
    /// TODO(prose): the card's border.
    pub border: Color32,
    /// TODO(prose): the card's text.
    pub text: Color32,
    /// TODO(prose): how thick the border is.
    pub border_width: Points,
    /// TODO(prose): the card's corner radius.
    pub radius: Radius,
    /// TODO(prose): the card's shadow, if it has one.
    pub shadow: Option<Shadow>,
    /// TODO(prose): the text of a notice's sentence.
    pub role: TextSpec,
    /// TODO(prose): the width of a card.
    pub width: Points,
    /// TODO(prose): the padding inside a card.
    pub padding: Points,
    /// TODO(prose): the gap between the parts of a card.
    pub gap: Points,
    /// TODO(prose): the gap between the cards of a stack.
    pub stack_gap: Points,
    /// TODO(prose): how many of the newest notices of a stack show at once.
    pub visible: usize,
    /// TODO(prose): how far a stack sits from the window's edges unless set.
    pub inset: Distance,
}

impl Look {
    /// TODO(prose): the page's popover surface, at sonner's sizes: 356 points
    /// wide, 16 points of padding, 6 between a card's parts, 14 between
    /// cards, 3 on show and 24 points from the window's edges.
    pub(crate) fn from_base(base: &crate::contract::Base<'_>) -> Self {
        let popup = crate::owned::looks::Popover::of_tokens(base.tokens);
        let colors = popup.colors;
        Self {
            fill: colors.fill,
            border: colors.border,
            text: colors.text,
            border_width: Points::new(popup.border_width),
            radius: Radius::Points(popup.radius),
            shadow: Some(popup.shadow),
            role: base.menu.text.clone().unwrap_or_else(|| base.text.clone()),
            width: Points::new(356.0),
            padding: Points::new(16.0),
            gap: Points::new(6.0),
            stack_gap: Points::new(14.0),
            visible: 3,
            inset: Distance::new(24.0),
        }
    }
}
