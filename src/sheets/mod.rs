//! The widgets' rules in each shadcn style, generated from the pinned shadcn
//! source by `cargo xtask shadcn-import --write`; CI fails if they drift
//! (`--check`). Each rule's classes carry the shadcn class they came from.
//!
//! This file is generated too. Do not edit.

use crate::sheet::Sheet;
use egui::Theme;

#[cfg(not(any(feature = "style-vega", feature = "style-nova", feature = "style-maia", feature = "style-lyra", feature = "style-mira", feature = "style-luma", feature = "style-sera", feature = "style-rhea")))]
compile_error!(
    "eggshell-ui draws in a shadcn style: enable at least one `style-*` feature, such as `style-vega`"
);

/// One of shadcn's styles, from `apps/v4/registry/styles.tsx` and
/// `styles/style-*.css`. A style is a parameter set (radii, control height,
/// text size, ring width and a few choices of surface); it is independent of
/// the [`Palette`](crate::theme::Palette) and of light or dark, and of the font:
/// each variant names the font shadcn's preset pairs it with, which
/// [`FontSet`](crate::theme::FontSet) chooses separately.
///
/// Each style is compiled only with its `style-*` cargo feature, and at least
/// one must be enabled; `style-vega` is on by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ShadcnStyle {
    /// `style-vega`: Clean, neutral, and familiar.
    ///
    /// Designed for the `inter` font (shadcn's `radix-vega` preset).
    #[cfg(feature = "style-vega")]
    Vega,
    /// `style-nova`: Reduced padding and margins.
    ///
    /// Designed for the `geist` font (shadcn's `radix-nova` preset).
    #[cfg(feature = "style-nova")]
    Nova,
    /// `style-maia`: Rounded, with generous spacing.
    ///
    /// Designed for the `figtree` font (shadcn's `radix-maia` preset).
    #[cfg(feature = "style-maia")]
    Maia,
    /// `style-lyra`: Boxy and sharp. For mono fonts.
    ///
    /// Designed for the `jetbrains-mono` font (shadcn's `radix-lyra` preset).
    #[cfg(feature = "style-lyra")]
    Lyra,
    /// `style-mira`: Made for compact interfaces.
    ///
    /// Designed for the `inter` font (shadcn's `radix-mira` preset).
    #[cfg(feature = "style-mira")]
    Mira,
    /// `style-luma`: Fluid, luminous, and soft.
    ///
    /// Designed for the `inter` font (shadcn's `radix-luma` preset).
    #[cfg(feature = "style-luma")]
    Luma,
    /// `style-sera`: Editorial and typographic.
    ///
    /// Designed for the `noto-sans` font with `playfair-display` headings and the `taupe` base colour (shadcn's `radix-sera` preset).
    #[cfg(feature = "style-sera")]
    Sera,
    /// `style-rhea`: Like Luma but compact.
    ///
    /// Designed for the `inter` font (shadcn's `radix-rhea` preset).
    #[cfg(feature = "style-rhea")]
    Rhea,
}

impl ShadcnStyle {
    /// Every enabled style, in the order of shadcn's registry.
    pub const ALL: &'static [Self] = &[
        #[cfg(feature = "style-vega")]
        Self::Vega,
        #[cfg(feature = "style-nova")]
        Self::Nova,
        #[cfg(feature = "style-maia")]
        Self::Maia,
        #[cfg(feature = "style-lyra")]
        Self::Lyra,
        #[cfg(feature = "style-mira")]
        Self::Mira,
        #[cfg(feature = "style-luma")]
        Self::Luma,
        #[cfg(feature = "style-sera")]
        Self::Sera,
        #[cfg(feature = "style-rhea")]
        Self::Rhea,
    ];

    /// The style's name, as shadcn spells it.
    pub fn name(self) -> &'static str {
        match self {
            #[cfg(feature = "style-vega")]
            Self::Vega => "Vega",
            #[cfg(feature = "style-nova")]
            Self::Nova => "Nova",
            #[cfg(feature = "style-maia")]
            Self::Maia => "Maia",
            #[cfg(feature = "style-lyra")]
            Self::Lyra => "Lyra",
            #[cfg(feature = "style-mira")]
            Self::Mira => "Mira",
            #[cfg(feature = "style-luma")]
            Self::Luma => "Luma",
            #[cfg(feature = "style-sera")]
            Self::Sera => "Sera",
            #[cfg(feature = "style-rhea")]
            Self::Rhea => "Rhea",
        }
    }

    /// The first enabled style, for what lays out before any is chosen. It
    /// depends on the enabled features, so nothing an application sees
    /// should rest on it.
    #[allow(clippy::needless_return)]
    pub(crate) fn first_enabled() -> Self {
        #[cfg(feature = "style-vega")]
        return Self::Vega;
        #[cfg(all(feature = "style-nova", not(any(feature = "style-vega"))))]
        return Self::Nova;
        #[cfg(all(feature = "style-maia", not(any(feature = "style-vega", feature = "style-nova"))))]
        return Self::Maia;
        #[cfg(all(feature = "style-lyra", not(any(feature = "style-vega", feature = "style-nova", feature = "style-maia"))))]
        return Self::Lyra;
        #[cfg(all(feature = "style-mira", not(any(feature = "style-vega", feature = "style-nova", feature = "style-maia", feature = "style-lyra"))))]
        return Self::Mira;
        #[cfg(all(feature = "style-luma", not(any(feature = "style-vega", feature = "style-nova", feature = "style-maia", feature = "style-lyra", feature = "style-mira"))))]
        return Self::Luma;
        #[cfg(all(feature = "style-sera", not(any(feature = "style-vega", feature = "style-nova", feature = "style-maia", feature = "style-lyra", feature = "style-mira", feature = "style-luma"))))]
        return Self::Sera;
        #[cfg(all(feature = "style-rhea", not(any(feature = "style-vega", feature = "style-nova", feature = "style-maia", feature = "style-lyra", feature = "style-mira", feature = "style-luma", feature = "style-sera"))))]
        return Self::Rhea;
    }
}

/// One half of a widget's rules: its light or its dark theme.
type Half = fn(&mut Sheet);

