//! shadcn's styles: parameter sets that differ in a handful of values.

use crate::Weight;
use crate::contract::{Padding, Points, Radius, RadiusScale, TextStep, Units};

use super::Tokens;

pub use crate::sheets::ShadcnStyle;

fn padding(x: f32, y: f32) -> Padding<Units> {
    Padding::new(Units::new(x), Units::new(y))
}

impl ShadcnStyle {
    /// Sets the style-dependent fields of `tokens`; the colours are untouched.
    pub(crate) fn shape(self, tokens: &mut Tokens) {
        let t = tokens;
        t.shadcn_style = self;
        match self {
            #[cfg(feature = "style-vega")]
            Self::Vega => {
                t.radius = RadiusScale::new(10.0);
                t.control_text = TextStep::Sm;
                t.control_units = Units::new(9.0);
                t.button_padding = padding(4.0, 2.0);
                t.input_padding = padding(2.5, 1.0);
                t.own_input_padding_x = Units::new(3.0);
                t.control_gap = Units::new(2.0);
                t.icon_size = Units::new(4.0);
                t.toggle_padding_x = Units::new(2.0);
                t.ring_width = Points::new(3.0);
                t.checkbox_radius = Radius::Points(4);
                t.slider_track = Units::new(1.5);
                t.slider_thumb = Units::new(4.0);
                t.slider_radius = Radius::Full;
                t.slider_halo = Points::new(4.0);
                t.list_padding = Points::new(3.0);
                t.cell_padding = padding(2.0, 1.0);
                t.popup_padding = Units::new(1.0);
                t.item_padding = padding(2.0, 1.5);
                t.elevation = Elevation::Raised;
                t.control_weight = Weight::Medium;
                t.label_weight = Weight::Medium;
                t.control_radius = ControlRadius::Md;
            }
            // `style-nova.css`: the button 150-206, the input 678, the
            // checkbox 284, the dropdown menu 538-546, the label 790, the
            // slider 1233-1241, the tabs 1321-1325 and the toggle 1343-1359.
            // The button's `py` is not written: 1.5 centres `text-sm` in `h-8`.
            #[cfg(feature = "style-nova")]
            Self::Nova => {
                t.radius = RadiusScale::new(10.0);
                t.control_text = TextStep::Sm;
                t.control_units = Units::new(8.0);
                t.button_padding = padding(2.5, 1.5);
                t.input_padding = padding(2.5, 1.0);
                t.own_input_padding_x = Units::new(2.5);
                t.control_gap = Units::new(1.5);
                t.icon_size = Units::new(4.0);
                t.toggle_padding_x = Units::new(2.5);
                t.ring_width = Points::new(3.0);
                t.checkbox_radius = Radius::Points(4);
                t.slider_track = Units::new(1.0);
                t.slider_thumb = Units::new(3.0);
                t.slider_radius = Radius::Full;
                t.slider_halo = Points::new(3.0);
                t.list_padding = Points::new(3.0);
                t.cell_padding = padding(1.5, 0.5);
                t.popup_padding = Units::new(1.0);
                t.item_padding = padding(1.5, 1.0);
                t.elevation = Elevation::Flat;
                t.control_weight = Weight::Medium;
                t.label_weight = Weight::Medium;
                t.control_radius = ControlRadius::Lg;
            }
            // `style-maia.css`: the button 150-206, the checkbox 284, the
            // dropdown menu 539-547, the input 679, the label 791, the slider
            // 1234-1242, the tabs 1322-1326 and the toggle 1340-1356. The
            // button's `py` is not written: 2 centres `text-sm` in `h-9`.
            #[cfg(feature = "style-maia")]
            Self::Maia => {
                t.radius = RadiusScale::new(10.0);
                t.control_text = TextStep::Sm;
                t.control_units = Units::new(9.0);
                t.button_padding = padding(3.0, 2.0);
                t.input_padding = padding(3.0, 1.0);
                t.own_input_padding_x = Units::new(3.0);
                t.control_gap = Units::new(1.5);
                t.icon_size = Units::new(4.0);
                t.toggle_padding_x = Units::new(3.0);
                t.ring_width = Points::new(3.0);
                t.checkbox_radius = Radius::Points(6);
                t.slider_track = Units::new(3.0);
                t.slider_thumb = Units::new(4.0);
                t.slider_radius = Radius::Full;
                t.slider_halo = Points::new(4.0);
                t.list_padding = Points::new(3.0);
                t.cell_padding = padding(2.0, 1.0);
                t.popup_padding = Units::new(1.0);
                t.item_padding = padding(3.0, 2.0);
                t.elevation = Elevation::Flat;
                t.control_weight = Weight::Medium;
                t.label_weight = Weight::Medium;
                t.control_radius = ControlRadius::Xl4;
            }
            #[cfg(feature = "style-lyra")]
            Self::Lyra => {
                t.radius = RadiusScale::new(10.0);
                t.part_corners = PartCorners::Square;
                t.control_text = TextStep::Xs;
                t.control_units = Units::new(8.0);
                t.button_padding = padding(2.5, 1.5);
                t.input_padding = padding(2.5, 1.0);
                t.own_input_padding_x = Units::new(2.5);
                t.control_gap = Units::new(1.5);
                t.icon_size = Units::new(3.5);
                t.toggle_padding_x = Units::new(2.5);
                t.ring_width = Points::new(1.0);
                t.checkbox_radius = Radius::Points(0);
                t.slider_track = Units::new(1.0);
                t.slider_thumb = Units::new(3.0);
                t.slider_radius = Radius::Points(0);
                t.slider_halo = Points::new(1.0);
                t.list_padding = Points::new(3.0);
                t.cell_padding = padding(1.5, 0.5);
                t.popup_padding = Units::new(1.0);
                t.item_padding = padding(2.0, 2.0);
                t.elevation = Elevation::Flat;
                t.control_weight = Weight::Medium;
                t.label_weight = Weight::Normal;
                t.control_radius = ControlRadius::Md;
            }
            // `style-mira.css`: the button 150-206, the checkbox 284, the
            // dropdown menu 538-546, the input 678, the label 790, the slider
            // 1235-1243, the tabs 1323-1327 and the toggle 1341-1357. The
            // button's `py` is not written: 1.5 centres `text-xs` in `h-7`.
            #[cfg(feature = "style-mira")]
            Self::Mira => {
                t.radius = RadiusScale::new(10.0);
                t.control_text = TextStep::Xs;
                t.control_units = Units::new(7.0);
                t.button_padding = padding(2.0, 1.5);
                t.input_padding = padding(2.0, 0.5);
                t.own_input_padding_x = Units::new(2.0);
                t.control_gap = Units::new(1.0);
                t.icon_size = Units::new(3.5);
                t.toggle_padding_x = Units::new(2.0);
                t.ring_width = Points::new(2.0);
                t.checkbox_radius = Radius::Points(4);
                t.slider_track = Units::new(1.0);
                t.slider_thumb = Units::new(3.0);
                t.slider_radius = Radius::Points(t.radius_md());
                t.slider_halo = Points::new(2.0);
                t.list_padding = Points::new(3.0);
                t.cell_padding = padding(1.5, 0.5);
                t.popup_padding = Units::new(1.0);
                t.item_padding = padding(2.0, 1.0);
                t.elevation = Elevation::Flat;
                t.control_weight = Weight::Medium;
                t.label_weight = Weight::Medium;
                t.control_radius = ControlRadius::Md;
            }
            // `style-luma.css`: the slider 8-16, the checkbox 59, the button
            // 72-112, the input 154, the tabs 426-430, the dropdown menu
            // 790-798, the label 925 and the toggle 1323-1339. The button's
            // `py` is not written: 2 centres `text-sm` in `h-9`.
            #[cfg(feature = "style-luma")]
            Self::Luma => {
                t.radius = RadiusScale::new(10.0);
                t.control_text = TextStep::Sm;
                t.control_units = Units::new(9.0);
                t.button_padding = padding(3.0, 2.0);
                t.input_padding = padding(3.0, 1.0);
                t.own_input_padding_x = Units::new(3.0);
                t.control_gap = Units::new(1.5);
                t.icon_size = Units::new(4.0);
                t.toggle_padding_x = Units::new(3.0);
                t.ring_width = Points::new(3.0);
                t.checkbox_radius = Radius::Points(5);
                t.slider_track = Units::new(2.0);
                t.slider_thumb = Units::new(4.0);
                t.slider_radius = Radius::Full;
                t.slider_halo = Points::new(4.0);
                t.list_padding = Points::new(4.0);
                t.cell_padding = padding(3.0, 1.0);
                t.popup_padding = Units::new(1.5);
                t.item_padding = padding(3.0, 2.0);
                t.elevation = Elevation::Flat;
                t.control_weight = Weight::Medium;
                t.label_weight = Weight::Medium;
                t.control_radius = ControlRadius::Xl4;
            }
            // `style-sera.css`: the button 146-182, the checkbox 275, the
            // dropdown menu 529-537, the input 669, the label 781, the slider
            // 1224-1232, the tabs 1312-1316 and the toggle 1330-1346. Every
            // part is `rounded-none`. The button's `py` is not written: 3
            // centres `text-xs` in `h-10`.
            #[cfg(feature = "style-sera")]
            Self::Sera => {
                t.radius = RadiusScale::new(10.0);
                t.part_corners = PartCorners::Square;
                t.control_text = TextStep::Xs;
                t.control_units = Units::new(10.0);
                t.button_padding = padding(6.0, 3.0);
                t.input_padding = padding(0.0, 1.0);
                t.own_input_padding_x = Units::new(0.0);
                t.control_gap = Units::new(1.5);
                t.icon_size = Units::new(3.5);
                t.toggle_padding_x = Units::new(6.0);
                t.ring_width = Points::new(2.0);
                t.checkbox_radius = Radius::Points(0);
                t.slider_track = Units::new(0.5);
                t.slider_thumb = Units::new(3.0);
                t.slider_radius = Radius::Points(0);
                t.slider_halo = Points::new(2.0);
                t.list_padding = Points::new(4.0);
                t.cell_padding = padding(4.0, 1.5);
                t.popup_padding = Units::new(1.5);
                t.item_padding = padding(3.0, 2.0);
                t.elevation = Elevation::Flat;
                t.control_weight = Weight::SemiBold;
                t.label_weight = Weight::Normal;
                t.control_radius = ControlRadius::Md;
            }
            // `style-rhea.css`: the slider 8-16, the checkbox 59, the button
            // 72-112, the input 154, the tabs 426-430, the dropdown menu
            // 790-798, the label 925 and the toggle 1323-1339. The button's
            // `py` is not written: 1.5 centres `text-sm` in `h-8`.
            #[cfg(feature = "style-rhea")]
            Self::Rhea => {
                t.radius = RadiusScale::new(10.0);
                t.control_text = TextStep::Sm;
                t.control_units = Units::new(8.0);
                t.button_padding = padding(3.0, 1.5);
                t.input_padding = padding(2.5, 1.0);
                t.own_input_padding_x = Units::new(2.5);
                t.control_gap = Units::new(1.5);
                t.icon_size = Units::new(4.0);
                t.toggle_padding_x = Units::new(2.5);
                t.ring_width = Points::new(3.0);
                t.checkbox_radius = Radius::Points(5);
                t.slider_track = Units::new(1.0);
                t.slider_thumb = Units::new(4.0);
                t.slider_radius = Radius::Full;
                t.slider_halo = Points::new(4.0);
                t.list_padding = Points::new(3.0);
                t.cell_padding = padding(1.5, 0.5);
                t.popup_padding = Units::new(1.0);
                t.item_padding = padding(2.0, 1.5);
                t.elevation = Elevation::Flat;
                t.control_weight = Weight::Medium;
                t.label_weight = Weight::Medium;
                t.control_radius = ControlRadius::Xl2;
            }
        }
    }
}

