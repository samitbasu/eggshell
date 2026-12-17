//! The shadcn styles as parameter sets: Vega is today's look, Nova, Maia,
//! Lyra, Mira, Luma, Sera and Rhea are `style-nova.css`, `style-maia.css`,
//! `style-lyra.css`, `style-mira.css`, `style-luma.css`, `style-sera.css` and
//! `style-rhea.css`,
//! and all fill the same contract.

use eggshell_ui::Tw;
use eggshell_ui::contract::{
    Look, Padding, Points, Radius, Size, TextScale, TextSize, TextStep, Units, Variant,
};
use eggshell_ui::owned::button::variant;
use eggshell_ui::owned::{button, input, slider};
use eggshell_ui::sheet::Key;
use eggshell_ui::theme::{Palette, PartCorners, Shadcn, ShadcnStyle, ThemeColor};
use egui::{Color32, Theme, vec2};

fn padding(x: f32, y: f32) -> Padding<Units> {
    Padding::new(Units::new(x), Units::new(y))
}

fn look_of(theme: Theme, shadcn: ShadcnStyle) -> Look {
    Shadcn::new(shadcn).build(theme)
}

/// The classes `look`'s sheet gives a button of `variant` and `size`.
fn button(look: &Look, variant: Variant, size: Size) -> Tw {
    look.sheet.resolve(
        button::Part::Root,
        &[Key::Variant(variant), Key::Size(size)],
        &look.tokens,
    )
}

/// A button's height and corner radius.
fn box_of(look: &Look, size: Size) -> (Option<f32>, u8) {
    let classes = button(look, Variant::DEFAULT, size);
    (
        classes
            .taffy_style_at(look.tokens.spacing)
            .size
            .height
            .into_option(),
        classes.paint_classes().radius.nw,
    )
}

/// The corner radius the sheet gives a default toggle of `size`.
fn toggle_radius(look: &Look, size: Size) -> u8 {
    look.sheet
        .resolve(
            eggshell_ui::owned::toggle::Part::Root,
            &[Key::Variant(Variant::DEFAULT), Key::Size(size)],
            &look.tokens,
        )
        .paint_classes()
        .radius
        .nw
}

/// The height, padding and radius the sheet gives a text field of `size`.
fn field_of(look: &Look, size: Size) -> (f32, egui::Vec2, u8) {
    let classes = look
        .sheet
        .resolve(input::Part::Root, &[Key::Size(size)], &look.tokens);
    let layout = classes.taffy_style_at(look.tokens.spacing);
    (
        layout.size.height.into_raw().value(),
        vec2(
            layout.padding.left.into_raw().value(),
            layout.padding.top.into_raw().value(),
        ),
        classes.paint_classes().radius.nw,
    )
}

#[test]
fn vega_is_the_default_and_the_tokens_of_before() {
    assert_eq!(ShadcnStyle::Vega, ShadcnStyle::Vega);
    let t = Shadcn::new(ShadcnStyle::Vega).tokens(egui::Theme::Light);
    assert_eq!(t.shadcn_style, ShadcnStyle::Vega);
    assert_eq!((t.radius.lg(), t.control_height()), (10.0, 36.0));
    assert_eq!(t.control_text, TextStep::Sm, "text-sm");
    assert_eq!(
        t.points_vec(t.input_padding),
        vec2(10.0, 4.0),
        "px-2.5 py-1, style-vega.css:678"
    );
    assert_eq!(t.ring_width, Points::new(3.0));
}