#[cfg(feature = "style-vega")] mod vega_button;
#[cfg(feature = "style-vega")] mod vega_input;
#[cfg(feature = "style-vega")] mod vega_input_group;
#[cfg(feature = "style-vega")] mod vega_select;
#[cfg(all(feature = "style-vega", feature = "command"))] mod vega_combobox;
#[cfg(all(feature = "style-vega", feature = "command"))] mod vega_command;
#[cfg(feature = "style-vega")] mod vega_dropdown_menu;
#[cfg(feature = "style-vega")] mod vega_separator;
#[cfg(feature = "style-vega")] mod vega_toggle;
#[cfg(feature = "style-vega")] mod vega_tooltip;
#[cfg(feature = "style-vega")] mod vega_checkbox;
#[cfg(feature = "style-vega")] mod vega_radio_group;
#[cfg(feature = "style-vega")] mod vega_switch;
#[cfg(feature = "style-vega")] mod vega_field;
#[cfg(feature = "style-vega")] mod vega_table;
#[cfg(all(feature = "style-vega", feature = "hover-card"))] mod vega_hover_card;
#[cfg(all(feature = "style-vega", feature = "dialog"))] mod vega_dialog;
#[cfg(all(feature = "style-vega", feature = "dialog"))] mod vega_alert_dialog;
#[cfg(all(feature = "style-vega", feature = "dialog"))] mod vega_sheet;
#[cfg(all(feature = "style-vega", feature = "dialog"))] mod vega_popover;
#[cfg(all(feature = "style-vega", feature = "alert"))] mod vega_alert;
#[cfg(all(feature = "style-vega", feature = "menubar"))] mod vega_menubar;
#[cfg(all(feature = "style-vega", feature = "navigation-menu"))] mod vega_navigation_menu;
#[cfg(all(feature = "style-vega", feature = "badge"))] mod vega_badge;
#[cfg(all(feature = "style-vega", feature = "form"))] mod vega_card;
#[cfg(all(feature = "style-vega", feature = "form"))] mod vega_item;
#[cfg(feature = "style-vega")] mod vega_slider;
#[cfg(all(feature = "style-vega", feature = "disclosure"))] mod vega_accordion;
#[cfg(all(feature = "style-vega", feature = "notify"))] mod vega_sonner;
#[cfg(all(feature = "style-vega", feature = "skeleton"))] mod vega_skeleton;
#[cfg(all(feature = "style-vega", feature = "spinner"))] mod vega_spinner;
#[cfg(feature = "style-vega")] mod vega_progress;
#[cfg(feature = "style-vega")] mod vega_tabs;
#[cfg(feature = "style-vega")] mod vega_resizable;
#[cfg(feature = "style-vega")] mod vega_button_group;
#[cfg(all(feature = "style-vega", feature = "sidebar"))] mod vega_sidebar;
#[cfg(feature = "style-nova")] mod nova_button;
#[cfg(feature = "style-nova")] mod nova_input;
#[cfg(feature = "style-nova")] mod nova_input_group;
#[cfg(feature = "style-nova")] mod nova_select;
#[cfg(all(feature = "style-nova", feature = "command"))] mod nova_combobox;
#[cfg(all(feature = "style-nova", feature = "command"))] mod nova_command;
#[cfg(feature = "style-nova")] mod nova_dropdown_menu;
#[cfg(feature = "style-nova")] mod nova_separator;
#[cfg(feature = "style-nova")] mod nova_toggle;
#[cfg(feature = "style-nova")] mod nova_tooltip;
#[cfg(feature = "style-nova")] mod nova_checkbox;
#[cfg(feature = "style-nova")] mod nova_radio_group;
#[cfg(feature = "style-nova")] mod nova_switch;
#[cfg(feature = "style-nova")] mod nova_field;
#[cfg(feature = "style-nova")] mod nova_table;
#[cfg(all(feature = "style-nova", feature = "hover-card"))] mod nova_hover_card;
#[cfg(all(feature = "style-nova", feature = "dialog"))] mod nova_dialog;
#[cfg(all(feature = "style-nova", feature = "dialog"))] mod nova_alert_dialog;
#[cfg(all(feature = "style-nova", feature = "dialog"))] mod nova_sheet;
#[cfg(all(feature = "style-nova", feature = "dialog"))] mod nova_popover;
#[cfg(all(feature = "style-nova", feature = "alert"))] mod nova_alert;
#[cfg(all(feature = "style-nova", feature = "menubar"))] mod nova_menubar;
#[cfg(all(feature = "style-nova", feature = "navigation-menu"))] mod nova_navigation_menu;
#[cfg(all(feature = "style-nova", feature = "badge"))] mod nova_badge;
#[cfg(all(feature = "style-nova", feature = "form"))] mod nova_card;
#[cfg(all(feature = "style-nova", feature = "form"))] mod nova_item;
#[cfg(feature = "style-nova")] mod nova_slider;
#[cfg(all(feature = "style-nova", feature = "disclosure"))] mod nova_accordion;
#[cfg(all(feature = "style-nova", feature = "notify"))] mod nova_sonner;
#[cfg(all(feature = "style-nova", feature = "skeleton"))] mod nova_skeleton;
#[cfg(all(feature = "style-nova", feature = "spinner"))] mod nova_spinner;
#[cfg(feature = "style-nova")] mod nova_progress;
#[cfg(feature = "style-nova")] mod nova_tabs;
#[cfg(feature = "style-nova")] mod nova_resizable;
#[cfg(feature = "style-nova")] mod nova_button_group;
#[cfg(all(feature = "style-nova", feature = "sidebar"))] mod nova_sidebar;
#[cfg(feature = "style-maia")] mod maia_button;
#[cfg(feature = "style-maia")] mod maia_input;
#[cfg(feature = "style-maia")] mod maia_input_group;
#[cfg(feature = "style-maia")] mod maia_select;
#[cfg(all(feature = "style-maia", feature = "command"))] mod maia_combobox;
#[cfg(all(feature = "style-maia", feature = "command"))] mod maia_command;
#[cfg(feature = "style-maia")] mod maia_dropdown_menu;
#[cfg(feature = "style-maia")] mod maia_separator;
#[cfg(feature = "style-maia")] mod maia_toggle;
#[cfg(feature = "style-maia")] mod maia_tooltip;
#[cfg(feature = "style-maia")] mod maia_checkbox;
#[cfg(feature = "style-maia")] mod maia_radio_group;
#[cfg(feature = "style-maia")] mod maia_switch;
#[cfg(feature = "style-maia")] mod maia_field;
#[cfg(feature = "style-maia")] mod maia_table;
#[cfg(all(feature = "style-maia", feature = "hover-card"))] mod maia_hover_card;
#[cfg(all(feature = "style-maia", feature = "dialog"))] mod maia_dialog;
#[cfg(all(feature = "style-maia", feature = "dialog"))] mod maia_alert_dialog;
#[cfg(all(feature = "style-maia", feature = "dialog"))] mod maia_sheet;
#[cfg(all(feature = "style-maia", feature = "dialog"))] mod maia_popover;
#[cfg(all(feature = "style-maia", feature = "alert"))] mod maia_alert;
#[cfg(all(feature = "style-maia", feature = "menubar"))] mod maia_menubar;
#[cfg(all(feature = "style-maia", feature = "navigation-menu"))] mod maia_navigation_menu;
#[cfg(all(feature = "style-maia", feature = "badge"))] mod maia_badge;
#[cfg(all(feature = "style-maia", feature = "form"))] mod maia_card;
#[cfg(all(feature = "style-maia", feature = "form"))] mod maia_item;
#[cfg(feature = "style-maia")] mod maia_slider;
#[cfg(all(feature = "style-maia", feature = "disclosure"))] mod maia_accordion;
#[cfg(all(feature = "style-maia", feature = "notify"))] mod maia_sonner;
#[cfg(all(feature = "style-maia", feature = "skeleton"))] mod maia_skeleton;
#[cfg(all(feature = "style-maia", feature = "spinner"))] mod maia_spinner;
#[cfg(feature = "style-maia")] mod maia_progress;
#[cfg(feature = "style-maia")] mod maia_tabs;
#[cfg(feature = "style-maia")] mod maia_resizable;
#[cfg(feature = "style-maia")] mod maia_button_group;
#[cfg(all(feature = "style-maia", feature = "sidebar"))] mod maia_sidebar;
#[cfg(feature = "style-lyra")] mod lyra_button;
#[cfg(feature = "style-lyra")] mod lyra_input;
#[cfg(feature = "style-lyra")] mod lyra_input_group;
#[cfg(feature = "style-lyra")] mod lyra_select;
#[cfg(all(feature = "style-lyra", feature = "command"))] mod lyra_combobox;
#[cfg(all(feature = "style-lyra", feature = "command"))] mod lyra_command;
#[cfg(feature = "style-lyra")] mod lyra_dropdown_menu;
#[cfg(feature = "style-lyra")] mod lyra_separator;
#[cfg(feature = "style-lyra")] mod lyra_toggle;
#[cfg(feature = "style-lyra")] mod lyra_tooltip;
#[cfg(feature = "style-lyra")] mod lyra_checkbox;
#[cfg(feature = "style-lyra")] mod lyra_radio_group;
#[cfg(feature = "style-lyra")] mod lyra_switch;
#[cfg(feature = "style-lyra")] mod lyra_field;
#[cfg(feature = "style-lyra")] mod lyra_table;
#[cfg(all(feature = "style-lyra", feature = "hover-card"))] mod lyra_hover_card;
#[cfg(all(feature = "style-lyra", feature = "dialog"))] mod lyra_dialog;
#[cfg(all(feature = "style-lyra", feature = "dialog"))] mod lyra_alert_dialog;
#[cfg(all(feature = "style-lyra", feature = "dialog"))] mod lyra_sheet;
#[cfg(all(feature = "style-lyra", feature = "dialog"))] mod lyra_popover;
#[cfg(all(feature = "style-lyra", feature = "alert"))] mod lyra_alert;
#[cfg(all(feature = "style-lyra", feature = "menubar"))] mod lyra_menubar;
#[cfg(all(feature = "style-lyra", feature = "navigation-menu"))] mod lyra_navigation_menu;
#[cfg(all(feature = "style-lyra", feature = "badge"))] mod lyra_badge;
#[cfg(all(feature = "style-lyra", feature = "form"))] mod lyra_card;
#[cfg(all(feature = "style-lyra", feature = "form"))] mod lyra_item;
#[cfg(feature = "style-lyra")] mod lyra_slider;
#[cfg(all(feature = "style-lyra", feature = "disclosure"))] mod lyra_accordion;
#[cfg(all(feature = "style-lyra", feature = "notify"))] mod lyra_sonner;
#[cfg(all(feature = "style-lyra", feature = "skeleton"))] mod lyra_skeleton;
#[cfg(all(feature = "style-lyra", feature = "spinner"))] mod lyra_spinner;
#[cfg(feature = "style-lyra")] mod lyra_progress;
#[cfg(feature = "style-lyra")] mod lyra_tabs;
#[cfg(feature = "style-lyra")] mod lyra_resizable;
#[cfg(feature = "style-lyra")] mod lyra_button_group;
#[cfg(all(feature = "style-lyra", feature = "sidebar"))] mod lyra_sidebar;
#[cfg(feature = "style-mira")] mod mira_button;
#[cfg(feature = "style-mira")] mod mira_input;
#[cfg(feature = "style-mira")] mod mira_input_group;
#[cfg(feature = "style-mira")] mod mira_select;
#[cfg(all(feature = "style-mira", feature = "command"))] mod mira_combobox;
#[cfg(all(feature = "style-mira", feature = "command"))] mod mira_command;
#[cfg(feature = "style-mira")] mod mira_dropdown_menu;
#[cfg(feature = "style-mira")] mod mira_separator;
#[cfg(feature = "style-mira")] mod mira_toggle;
#[cfg(feature = "style-mira")] mod mira_tooltip;
#[cfg(feature = "style-mira")] mod mira_checkbox;
#[cfg(feature = "style-mira")] mod mira_radio_group;
#[cfg(feature = "style-mira")] mod mira_switch;
#[cfg(feature = "style-mira")] mod mira_field;
#[cfg(feature = "style-mira")] mod mira_table;
#[cfg(all(feature = "style-mira", feature = "hover-card"))] mod mira_hover_card;
#[cfg(all(feature = "style-mira", feature = "dialog"))] mod mira_dialog;
#[cfg(all(feature = "style-mira", feature = "dialog"))] mod mira_alert_dialog;
#[cfg(all(feature = "style-mira", feature = "dialog"))] mod mira_sheet;
#[cfg(all(feature = "style-mira", feature = "dialog"))] mod mira_popover;
#[cfg(all(feature = "style-mira", feature = "alert"))] mod mira_alert;
#[cfg(all(feature = "style-mira", feature = "menubar"))] mod mira_menubar;
#[cfg(all(feature = "style-mira", feature = "navigation-menu"))] mod mira_navigation_menu;
#[cfg(all(feature = "style-mira", feature = "badge"))] mod mira_badge;
#[cfg(all(feature = "style-mira", feature = "form"))] mod mira_card;
#[cfg(all(feature = "style-mira", feature = "form"))] mod mira_item;
#[cfg(feature = "style-mira")] mod mira_slider;
#[cfg(all(feature = "style-mira", feature = "disclosure"))] mod mira_accordion;
#[cfg(all(feature = "style-mira", feature = "notify"))] mod mira_sonner;
#[cfg(all(feature = "style-mira", feature = "skeleton"))] mod mira_skeleton;
#[cfg(all(feature = "style-mira", feature = "spinner"))] mod mira_spinner;
#[cfg(feature = "style-mira")] mod mira_progress;
#[cfg(feature = "style-mira")] mod mira_tabs;
#[cfg(feature = "style-mira")] mod mira_resizable;
#[cfg(feature = "style-mira")] mod mira_button_group;
#[cfg(all(feature = "style-mira", feature = "sidebar"))] mod mira_sidebar;
#[cfg(feature = "style-luma")] mod luma_button;
#[cfg(feature = "style-luma")] mod luma_input;
#[cfg(feature = "style-luma")] mod luma_input_group;
#[cfg(feature = "style-luma")] mod luma_select;
#[cfg(all(feature = "style-luma", feature = "command"))] mod luma_combobox;
#[cfg(all(feature = "style-luma", feature = "command"))] mod luma_command;
#[cfg(feature = "style-luma")] mod luma_dropdown_menu;
#[cfg(feature = "style-luma")] mod luma_separator;
#[cfg(feature = "style-luma")] mod luma_toggle;
#[cfg(feature = "style-luma")] mod luma_tooltip;
#[cfg(feature = "style-luma")] mod luma_checkbox;
#[cfg(feature = "style-luma")] mod luma_radio_group;
#[cfg(feature = "style-luma")] mod luma_switch;
#[cfg(feature = "style-luma")] mod luma_field;
#[cfg(feature = "style-luma")] mod luma_table;
#[cfg(all(feature = "style-luma", feature = "hover-card"))] mod luma_hover_card;
#[cfg(all(feature = "style-luma", feature = "dialog"))] mod luma_dialog;
#[cfg(all(feature = "style-luma", feature = "dialog"))] mod luma_alert_dialog;
#[cfg(all(feature = "style-luma", feature = "dialog"))] mod luma_sheet;
#[cfg(all(feature = "style-luma", feature = "dialog"))] mod luma_popover;
#[cfg(all(feature = "style-luma", feature = "alert"))] mod luma_alert;
#[cfg(all(feature = "style-luma", feature = "menubar"))] mod luma_menubar;
#[cfg(all(feature = "style-luma", feature = "navigation-menu"))] mod luma_navigation_menu;
#[cfg(all(feature = "style-luma", feature = "badge"))] mod luma_badge;
#[cfg(all(feature = "style-luma", feature = "form"))] mod luma_card;
#[cfg(all(feature = "style-luma", feature = "form"))] mod luma_item;
#[cfg(feature = "style-luma")] mod luma_slider;
#[cfg(all(feature = "style-luma", feature = "disclosure"))] mod luma_accordion;
#[cfg(all(feature = "style-luma", feature = "notify"))] mod luma_sonner;
#[cfg(all(feature = "style-luma", feature = "skeleton"))] mod luma_skeleton;
#[cfg(all(feature = "style-luma", feature = "spinner"))] mod luma_spinner;
#[cfg(feature = "style-luma")] mod luma_progress;
#[cfg(feature = "style-luma")] mod luma_tabs;
#[cfg(feature = "style-luma")] mod luma_resizable;
#[cfg(feature = "style-luma")] mod luma_button_group;
#[cfg(all(feature = "style-luma", feature = "sidebar"))] mod luma_sidebar;
#[cfg(feature = "style-sera")] mod sera_button;
#[cfg(feature = "style-sera")] mod sera_input;
#[cfg(feature = "style-sera")] mod sera_input_group;
#[cfg(feature = "style-sera")] mod sera_select;
#[cfg(all(feature = "style-sera", feature = "command"))] mod sera_combobox;
#[cfg(all(feature = "style-sera", feature = "command"))] mod sera_command;
#[cfg(feature = "style-sera")] mod sera_dropdown_menu;
#[cfg(feature = "style-sera")] mod sera_separator;
#[cfg(feature = "style-sera")] mod sera_toggle;
#[cfg(feature = "style-sera")] mod sera_tooltip;
#[cfg(feature = "style-sera")] mod sera_checkbox;
#[cfg(feature = "style-sera")] mod sera_radio_group;
#[cfg(feature = "style-sera")] mod sera_switch;
#[cfg(feature = "style-sera")] mod sera_field;
#[cfg(feature = "style-sera")] mod sera_table;
#[cfg(all(feature = "style-sera", feature = "hover-card"))] mod sera_hover_card;
#[cfg(all(feature = "style-sera", feature = "dialog"))] mod sera_dialog;
#[cfg(all(feature = "style-sera", feature = "dialog"))] mod sera_alert_dialog;
#[cfg(all(feature = "style-sera", feature = "dialog"))] mod sera_sheet;
#[cfg(all(feature = "style-sera", feature = "dialog"))] mod sera_popover;
#[cfg(all(feature = "style-sera", feature = "alert"))] mod sera_alert;
#[cfg(all(feature = "style-sera", feature = "menubar"))] mod sera_menubar;
#[cfg(all(feature = "style-sera", feature = "navigation-menu"))] mod sera_navigation_menu;
#[cfg(all(feature = "style-sera", feature = "badge"))] mod sera_badge;
#[cfg(all(feature = "style-sera", feature = "form"))] mod sera_card;
#[cfg(all(feature = "style-sera", feature = "form"))] mod sera_item;
#[cfg(feature = "style-sera")] mod sera_slider;
#[cfg(all(feature = "style-sera", feature = "disclosure"))] mod sera_accordion;
#[cfg(all(feature = "style-sera", feature = "notify"))] mod sera_sonner;
#[cfg(all(feature = "style-sera", feature = "skeleton"))] mod sera_skeleton;
#[cfg(all(feature = "style-sera", feature = "spinner"))] mod sera_spinner;
#[cfg(feature = "style-sera")] mod sera_progress;
#[cfg(feature = "style-sera")] mod sera_tabs;
#[cfg(feature = "style-sera")] mod sera_resizable;
#[cfg(feature = "style-sera")] mod sera_button_group;
#[cfg(all(feature = "style-sera", feature = "sidebar"))] mod sera_sidebar;
#[cfg(feature = "style-rhea")] mod rhea_button;
#[cfg(feature = "style-rhea")] mod rhea_input;
#[cfg(feature = "style-rhea")] mod rhea_input_group;
#[cfg(feature = "style-rhea")] mod rhea_select;
#[cfg(all(feature = "style-rhea", feature = "command"))] mod rhea_combobox;
#[cfg(all(feature = "style-rhea", feature = "command"))] mod rhea_command;
#[cfg(feature = "style-rhea")] mod rhea_dropdown_menu;
#[cfg(feature = "style-rhea")] mod rhea_separator;
#[cfg(feature = "style-rhea")] mod rhea_toggle;
#[cfg(feature = "style-rhea")] mod rhea_tooltip;
#[cfg(feature = "style-rhea")] mod rhea_checkbox;
#[cfg(feature = "style-rhea")] mod rhea_radio_group;
#[cfg(feature = "style-rhea")] mod rhea_switch;
#[cfg(feature = "style-rhea")] mod rhea_field;
#[cfg(feature = "style-rhea")] mod rhea_table;
#[cfg(all(feature = "style-rhea", feature = "hover-card"))] mod rhea_hover_card;
#[cfg(all(feature = "style-rhea", feature = "dialog"))] mod rhea_dialog;
#[cfg(all(feature = "style-rhea", feature = "dialog"))] mod rhea_alert_dialog;
#[cfg(all(feature = "style-rhea", feature = "dialog"))] mod rhea_sheet;
#[cfg(all(feature = "style-rhea", feature = "dialog"))] mod rhea_popover;
#[cfg(all(feature = "style-rhea", feature = "alert"))] mod rhea_alert;
#[cfg(all(feature = "style-rhea", feature = "menubar"))] mod rhea_menubar;
#[cfg(all(feature = "style-rhea", feature = "navigation-menu"))] mod rhea_navigation_menu;
#[cfg(all(feature = "style-rhea", feature = "badge"))] mod rhea_badge;
#[cfg(all(feature = "style-rhea", feature = "form"))] mod rhea_card;
#[cfg(all(feature = "style-rhea", feature = "form"))] mod rhea_item;
#[cfg(feature = "style-rhea")] mod rhea_slider;
#[cfg(all(feature = "style-rhea", feature = "disclosure"))] mod rhea_accordion;
#[cfg(all(feature = "style-rhea", feature = "notify"))] mod rhea_sonner;
#[cfg(all(feature = "style-rhea", feature = "skeleton"))] mod rhea_skeleton;
#[cfg(all(feature = "style-rhea", feature = "spinner"))] mod rhea_spinner;
#[cfg(feature = "style-rhea")] mod rhea_progress;
#[cfg(feature = "style-rhea")] mod rhea_tabs;
#[cfg(feature = "style-rhea")] mod rhea_resizable;
#[cfg(feature = "style-rhea")] mod rhea_button_group;
#[cfg(all(feature = "style-rhea", feature = "sidebar"))] mod rhea_sidebar;
#[cfg(feature = "disclosure")] mod ai_file_tree;