/// Whether controls carry `shadow-xs` and `shadow-sm`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Elevation {
    /// Outline buttons, boxes and the slider thumb are shadowed.
    Raised,
    /// They are not.
    Flat,
}

impl Elevation {
    /// TODO(prose): `shadow` on a raised control, or none on a flat one.
    pub(crate) fn shadow(self, shadow: egui::Shadow) -> Option<egui::Shadow> {
        match self {
            Self::Raised => Some(shadow),
            Self::Flat => None,
        }
    }
}

/// How a style rounds its own parts: its components and eggshell's
/// controls and surfaces drawn after them. Content rounded with `rounded-md`
/// and the other steps follows [`Tokens::radius`] in every style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PartCorners {
    /// At the steps of [`Tokens::radius`].
    Scaled,
    /// Square: every part is `rounded-none`, as in Lyra and Sera. A
    /// `rounded-full` part stays round.
    Square,
}

/// The step of the radius scale a button, toggle, input or select of the
/// default size is rounded at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ControlRadius {
    /// `rounded-md`.
    Md,
    /// `rounded-lg`; the smaller sizes are capped at `rounded-md`
    /// (`min(var(--radius-md),…)`).
    Lg,
    /// `rounded-2xl`, at every size: the smaller sizes have no cap.
    Xl2,
    /// `rounded-4xl`, at every size: the smaller sizes have no cap.
    Xl4,
}