#[test]
fn lyra_values_are_style_lyra_css() {
    for theme in [Theme::Light, Theme::Dark] {
        let t = Shadcn::new(ShadcnStyle::Lyra).tokens(theme);
        assert_eq!(t.radius_md(), Radius::Points(0), "rounded-none");
        assert_eq!(t.radius_sm(), Radius::Points(0));
        assert_eq!(t.part_corners, PartCorners::Square);
        assert_eq!(
            t.radius.md(),
            8.0,
            "an app's rounded-md, at the preset's --radius"
        );
        assert_eq!(t.control_text, TextStep::Xs, "text-xs");
        assert_eq!(t.control_height(), 32.0, "h-8");
        assert_eq!(t.button_padding.x, Units::new(2.5), "px-2.5");
        assert_eq!(t.control_gap, Units::new(1.5), "gap-1.5");
        assert_eq!(t.ring_width, Points::new(1.0), "ring-1");
        assert_eq!(
            (t.slider_track, t.slider_thumb),
            (Units::new(1.0), Units::new(3.0)),
            "h-1, size-3"
        );

        let look = look_of(theme, ShadcnStyle::Lyra);
        assert_eq!(
            box_of(&look, Size::DEFAULT),
            (Some(32.0), 0),
            "h-8 rounded-none"
        );
        assert_eq!(look.tokens.focus().width, Points::new(1.0));
        assert_eq!(look.text.size, 12.0);
        assert_eq!(look.tokens.checkbox_radius, Radius::Points(0));
        assert_eq!(
            look.slider.sizes.get(Size::DEFAULT).radius,
            Radius::Points(0)
        );
        assert_eq!(
            field_of(&look, Size::DEFAULT),
            (32.0, vec2(10.0, 4.0), 0),
            "h-8 px-2.5 py-1 rounded-none"
        );
        assert!(
            button(&look, variant::OUTLINE, Size::DEFAULT)
                .paint_classes()
                .shadow
                .is_none(),
            "Lyra's outline has no shadow-xs"
        );
    }
}

#[test]
fn nova_values_are_style_nova_css() {
    for theme in [Theme::Light, Theme::Dark] {
        let t = Shadcn::new(ShadcnStyle::Nova).tokens(theme);
        assert_eq!(t.radius.lg(), 10.0, "--radius");
        assert_eq!(
            t.radius_control(),
            Radius::Points(10),
            "rounded-lg, style-nova.css:150"
        );
        assert_eq!(t.control_text, TextStep::Sm, "text-sm");
        assert_eq!(t.control_height(), 32.0, "h-8, style-nova.css:186");
        assert_eq!(t.button_padding.x, Units::new(2.5), "px-2.5");
        assert_eq!(t.control_gap, Units::new(1.5), "gap-1.5");
        assert_eq!(t.ring_width, Points::new(3.0), "ring-3");
        assert_eq!(
            (t.slider_track, t.slider_thumb),
            (Units::new(1.0), Units::new(3.0)),
            "h-1, size-3, style-nova.css:1233-1241"
        );
        assert_eq!(
            t.item_padding,
            padding(1.5, 1.0),
            "px-1.5 py-1, style-nova.css:546"
        );
        assert_eq!(
            t.cell_padding,
            padding(1.5, 0.5),
            "px-1.5 py-0.5, style-nova.css:1325"
        );

        let look = look_of(theme, ShadcnStyle::Nova);
        assert_eq!(
            box_of(&look, Size::DEFAULT),
            (Some(32.0), 10),
            "h-8 rounded-lg"
        );
        assert_eq!(look.tokens.focus().width, Points::new(3.0));
        assert_eq!(look.text.size, 14.0);
        assert_eq!(
            look.tokens.checkbox_radius,
            Radius::Points(4),
            "rounded-[4px]"
        );
        assert_eq!(look.slider.sizes.get(Size::DEFAULT).radius, Radius::Full);
        assert_eq!(
            field_of(&look, Size::DEFAULT),
            (32.0, vec2(10.0, 4.0), 10),
            "h-8 px-2.5 py-1 rounded-lg"
        );
        assert_eq!(
            toggle_radius(&look, Size::DEFAULT),
            10,
            "rounded-lg, style-nova.css:1343"
        );
        assert_eq!(
            toggle_radius(&look, eggshell_ui::theme::size::SM),
            8,
            "rounded-[min(var(--radius-md),12px)], style-nova.css:1363"
        );
        assert!(
            button(&look, variant::OUTLINE, Size::DEFAULT)
                .paint_classes()
                .shadow
                .is_none(),
            "Nova's outline has no shadow-xs"
        );
        let page = eggshell_ui::TextStyle::new(look.tokens.text_role(), egui::Color32::BLACK);
        let small = button(&look, Variant::DEFAULT, eggshell_ui::theme::size::SM)
            .text_classes()
            .over(&page, &look.tokens.text)
            .spec;
        assert_eq!(
            (small.size, small.line_height),
            (12.8, 12.8 * 20.0 / 14.0),
            "text-[0.8rem] on text-sm's leading, style-nova.css:182"
        );
    }
}