/// Writes the rules of `style` for `theme` into `sheet`. Their colours are
/// the style's core tokens, which the sheet is resolved with.
pub(crate) fn write(sheet: &mut Sheet, style: ShadcnStyle, theme: Theme) {
    let halves: &[(Half, Half)] = match style {
        #[cfg(feature = "style-vega")]
        ShadcnStyle::Vega => &[
            (vega_button::light, vega_button::dark),
            (vega_input::light, vega_input::dark),
            (vega_input_group::light, vega_input_group::dark),
            (vega_select::light, vega_select::dark),
            #[cfg(feature = "command")] (vega_combobox::light, vega_combobox::dark),
            #[cfg(feature = "command")] (vega_command::light, vega_command::dark),
            (vega_dropdown_menu::light, vega_dropdown_menu::dark),
            (vega_separator::light, vega_separator::dark),
            (vega_toggle::light, vega_toggle::dark),
            (vega_tooltip::light, vega_tooltip::dark),
            (vega_checkbox::light, vega_checkbox::dark),
            (vega_radio_group::light, vega_radio_group::dark),
            (vega_switch::light, vega_switch::dark),
            (vega_field::light, vega_field::dark),
            (vega_table::light, vega_table::dark),
            #[cfg(feature = "hover-card")] (vega_hover_card::light, vega_hover_card::dark),
            #[cfg(feature = "dialog")] (vega_dialog::light, vega_dialog::dark),
            #[cfg(feature = "dialog")] (vega_alert_dialog::light, vega_alert_dialog::dark),
            #[cfg(feature = "dialog")] (vega_sheet::light, vega_sheet::dark),
            #[cfg(feature = "dialog")] (vega_popover::light, vega_popover::dark),
            #[cfg(feature = "alert")] (vega_alert::light, vega_alert::dark),
            #[cfg(feature = "menubar")] (vega_menubar::light, vega_menubar::dark),
            #[cfg(feature = "navigation-menu")] (vega_navigation_menu::light, vega_navigation_menu::dark),
            #[cfg(feature = "badge")] (vega_badge::light, vega_badge::dark),
            #[cfg(feature = "form")] (vega_card::light, vega_card::dark),
            #[cfg(feature = "form")] (vega_item::light, vega_item::dark),
            (vega_slider::light, vega_slider::dark),
            #[cfg(feature = "disclosure")] (vega_accordion::light, vega_accordion::dark),
            #[cfg(feature = "notify")] (vega_sonner::light, vega_sonner::dark),
            #[cfg(feature = "skeleton")] (vega_skeleton::light, vega_skeleton::dark),
            #[cfg(feature = "spinner")] (vega_spinner::light, vega_spinner::dark),
            (vega_progress::light, vega_progress::dark),
            (vega_tabs::light, vega_tabs::dark),
            (vega_resizable::light, vega_resizable::dark),
            (vega_button_group::light, vega_button_group::dark),
            #[cfg(feature = "sidebar")] (vega_sidebar::light, vega_sidebar::dark),
        ],
        #[cfg(feature = "style-nova")]
        ShadcnStyle::Nova => &[
            (nova_button::light, nova_button::dark),
            (nova_input::light, nova_input::dark),
            (nova_input_group::light, nova_input_group::dark),
            (nova_select::light, nova_select::dark),
            #[cfg(feature = "command")] (nova_combobox::light, nova_combobox::dark),
            #[cfg(feature = "command")] (nova_command::light, nova_command::dark),
            (nova_dropdown_menu::light, nova_dropdown_menu::dark),
            (nova_separator::light, nova_separator::dark),
            (nova_toggle::light, nova_toggle::dark),
            (nova_tooltip::light, nova_tooltip::dark),
            (nova_checkbox::light, nova_checkbox::dark),
            (nova_radio_group::light, nova_radio_group::dark),
            (nova_switch::light, nova_switch::dark),
            (nova_field::light, nova_field::dark),
            (nova_table::light, nova_table::dark),
            #[cfg(feature = "hover-card")] (nova_hover_card::light, nova_hover_card::dark),
            #[cfg(feature = "dialog")] (nova_dialog::light, nova_dialog::dark),
            #[cfg(feature = "dialog")] (nova_alert_dialog::light, nova_alert_dialog::dark),
            #[cfg(feature = "dialog")] (nova_sheet::light, nova_sheet::dark),
            #[cfg(feature = "dialog")] (nova_popover::light, nova_popover::dark),
            #[cfg(feature = "alert")] (nova_alert::light, nova_alert::dark),
            #[cfg(feature = "menubar")] (nova_menubar::light, nova_menubar::dark),
            #[cfg(feature = "navigation-menu")] (nova_navigation_menu::light, nova_navigation_menu::dark),
            #[cfg(feature = "badge")] (nova_badge::light, nova_badge::dark),
            #[cfg(feature = "form")] (nova_card::light, nova_card::dark),
            #[cfg(feature = "form")] (nova_item::light, nova_item::dark),
            (nova_slider::light, nova_slider::dark),
            #[cfg(feature = "disclosure")] (nova_accordion::light, nova_accordion::dark),
            #[cfg(feature = "notify")] (nova_sonner::light, nova_sonner::dark),
            #[cfg(feature = "skeleton")] (nova_skeleton::light, nova_skeleton::dark),
            #[cfg(feature = "spinner")] (nova_spinner::light, nova_spinner::dark),
            (nova_progress::light, nova_progress::dark),
            (nova_tabs::light, nova_tabs::dark),
            (nova_resizable::light, nova_resizable::dark),
            (nova_button_group::light, nova_button_group::dark),
            #[cfg(feature = "sidebar")] (nova_sidebar::light, nova_sidebar::dark),
        ],
        #[cfg(feature = "style-maia")]
        ShadcnStyle::Maia => &[
            (maia_button::light, maia_button::dark),
            (maia_input::light, maia_input::dark),
            (maia_input_group::light, maia_input_group::dark),
            (maia_select::light, maia_select::dark),
            #[cfg(feature = "command")] (maia_combobox::light, maia_combobox::dark),
            #[cfg(feature = "command")] (maia_command::light, maia_command::dark),
            (maia_dropdown_menu::light, maia_dropdown_menu::dark),
            (maia_separator::light, maia_separator::dark),
            (maia_toggle::light, maia_toggle::dark),
            (maia_tooltip::light, maia_tooltip::dark),
            (maia_checkbox::light, maia_checkbox::dark),
            (maia_radio_group::light, maia_radio_group::dark),
            (maia_switch::light, maia_switch::dark),
            (maia_field::light, maia_field::dark),
            (maia_table::light, maia_table::dark),
            #[cfg(feature = "hover-card")] (maia_hover_card::light, maia_hover_card::dark),
            #[cfg(feature = "dialog")] (maia_dialog::light, maia_dialog::dark),
            #[cfg(feature = "dialog")] (maia_alert_dialog::light, maia_alert_dialog::dark),
            #[cfg(feature = "dialog")] (maia_sheet::light, maia_sheet::dark),
            #[cfg(feature = "dialog")] (maia_popover::light, maia_popover::dark),
            #[cfg(feature = "alert")] (maia_alert::light, maia_alert::dark),
            #[cfg(feature = "menubar")] (maia_menubar::light, maia_menubar::dark),
            #[cfg(feature = "navigation-menu")] (maia_navigation_menu::light, maia_navigation_menu::dark),
            #[cfg(feature = "badge")] (maia_badge::light, maia_badge::dark),
            #[cfg(feature = "form")] (maia_card::light, maia_card::dark),
            #[cfg(feature = "form")] (maia_item::light, maia_item::dark),
            (maia_slider::light, maia_slider::dark),
            #[cfg(feature = "disclosure")] (maia_accordion::light, maia_accordion::dark),
            #[cfg(feature = "notify")] (maia_sonner::light, maia_sonner::dark),
            #[cfg(feature = "skeleton")] (maia_skeleton::light, maia_skeleton::dark),
            #[cfg(feature = "spinner")] (maia_spinner::light, maia_spinner::dark),
            (maia_progress::light, maia_progress::dark),
            (maia_tabs::light, maia_tabs::dark),
            (maia_resizable::light, maia_resizable::dark),
            (maia_button_group::light, maia_button_group::dark),
            #[cfg(feature = "sidebar")] (maia_sidebar::light, maia_sidebar::dark),
        ],
        #[cfg(feature = "style-lyra")]
        ShadcnStyle::Lyra => &[
            (lyra_button::light, lyra_button::dark),
            (lyra_input::light, lyra_input::dark),
            (lyra_input_group::light, lyra_input_group::dark),
            (lyra_select::light, lyra_select::dark),
            #[cfg(feature = "command")] (lyra_combobox::light, lyra_combobox::dark),
            #[cfg(feature = "command")] (lyra_command::light, lyra_command::dark),
            (lyra_dropdown_menu::light, lyra_dropdown_menu::dark),
            (lyra_separator::light, lyra_separator::dark),
            (lyra_toggle::light, lyra_toggle::dark),
            (lyra_tooltip::light, lyra_tooltip::dark),
            (lyra_checkbox::light, lyra_checkbox::dark),
            (lyra_radio_group::light, lyra_radio_group::dark),
            (lyra_switch::light, lyra_switch::dark),
            (lyra_field::light, lyra_field::dark),
            (lyra_table::light, lyra_table::dark),
            #[cfg(feature = "hover-card")] (lyra_hover_card::light, lyra_hover_card::dark),
            #[cfg(feature = "dialog")] (lyra_dialog::light, lyra_dialog::dark),
            #[cfg(feature = "dialog")] (lyra_alert_dialog::light, lyra_alert_dialog::dark),
            #[cfg(feature = "dialog")] (lyra_sheet::light, lyra_sheet::dark),
            #[cfg(feature = "dialog")] (lyra_popover::light, lyra_popover::dark),
            #[cfg(feature = "alert")] (lyra_alert::light, lyra_alert::dark),
            #[cfg(feature = "menubar")] (lyra_menubar::light, lyra_menubar::dark),
            #[cfg(feature = "navigation-menu")] (lyra_navigation_menu::light, lyra_navigation_menu::dark),
            #[cfg(feature = "badge")] (lyra_badge::light, lyra_badge::dark),
            #[cfg(feature = "form")] (lyra_card::light, lyra_card::dark),
            #[cfg(feature = "form")] (lyra_item::light, lyra_item::dark),
            (lyra_slider::light, lyra_slider::dark),
            #[cfg(feature = "disclosure")] (lyra_accordion::light, lyra_accordion::dark),
            #[cfg(feature = "notify")] (lyra_sonner::light, lyra_sonner::dark),
            #[cfg(feature = "skeleton")] (lyra_skeleton::light, lyra_skeleton::dark),
            #[cfg(feature = "spinner")] (lyra_spinner::light, lyra_spinner::dark),
            (lyra_progress::light, lyra_progress::dark),
            (lyra_tabs::light, lyra_tabs::dark),
            (lyra_resizable::light, lyra_resizable::dark),
            (lyra_button_group::light, lyra_button_group::dark),
            #[cfg(feature = "sidebar")] (lyra_sidebar::light, lyra_sidebar::dark),
        ],
        #[cfg(feature = "style-mira")]
        ShadcnStyle::Mira => &[
            (mira_button::light, mira_button::dark),
            (mira_input::light, mira_input::dark),
            (mira_input_group::light, mira_input_group::dark),
            (mira_select::light, mira_select::dark),
            #[cfg(feature = "command")] (mira_combobox::light, mira_combobox::dark),
            #[cfg(feature = "command")] (mira_command::light, mira_command::dark),
            (mira_dropdown_menu::light, mira_dropdown_menu::dark),
            (mira_separator::light, mira_separator::dark),
            (mira_toggle::light, mira_toggle::dark),
            (mira_tooltip::light, mira_tooltip::dark),
            (mira_checkbox::light, mira_checkbox::dark),
            (mira_radio_group::light, mira_radio_group::dark),
            (mira_switch::light, mira_switch::dark),
            (mira_field::light, mira_field::dark),
            (mira_table::light, mira_table::dark),
            #[cfg(feature = "hover-card")] (mira_hover_card::light, mira_hover_card::dark),
            #[cfg(feature = "dialog")] (mira_dialog::light, mira_dialog::dark),
            #[cfg(feature = "dialog")] (mira_alert_dialog::light, mira_alert_dialog::dark),
            #[cfg(feature = "dialog")] (mira_sheet::light, mira_sheet::dark),
            #[cfg(feature = "dialog")] (mira_popover::light, mira_popover::dark),
            #[cfg(feature = "alert")] (mira_alert::light, mira_alert::dark),
            #[cfg(feature = "menubar")] (mira_menubar::light, mira_menubar::dark),
            #[cfg(feature = "navigation-menu")] (mira_navigation_menu::light, mira_navigation_menu::dark),
            #[cfg(feature = "badge")] (mira_badge::light, mira_badge::dark),
            #[cfg(feature = "form")] (mira_card::light, mira_card::dark),
            #[cfg(feature = "form")] (mira_item::light, mira_item::dark),
            (mira_slider::light, mira_slider::dark),
            #[cfg(feature = "disclosure")] (mira_accordion::light, mira_accordion::dark),
            #[cfg(feature = "notify")] (mira_sonner::light, mira_sonner::dark),
            #[cfg(feature = "skeleton")] (mira_skeleton::light, mira_skeleton::dark),
            #[cfg(feature = "spinner")] (mira_spinner::light, mira_spinner::dark),
            (mira_progress::light, mira_progress::dark),
            (mira_tabs::light, mira_tabs::dark),
            (mira_resizable::light, mira_resizable::dark),
            (mira_button_group::light, mira_button_group::dark),
            #[cfg(feature = "sidebar")] (mira_sidebar::light, mira_sidebar::dark),
        ],
        #[cfg(feature = "style-luma")]
        ShadcnStyle::Luma => &[
            (luma_button::light, luma_button::dark),
            (luma_input::light, luma_input::dark),
            (luma_input_group::light, luma_input_group::dark),
            (luma_select::light, luma_select::dark),
            #[cfg(feature = "command")] (luma_combobox::light, luma_combobox::dark),
            #[cfg(feature = "command")] (luma_command::light, luma_command::dark),
            (luma_dropdown_menu::light, luma_dropdown_menu::dark),
            (luma_separator::light, luma_separator::dark),
            (luma_toggle::light, luma_toggle::dark),
            (luma_tooltip::light, luma_tooltip::dark),
            (luma_checkbox::light, luma_checkbox::dark),
            (luma_radio_group::light, luma_radio_group::dark),
            (luma_switch::light, luma_switch::dark),
            (luma_field::light, luma_field::dark),
            (luma_table::light, luma_table::dark),
            #[cfg(feature = "hover-card")] (luma_hover_card::light, luma_hover_card::dark),
            #[cfg(feature = "dialog")] (luma_dialog::light, luma_dialog::dark),
            #[cfg(feature = "dialog")] (luma_alert_dialog::light, luma_alert_dialog::dark),
            #[cfg(feature = "dialog")] (luma_sheet::light, luma_sheet::dark),
            #[cfg(feature = "dialog")] (luma_popover::light, luma_popover::dark),
            #[cfg(feature = "alert")] (luma_alert::light, luma_alert::dark),
            #[cfg(feature = "menubar")] (luma_menubar::light, luma_menubar::dark),
            #[cfg(feature = "navigation-menu")] (luma_navigation_menu::light, luma_navigation_menu::dark),
            #[cfg(feature = "badge")] (luma_badge::light, luma_badge::dark),
            #[cfg(feature = "form")] (luma_card::light, luma_card::dark),
            #[cfg(feature = "form")] (luma_item::light, luma_item::dark),
            (luma_slider::light, luma_slider::dark),
            #[cfg(feature = "disclosure")] (luma_accordion::light, luma_accordion::dark),
            #[cfg(feature = "notify")] (luma_sonner::light, luma_sonner::dark),
            #[cfg(feature = "skeleton")] (luma_skeleton::light, luma_skeleton::dark),
            #[cfg(feature = "spinner")] (luma_spinner::light, luma_spinner::dark),
            (luma_progress::light, luma_progress::dark),
            (luma_tabs::light, luma_tabs::dark),
            (luma_resizable::light, luma_resizable::dark),
            (luma_button_group::light, luma_button_group::dark),
            #[cfg(feature = "sidebar")] (luma_sidebar::light, luma_sidebar::dark),
        ],
        #[cfg(feature = "style-sera")]
        ShadcnStyle::Sera => &[
            (sera_button::light, sera_button::dark),
            (sera_input::light, sera_input::dark),
            (sera_input_group::light, sera_input_group::dark),
            (sera_select::light, sera_select::dark),
            #[cfg(feature = "command")] (sera_combobox::light, sera_combobox::dark),
            #[cfg(feature = "command")] (sera_command::light, sera_command::dark),
            (sera_dropdown_menu::light, sera_dropdown_menu::dark),
            (sera_separator::light, sera_separator::dark),
            (sera_toggle::light, sera_toggle::dark),
            (sera_tooltip::light, sera_tooltip::dark),
            (sera_checkbox::light, sera_checkbox::dark),
            (sera_radio_group::light, sera_radio_group::dark),
            (sera_switch::light, sera_switch::dark),
            (sera_field::light, sera_field::dark),
            (sera_table::light, sera_table::dark),
            #[cfg(feature = "hover-card")] (sera_hover_card::light, sera_hover_card::dark),
            #[cfg(feature = "dialog")] (sera_dialog::light, sera_dialog::dark),
            #[cfg(feature = "dialog")] (sera_alert_dialog::light, sera_alert_dialog::dark),
            #[cfg(feature = "dialog")] (sera_sheet::light, sera_sheet::dark),
            #[cfg(feature = "dialog")] (sera_popover::light, sera_popover::dark),
            #[cfg(feature = "alert")] (sera_alert::light, sera_alert::dark),
            #[cfg(feature = "menubar")] (sera_menubar::light, sera_menubar::dark),
            #[cfg(feature = "navigation-menu")] (sera_navigation_menu::light, sera_navigation_menu::dark),
            #[cfg(feature = "badge")] (sera_badge::light, sera_badge::dark),
            #[cfg(feature = "form")] (sera_card::light, sera_card::dark),
            #[cfg(feature = "form")] (sera_item::light, sera_item::dark),
            (sera_slider::light, sera_slider::dark),
            #[cfg(feature = "disclosure")] (sera_accordion::light, sera_accordion::dark),
            #[cfg(feature = "notify")] (sera_sonner::light, sera_sonner::dark),
            #[cfg(feature = "skeleton")] (sera_skeleton::light, sera_skeleton::dark),
            #[cfg(feature = "spinner")] (sera_spinner::light, sera_spinner::dark),
            (sera_progress::light, sera_progress::dark),
            (sera_tabs::light, sera_tabs::dark),
            (sera_resizable::light, sera_resizable::dark),
            (sera_button_group::light, sera_button_group::dark),
            #[cfg(feature = "sidebar")] (sera_sidebar::light, sera_sidebar::dark),
        ],
        #[cfg(feature = "style-rhea")]
        ShadcnStyle::Rhea => &[
            (rhea_button::light, rhea_button::dark),
            (rhea_input::light, rhea_input::dark),
            (rhea_input_group::light, rhea_input_group::dark),
            (rhea_select::light, rhea_select::dark),
            #[cfg(feature = "command")] (rhea_combobox::light, rhea_combobox::dark),
            #[cfg(feature = "command")] (rhea_command::light, rhea_command::dark),
            (rhea_dropdown_menu::light, rhea_dropdown_menu::dark),
            (rhea_separator::light, rhea_separator::dark),
            (rhea_toggle::light, rhea_toggle::dark),
            (rhea_tooltip::light, rhea_tooltip::dark),
            (rhea_checkbox::light, rhea_checkbox::dark),
            (rhea_radio_group::light, rhea_radio_group::dark),
            (rhea_switch::light, rhea_switch::dark),
            (rhea_field::light, rhea_field::dark),
            (rhea_table::light, rhea_table::dark),
            #[cfg(feature = "hover-card")] (rhea_hover_card::light, rhea_hover_card::dark),
            #[cfg(feature = "dialog")] (rhea_dialog::light, rhea_dialog::dark),
            #[cfg(feature = "dialog")] (rhea_alert_dialog::light, rhea_alert_dialog::dark),
            #[cfg(feature = "dialog")] (rhea_sheet::light, rhea_sheet::dark),
            #[cfg(feature = "dialog")] (rhea_popover::light, rhea_popover::dark),
            #[cfg(feature = "alert")] (rhea_alert::light, rhea_alert::dark),
            #[cfg(feature = "menubar")] (rhea_menubar::light, rhea_menubar::dark),
            #[cfg(feature = "navigation-menu")] (rhea_navigation_menu::light, rhea_navigation_menu::dark),
            #[cfg(feature = "badge")] (rhea_badge::light, rhea_badge::dark),
            #[cfg(feature = "form")] (rhea_card::light, rhea_card::dark),
            #[cfg(feature = "form")] (rhea_item::light, rhea_item::dark),
            (rhea_slider::light, rhea_slider::dark),
            #[cfg(feature = "disclosure")] (rhea_accordion::light, rhea_accordion::dark),
            #[cfg(feature = "notify")] (rhea_sonner::light, rhea_sonner::dark),
            #[cfg(feature = "skeleton")] (rhea_skeleton::light, rhea_skeleton::dark),
            #[cfg(feature = "spinner")] (rhea_spinner::light, rhea_spinner::dark),
            (rhea_progress::light, rhea_progress::dark),
            (rhea_tabs::light, rhea_tabs::dark),
            (rhea_resizable::light, rhea_resizable::dark),
            (rhea_button_group::light, rhea_button_group::dark),
            #[cfg(feature = "sidebar")] (rhea_sidebar::light, rhea_sidebar::dark),
        ],
    };
    let shared: &[(Half, Half)] = &[
        #[cfg(feature = "disclosure")] (ai_file_tree::light, ai_file_tree::dark),
    ];
    for (light, dark) in halves.iter().chain(shared) {
        match theme {
            Theme::Light => light(sheet),
            Theme::Dark => dark(sheet),
        }
    }
}