#[test]
fn maia_values_are_style_maia_css() {
    for theme in [Theme::Light, Theme::Dark] {
        let t = Shadcn::new(ShadcnStyle::Maia).tokens(theme);
        assert_eq!(t.radius.lg(), 10.0, "--radius");
        assert_eq!(
            t.radius_control(),
            Radius::Points(26),
            "rounded-4xl, style-maia.css:150"
        );
        assert_eq!(
            t.radius_control_small(),
            Radius::Points(26),
            "no cap, style-maia.css:178-182"
        );
        assert_eq!(t.control_text, TextStep::Sm, "text-sm");
        assert_eq!(t.control_height(), 36.0, "h-9, style-maia.css:186");
        assert_eq!(
            t.button_padding.x,
            Units::new(3.0),
            "px-3, style-maia.css:186"
        );
        assert_eq!(t.control_gap, Units::new(1.5), "gap-1.5");
        assert_eq!(t.ring_width, Points::new(3.0), "ring-[3px]");
        assert_eq!(
            (t.slider_track, t.slider_thumb, t.slider_halo),
            (Units::new(3.0), Units::new(4.0), Points::new(4.0)),
            "h-3, size-4, ring-4, style-maia.css:1234-1242"
        );
        assert_eq!(
            t.item_padding,
            padding(3.0, 2.0),
            "px-3 py-2, style-maia.css:547"
        );
        assert_eq!(
            t.cell_padding,
            padding(2.0, 1.0),
            "px-2 py-1, style-maia.css:1326"
        );

        let look = look_of(theme, ShadcnStyle::Maia);
        assert_eq!(
            box_of(&look, Size::DEFAULT),
            (Some(36.0), 26),
            "h-9 rounded-4xl"
        );
        assert_eq!(
            box_of(&look, eggshell_ui::theme::size::SM),
            (Some(32.0), 26),
            "h-8, the base's rounded-4xl"
        );
        assert_eq!(look.tokens.focus().width, Points::new(3.0));
        assert_eq!(look.text.size, 14.0);
        assert_eq!(
            look.tokens.checkbox_radius,
            Radius::Points(6),
            "rounded-[6px]"
        );
        assert_eq!(look.slider.sizes.get(Size::DEFAULT).radius, Radius::Full);
        assert_eq!(
            field_of(&look, Size::DEFAULT),
            (36.0, vec2(12.0, 4.0), 26),
            "h-9 px-3 py-1 rounded-4xl"
        );
        assert_eq!(
            toggle_radius(&look, Size::DEFAULT),
            26,
            "rounded-4xl, style-maia.css:1340"
        );
        assert_eq!(
            toggle_radius(&look, eggshell_ui::theme::size::SM),
            26,
            "rounded-4xl, style-maia.css:1340"
        );
        assert!(
            button(&look, variant::OUTLINE, Size::DEFAULT)
                .paint_classes()
                .shadow
                .is_none(),
            "Maia's outline has no shadow-xs"
        );
    }
}

#[test]
fn mira_values_are_style_mira_css() {
    for theme in [Theme::Light, Theme::Dark] {
        let t = Shadcn::new(ShadcnStyle::Mira).tokens(theme);
        assert_eq!(t.radius.lg(), 10.0, "--radius");
        assert_eq!(
            t.radius_control(),
            Radius::Points(8),
            "rounded-md, style-mira.css:150"
        );
        assert_eq!(
            t.radius_control_small(),
            Radius::Points(8),
            "style-mira.css:182"
        );
        assert_eq!(t.control_text, TextStep::Xs, "text-xs/relaxed");
        assert_eq!(t.control_height(), 28.0, "h-7, style-mira.css:186");
        assert_eq!(
            t.button_padding.x,
            Units::new(2.0),
            "px-2, style-mira.css:186"
        );
        assert_eq!(t.control_gap, Units::new(1.0), "gap-1, style-mira.css:186");
        assert_eq!(t.icon_size, Units::new(3.5), "size-3.5, style-mira.css:186");
        assert_eq!(t.ring_width, Points::new(2.0), "ring-2, style-mira.css:150");
        assert_eq!(
            (t.slider_track, t.slider_thumb, t.slider_halo),
            (Units::new(1.0), Units::new(3.0), Points::new(2.0)),
            "h-1, size-3, ring-2, style-mira.css:1235-1243"
        );
        assert_eq!(
            t.slider_radius,
            Radius::Points(8),
            "rounded-md, style-mira.css:1235-1243"
        );
        assert_eq!(
            t.item_padding,
            padding(2.0, 1.0),
            "px-2 py-1, style-mira.css:546"
        );
        assert_eq!(
            t.cell_padding,
            padding(1.5, 0.5),
            "px-1.5 py-0.5, style-mira.css:1327"
        );

        let look = look_of(theme, ShadcnStyle::Mira);
        assert_eq!(
            box_of(&look, Size::DEFAULT),
            (Some(28.0), 8),
            "h-7 rounded-md"
        );
        assert_eq!(
            box_of(&look, eggshell_ui::theme::size::SM),
            (Some(24.0), 8),
            "h-6, the base's rounded-md"
        );
        assert_eq!(
            box_of(&look, eggshell_ui::theme::size::XS),
            (Some(20.0), 6),
            "h-5 rounded-sm, style-mira.css:178"
        );
        assert_eq!(look.tokens.focus().width, Points::new(2.0));
        assert_eq!(look.text.size, 12.0);
        assert_eq!(
            look.tokens.checkbox_radius,
            Radius::Points(4),
            "rounded-[4px]"
        );
        assert_eq!(
            field_of(&look, Size::DEFAULT),
            (28.0, vec2(8.0, 2.0), 8),
            "h-7 px-2 py-0.5 rounded-md"
        );
        assert_eq!(
            toggle_radius(&look, Size::DEFAULT),
            8,
            "rounded-md, style-mira.css:1341"
        );
        assert!(
            button(&look, variant::OUTLINE, Size::DEFAULT)
                .paint_classes()
                .shadow
                .is_none(),
            "Mira's outline has no shadow-xs"
        );
    }
}

#[test]
fn luma_values_are_style_luma_css() {
    for theme in [Theme::Light, Theme::Dark] {
        let t = Shadcn::new(ShadcnStyle::Luma).tokens(theme);
        assert_eq!(t.radius.lg(), 10.0, "--radius");
        assert_eq!(
            t.radius_control(),
            Radius::Points(26),
            "rounded-4xl, style-luma.css:72"
        );
        assert_eq!(
            t.radius_control_small(),
            Radius::Points(26),
            "no cap, style-luma.css:100-104"
        );
        assert_eq!(t.control_text, TextStep::Sm, "text-sm");
        assert_eq!(t.control_height(), 36.0, "h-9, style-luma.css:108");
        assert_eq!(
            t.button_padding.x,
            Units::new(3.0),
            "px-3, style-luma.css:108"
        );
        assert_eq!(
            t.control_gap,
            Units::new(1.5),
            "gap-1.5, style-luma.css:108"
        );
        assert_eq!(t.ring_width, Points::new(3.0), "ring-3");
        assert_eq!(
            (t.slider_track, t.slider_thumb, t.slider_halo),
            (Units::new(2.0), Units::new(4.0), Points::new(4.0)),
            "h-2, h-4, ring-4, style-luma.css:8-16"
        );
        assert_eq!(t.list_padding, Points::new(4.0), "p-1, style-luma.css:426");
        assert_eq!(
            t.popup_padding,
            Units::new(1.5),
            "p-1.5, style-luma.css:790"
        );
        assert_eq!(
            t.item_padding,
            padding(3.0, 2.0),
            "px-3 py-2, style-luma.css:798"
        );
        assert_eq!(
            t.cell_padding,
            padding(3.0, 1.0),
            "px-3 py-1, style-luma.css:430"
        );

        let look = look_of(theme, ShadcnStyle::Luma);
        assert_eq!(
            box_of(&look, Size::DEFAULT),
            (Some(36.0), 26),
            "h-9 rounded-4xl"
        );
        assert_eq!(
            box_of(&look, eggshell_ui::theme::size::SM),
            (Some(32.0), 26),
            "h-8, the base's rounded-4xl"
        );
        assert_eq!(look.tokens.focus().width, Points::new(3.0));
        assert_eq!(look.text.size, 14.0);
        assert_eq!(
            look.tokens.checkbox_radius,
            Radius::Points(5),
            "rounded-[5px]"
        );
        assert_eq!(look.slider.sizes.get(Size::DEFAULT).radius, Radius::Full);
        assert_eq!(
            field_of(&look, Size::DEFAULT),
            (36.0, vec2(12.0, 4.0), 22),
            "h-9 px-3 py-1 rounded-3xl, style-luma.css:154"
        );
        assert_eq!(
            toggle_radius(&look, Size::DEFAULT),
            22,
            "rounded-3xl, style-luma.css:1323"
        );
        assert!(
            button(&look, variant::OUTLINE, Size::DEFAULT)
                .paint_classes()
                .shadow
                .is_none(),
            "Luma's outline has no shadow-xs"
        );
    }
}

#[test]
fn sera_values_are_style_sera_css() {
    for theme in [Theme::Light, Theme::Dark] {
        let t = Shadcn::new(ShadcnStyle::Sera).tokens(theme);
        assert_eq!(t.radius_lg(), Radius::Points(0), "rounded-none throughout");
        assert_eq!(t.part_corners, PartCorners::Square);
        assert_eq!(
            t.radius.lg(),
            10.0,
            "an app's rounded-lg, at the preset's --radius"
        );
        assert_eq!(
            t.radius_control(),
            Radius::Points(0),
            "rounded-none, style-sera.css:146"
        );
        assert_eq!(
            t.radius_control_small(),
            Radius::Points(0),
            "style-sera.css:146"
        );
        assert_eq!(t.control_text, TextStep::Xs, "text-xs, style-sera.css:146");
        assert_eq!(t.control_height(), 40.0, "h-10, style-sera.css:182");
        assert_eq!(
            t.button_padding.x,
            Units::new(6.0),
            "px-6, style-sera.css:182"
        );
        assert_eq!(
            t.control_gap,
            Units::new(1.5),
            "gap-1.5, style-sera.css:182"
        );
        assert_eq!(t.icon_size, Units::new(3.5), "size-3.5, style-sera.css:146");
        assert_eq!(t.ring_width, Points::new(2.0), "ring-2, style-sera.css:146");
        assert_eq!(
            (t.slider_track, t.slider_thumb, t.slider_halo),
            (Units::new(0.5), Units::new(3.0), Points::new(2.0)),
            "h-0.5, size-3, ring-2, style-sera.css:1224-1232"
        );
        assert_eq!(
            t.slider_radius,
            Radius::Points(0),
            "no rounding, style-sera.css:1224-1232"
        );
        assert_eq!(t.list_padding, Points::new(4.0), "p-1, style-sera.css:1312");
        assert_eq!(
            t.popup_padding,
            Units::new(1.5),
            "p-1.5, style-sera.css:529"
        );
        assert_eq!(
            t.item_padding,
            padding(3.0, 2.0),
            "px-3 py-2, style-sera.css:537"
        );
        assert_eq!(
            t.cell_padding,
            padding(4.0, 1.5),
            "px-4 py-1.5, style-sera.css:1316"
        );
        assert_eq!(
            t.control_weight,
            eggshell_ui::Weight::SemiBold,
            "font-semibold, style-sera.css:146"
        );
        assert_eq!(
            t.label_weight,
            eggshell_ui::Weight::Normal,
            "peer-data-[slot=checkbox]:font-normal, style-sera.css:781"
        );

        let look = look_of(theme, ShadcnStyle::Sera);
        assert_eq!(
            box_of(&look, Size::DEFAULT),
            (Some(40.0), 0),
            "h-10 rounded-none"
        );
        assert_eq!(
            box_of(&look, eggshell_ui::theme::size::SM),
            (Some(36.0), 0),
            "h-9, style-sera.css:178"
        );
        assert_eq!(
            box_of(&look, eggshell_ui::theme::size::XS),
            (Some(28.0), 0),
            "h-7, style-sera.css:174"
        );
        assert_eq!(look.tokens.focus().width, Points::new(2.0));
        assert_eq!(look.text.size, 12.0);
        assert_eq!(
            look.tokens.checkbox_radius,
            Radius::Points(0),
            "rounded-none"
        );
        assert_eq!(
            look.checkbox.text.as_ref().map(|text| text.size),
            Some(14.0),
            "peer-data-[slot=checkbox]:text-sm, style-sera.css:781"
        );
        assert_eq!(
            field_of(&look, Size::DEFAULT),
            (40.0, vec2(0.0, 4.0), 0),
            "h-10 px-0 py-1 rounded-none, style-sera.css:669"
        );
        assert_eq!(
            toggle_radius(&look, Size::DEFAULT),
            0,
            "rounded-none, style-sera.css:1330"
        );
        assert!(
            button(&look, variant::OUTLINE, Size::DEFAULT)
                .paint_classes()
                .shadow
                .is_none(),
            "Sera's outline has no shadow-xs"
        );
    }
}

#[test]
fn rhea_values_are_style_rhea_css() {
    for theme in [Theme::Light, Theme::Dark] {
        let t = Shadcn::new(ShadcnStyle::Rhea).tokens(theme);
        assert_eq!(t.radius.lg(), 10.0, "--radius");
        assert_eq!(
            t.radius_control(),
            Radius::Points(18),
            "rounded-2xl, style-rhea.css:72"
        );
        assert_eq!(
            t.radius_control_small(),
            Radius::Points(18),
            "no cap, style-rhea.css:100-104"
        );
        assert_eq!(t.control_text, TextStep::Sm, "text-sm");
        assert_eq!(t.control_height(), 32.0, "h-8, style-rhea.css:108");
        assert_eq!(
            t.button_padding.x,
            Units::new(3.0),
            "px-3, style-rhea.css:108"
        );
        assert_eq!(t.control_gap, Units::new(1.5), "gap-1.5");
        assert_eq!(t.ring_width, Points::new(3.0), "ring-3");
        assert_eq!(
            (t.slider_track, t.slider_thumb, t.slider_halo),
            (Units::new(1.0), Units::new(4.0), Points::new(4.0)),
            "h-1, size-4, ring-4, style-rhea.css:8-16"
        );
        assert_eq!(
            t.item_padding,
            padding(2.0, 1.5),
            "px-2 py-1.5, style-rhea.css:798"
        );
        assert_eq!(
            t.cell_padding,
            padding(1.5, 0.5),
            "px-1.5 py-0.5, style-rhea.css:430"
        );

        let look = look_of(theme, ShadcnStyle::Rhea);
        assert_eq!(
            box_of(&look, Size::DEFAULT),
            (Some(32.0), 18),
            "h-8 rounded-2xl"
        );
        assert_eq!(
            box_of(&look, eggshell_ui::theme::size::SM),
            (Some(28.0), 18),
            "h-7, the base's rounded-2xl"
        );
        assert_eq!(look.tokens.focus().width, Points::new(3.0));
        assert_eq!(look.text.size, 14.0);
        assert_eq!(
            look.tokens.checkbox_radius,
            Radius::Points(5),
            "rounded-[5px]"
        );
        assert_eq!(look.slider.sizes.get(Size::DEFAULT).radius, Radius::Full);
        assert_eq!(
            field_of(&look, Size::DEFAULT),
            (32.0, vec2(10.0, 4.0), 18),
            "h-8 px-2.5 py-1 rounded-2xl"
        );
        assert_eq!(
            toggle_radius(&look, Size::DEFAULT),
            18,
            "rounded-2xl, style-rhea.css:1323"
        );
        assert_eq!(
            toggle_radius(&look, eggshell_ui::theme::size::SM),
            18,
            "rounded-2xl, style-rhea.css:1323"
        );
        assert!(
            button(&look, variant::OUTLINE, Size::DEFAULT)
                .paint_classes()
                .shadow
                .is_none(),
            "Rhea's outline has no shadow-xs"
        );
    }
}

#[test]
fn both_styles_tint_the_destructive_button() {
    let t = Shadcn::new(ShadcnStyle::Vega).tokens(egui::Theme::Light);
    for &style in ShadcnStyle::ALL {
        let classes = button(
            &look_of(Theme::Light, style),
            variant::DESTRUCTIVE,
            Size::DEFAULT,
        );
        assert_eq!(
            classes.paint_classes().background,
            Some(t.destructive.gamma_multiply(0.1)),
            "{style:?}: bg-destructive/10"
        );
    }
}

#[test]
fn every_style_names_the_same_variants_and_sizes() {
    let keys = |look: &Look| -> Vec<Key> { look.sheet.keys::<button::Part>().collect() };
    let vega = look_of(Theme::Light, ShadcnStyle::Vega);
    for &style in ShadcnStyle::ALL {
        assert_eq!(
            keys(&vega),
            keys(&look_of(Theme::Light, style)),
            "{style:?}"
        );
    }
    assert!(keys(&vega).contains(&Key::Variant(variant::LINK)), "link");
    assert!(
        keys(&vega).contains(&Key::Size(eggshell_ui::theme::size::ICON_LG)),
        "icon-lg"
    );
}

#[test]
fn style_light_dark_and_theme_color_vary_independently() {
    for &style in ShadcnStyle::ALL {
        let sizes = |theme, color| {
            let preset = Shadcn::new(style)
                .palette(Palette::new().theme_color(color))
                .tokens(theme);
            let s = eggshell_ui::theme::Shadcn::look(&preset);
            (
                box_of(&s, Size::DEFAULT),
                field_of(&s, Size::DEFAULT).0,
                s.tokens.focus().width,
            )
        };
        let reference = sizes(Theme::Light, ThemeColor::Base);
        for theme in [Theme::Light, Theme::Dark] {
            for color in ThemeColor::ALL {
                assert_eq!(
                    sizes(theme, color),
                    reference,
                    "{style:?} {theme:?} {color:?}"
                );
            }
        }
    }
}

#[test]
fn the_ring_is_the_neutral_ring_under_every_theme_color() {
    for theme in [Theme::Light, Theme::Dark] {
        let neutral = Shadcn::new(ShadcnStyle::Vega).tokens(theme);
        for color in ThemeColor::ALL {
            let preset = Shadcn::new(ShadcnStyle::Vega)
                .palette(Palette::new().theme_color(color))
                .tokens(theme);
            assert_eq!(
                preset.ring, neutral.ring,
                "{theme:?} {color:?}: the registry's coloured themes leave `ring` to the base colour"
            );
            let ring = eggshell_ui::theme::Shadcn::look(&preset)
                .tokens
                .focus()
                .color;
            assert_eq!(
                ring,
                eggshell_ui::theme::Shadcn::look(&neutral)
                    .tokens
                    .focus()
                    .color,
                "{theme:?} {color:?}"
            );
        }
    }
}

/// A disabled slider draws opaque blends where shadcn fades its root
/// (`data-disabled:opacity-50`); its track's is the generated track's.
#[test]
fn a_disabled_sliders_track_is_its_generated_track_faded() {
    let disabled = [Key::Aria(eggshell_ui::Aria::Disabled)];
    for theme in [Theme::Light, Theme::Dark] {
        for &style in ShadcnStyle::ALL {
            let s = look_of(theme, style);
            let track = |keys: &[Key]| {
                s.sheet
                    .resolve(slider::Part::Track, keys, &s.tokens)
                    .paint_classes()
                    .background
                    .expect("a slider's track is filled")
            };
            let page = s.tokens.background;
            let covered = page.blend(track(&[]));
            let faded = Color32::from_rgb(page.r(), page.g(), page.b()).lerp_to_gamma(
                Color32::from_rgb(covered.r(), covered.g(), covered.b()),
                0.5,
            );
            let got = track(&disabled);
            let near = |a: u8, b: u8| a.abs_diff(b) <= 1;
            assert!(
                near(got.r(), faded.r()) && near(got.g(), faded.g()) && near(got.b(), faded.b()),
                "{theme:?} {style:?}: {got:?}, the generated track faded is {faded:?}"
            );
        }
    }
}

#[test]
fn each_themed_half_is_the_preset_s_look_with_its_fonts() {
    for &style in ShadcnStyle::ALL {
        let pair = Shadcn::new(style).themed();
        for (theme, half) in [(Theme::Light, &pair.light), (Theme::Dark, &pair.dark)] {
            let preset = Shadcn::new(style).palette(Palette::new()).tokens(theme);
            let core = eggshell_ui::theme::Shadcn::look(&preset);
            let at = format!("{theme:?} {style:?}");
            assert_eq!(half.tokens, core.tokens, "{at}");
            assert_eq!(half.text, core.text, "{at}");
            assert_eq!(half.menu, core.menu, "{at}");
            let fonts = &half.fonts;
            assert!(preset.font.is_some(), "precondition: {at} has fonts");
            assert!(!fonts.is_empty(), "{at}");
            assert!(fonts.iter().all(|font| !font.families.is_empty()), "{at}");
        }
    }
}

#[test]
fn a_presets_control_text_is_the_step_its_generated_classes_name() {
    let at = |size, line_height| TextSize::new(Points::new(size), Points::new(line_height));
    let distinct = TextScale {
        xs: at(11.0, 15.0),
        sm: at(13.0, 17.0),
        base: at(17.0, 23.0),
        lg: at(19.0, 27.0),
    };
    for &shadcn in ShadcnStyle::ALL {
        let mut preset = Shadcn::new(shadcn).tokens(egui::Theme::Light);
        preset.text = distinct;
        let look = eggshell_ui::theme::Shadcn::look(&preset);
        let want = f32::from(preset.control_text_size().size);
        let page = eggshell_ui::TextStyle::new(
            eggshell_ui::TextSpec {
                size: 99.0,
                ..preset.text_role()
            },
            egui::Color32::BLACK,
        );
        let input =
            look.sheet
                .resolve(input::Part::Root, &[Key::Size(Size::DEFAULT)], &look.tokens);
        let button = button(&look, Variant::DEFAULT, Size::DEFAULT);
        // Sera's field is `md:text-sm` (`style-sera.css` 669) beside its
        // `text-xs` buttons.
        let field = if shadcn == ShadcnStyle::Sera {
            f32::from(distinct.sm.size)
        } else {
            want
        };
        for (part, classes, want) in [("input", input, field), ("button", button, want)] {
            assert_eq!(
                classes
                    .text_classes()
                    .over(&page, &look.tokens.text)
                    .spec
                    .size,
                want,
                "{shadcn:?} {part}: control_text {:?}",
                preset.control_text
            );
        }
    }
}
