//! The shadcn preset's [`Look`]: each section filled from the tokens the way
//! shadcn draws it, and the widgets' sheet.

use std::time::Duration;

use egui::{Color32, FontFamily, Theme};

use crate::contract::{
    Arrow, BarReveal, CheckboxLook, CheckboxMetrics, Colors, EdgeFade, Em, Entry, GroupEnd,
    InlineCode, InputLook, InputMetrics, KbdLook, Keyed, KindMotion, LinkFocus, Look, MenuLook,
    Metrics, MotionLook, MountLook, Padding, Points, ProgressLook, RadioLook, RadioMetrics, Radius,
    RichTextLook, ScrollLook, SelectLook, Selection, Size, SliderLook, SliderMetrics, States,
    SwitchLook, SwitchMetrics, TableLook, TextSize, TooltipLook, Units,
};
use crate::overlay::Distance;
use crate::theme::{Shadcn, Tokens, size};
use crate::{Faces, Opacity, TextSpec, Weight};

/// Colours with no border.
fn flat(fill: Color32, text: Color32) -> Colors {
    Colors {
        fill,
        border: Color32::TRANSPARENT,
        text,
    }
}

/// `units` of the tokens' spacing, in points.
fn pts(t: &Tokens, units: f32) -> Points {
    Points::new(t.points(Units::new(units)))
}

/// The text size of the `xs` control size.
fn xs_text(t: &Tokens) -> Option<TextSize> {
    Some(t.text.xs)
}

impl Shadcn {
    /// Every section filled from `tokens` the way shadcn draws it, in the
    /// tokens' theme, and the widgets' look in the sheet: the generated
    /// sheets of the tokens' style and the recorded exceptions.
    pub fn look(tokens: &Tokens) -> Look {
        let t = tokens;
        let text = t.text_role();
        let menu = Self::menu(t);
        let motion = Self::motion();
        #[cfg(any(
            feature = "badge",
            feature = "hover-card",
            feature = "notify",
            feature = "spinner"
        ))]
        let base = crate::contract::Base {
            tokens: t,
            #[cfg(feature = "notify")]
            text: &text,
            #[cfg(any(feature = "hover-card", feature = "notify"))]
            menu: &menu,
            #[cfg(feature = "hover-card")]
            motion: &motion,
        };
        let fonts = t
            .font
            .as_ref()
            .map(crate::theme::FontSet::inserts)
            .unwrap_or_default();
        #[cfg(feature = "badge")]
        let badge = Self::badge(t, &base);
        #[cfg(feature = "disclosure")]
        let disclosure = crate::owned::disclosure::Look::shadcn();
        #[cfg(feature = "hover-card")]
        let hover_card = Self::hover_card(&base);
        #[cfg(feature = "markdown")]
        let markdown = crate::owned::markdown::Typeset::default();
        #[cfg(feature = "navigation-menu")]
        let navigation_menu = crate::owned::navigation_menu::Look::default();
        #[cfg(feature = "notify")]
        let notify = Self::notify(t, &base);
        #[cfg(feature = "skeleton")]
        let skeleton = crate::owned::skeleton::Look::shadcn();
        #[cfg(feature = "spinner")]
        let spinner = crate::owned::spinner::Look::from_base(&base);
        let label_text = Self::label_text(t);
        let mut look = Look {
            text,
            faces: t
                .font
                .as_ref()
                .map_or_else(Faces::egui_regular, crate::theme::FontSet::declared),
            checkbox: Self::checkbox(t, label_text.clone()),
            radio: Self::radio(t, label_text.clone()),
            switch: Self::switch(t, label_text),
            slider: Self::slider(t),
            progress: Self::progress(t),
            select: Self::select(t),
            menu,
            tooltip: Self::tooltip(),
            kbd: Self::kbd(t),
            mount: Self::mount(t),
            rich: Self::rich(t),
            input: Self::input(t),
            selection: Selection::browser(),
            scroll: Self::scroll(t),
            table: Self::table(),
            // shadcn's overlays are `bg-black/50`; with no backdrop blur (#40) the
            // scrim alone separates a dialog from the page, so it is darker.
            scrim: Color32::from_black_alpha(204),
            motion,
            tokens: t.clone(),
            sheet: crate::sheet::Sheet::new(),
            fonts,
            #[cfg(feature = "badge")]
            badge,
            #[cfg(feature = "disclosure")]
            disclosure,
            #[cfg(feature = "hover-card")]
            hover_card,
            #[cfg(feature = "markdown")]
            markdown,
            #[cfg(feature = "navigation-menu")]
            navigation_menu,
            #[cfg(feature = "notify")]
            notify,
            #[cfg(feature = "skeleton")]
            skeleton,
            #[cfg(feature = "spinner")]
            spinner,
        };
        write_look(&mut look);
        look
    }

    /// The text of the label beside a checkbox, radio button or switch.
    fn label_text(t: &Tokens) -> TextSpec {
        let label_text = t.text_role_at(t.label_weight);
        // Sera's label is `peer-data-[slot=checkbox]:text-sm`
        // (`style-sera.css` 781), a step over its controls' `text-xs`.
        #[cfg(feature = "style-sera")]
        if t.shadcn_style == crate::theme::ShadcnStyle::Sera {
            return TextSpec {
                size: t.text.sm.size.into(),
                line_height: t.text.sm.line_height.into(),
                ..label_text
            };
        }
        label_text
    }

    fn checkbox(t: &Tokens, label: TextSpec) -> CheckboxLook {
        let box_at = |gap: Option<Points>, text| CheckboxMetrics { gap, text };
        CheckboxLook {
            sizes: Keyed::new(Size::DEFAULT, box_at(None, None))
                .with(size::SM, box_at(Some(pts(t, 1.5)), None))
                .with(size::XS, box_at(Some(pts(t, 1.5)), xs_text(t))),
            text: Some(label),
        }
    }

    fn radio(t: &Tokens, label: TextSpec) -> RadioLook {
        let circle = |gap: Option<Points>, text| RadioMetrics { gap, text };
        RadioLook {
            sizes: Keyed::new(Size::DEFAULT, circle(None, None))
                .with(size::SM, circle(Some(pts(t, 1.5)), None))
                .with(size::XS, circle(Some(pts(t, 1.5)), xs_text(t))),
            text: Some(label),
        }
    }

    fn switch(t: &Tokens, label: TextSpec) -> SwitchLook {
        let switch_at = |text| SwitchMetrics { text };
        SwitchLook {
            sizes: Keyed::new(Size::DEFAULT, switch_at(None))
                .with(size::SM, switch_at(None))
                .with(size::XS, switch_at(xs_text(t))),
            gap: None,
            text: Some(label),
            slide: Duration::from_millis(150),
        }
    }

    fn slider(t: &Tokens) -> SliderLook {
        let u = |units: f32| t.points(Units::new(units));
        let slider_at = |track_height: f32,
                         thumb_size: f32,
                         text: Option<TextSize>,
                         header_gap: f32| SliderMetrics {
            track_height: Points::new(track_height),
            thumb_size: Points::new(thumb_size),
            radius: t.slider_radius,
            text,
            header_gap: Points::new(header_gap),
        };
        let track = t.points(t.slider_track);
        let thumb = t.points(t.slider_thumb);
        SliderLook {
            sizes: Keyed::new(Size::DEFAULT, slider_at(track, thumb, None, 8.0))
                .with(
                    size::SM,
                    slider_at(track.min(u(1.0)), thumb - u(0.5), None, u(1.5)),
                )
                .with(
                    size::XS,
                    slider_at(track.min(u(0.75)), thumb - u(1.0), xs_text(t), u(1.0)),
                ),
            label: States::still(flat(Color32::TRANSPARENT, t.foreground), t.background),
            readout: States::still(flat(Color32::TRANSPARENT, t.muted_foreground), t.background),
        }
    }

    fn progress(t: &Tokens) -> ProgressLook {
        ProgressLook {
            radius: Radius::Full,
            range: flat(t.primary, t.primary_foreground),
        }
    }

    fn input(t: &Tokens) -> InputLook {
        let field_at = |text| InputMetrics { text };
        InputLook {
            sizes: Keyed::new(Size::DEFAULT, field_at(None))
                .with(size::SM, field_at(None))
                .with(size::XS, field_at(xs_text(t))),
            // input.tsx: `placeholder:text-muted-foreground`.
            placeholder: Some(t.muted_foreground),
        }
    }

    /// shadcn's `animate-in` (150 ms) for popovers, dropdown menus and
    /// selects: `zoom-in-95 slide-in-from-*-2`. dialog::Content:
    /// `zoom-in-95 duration-200`. SheetContent: `slide-in-from-*`,
    /// `ease-in-out`, 500 ms open and 300 ms close.
    fn motion() -> MotionLook {
        let animate = KindMotion {
            entry: Entry::Pop,
            enter: Duration::from_millis(150),
            exit: Duration::from_millis(150),
            easing: crate::Easing::Default,
        };
        MotionLook {
            popover: animate,
            menu: animate,
            tooltip: KindMotion {
                entry: Entry::Zoom,
                ..animate
            },
            dialog: KindMotion {
                entry: Entry::Zoom,
                enter: Duration::from_millis(200),
                exit: Duration::from_millis(200),
                easing: crate::Easing::Default,
            },
            sheet: KindMotion {
                entry: Entry::Slide,
                enter: Duration::from_millis(500),
                exit: Duration::from_millis(300),
                easing: crate::Easing::InOut,
            },
        }
    }

    fn select(t: &Tokens) -> SelectLook {
        let control = Metrics {
            height: Points::new(t.control_height()),
            padding_x: Points::new(t.points(t.button_padding.x)),
            gap: Points::new(t.points(t.control_gap)),
            radius: t.radius_control(),
            text: None,
        };
        let small = |m: Metrics| Metrics {
            height: m.height - pts(t, 1.0),
            padding_x: m.padding_x - pts(t, 1.0),
            gap: m.gap.min(pts(t, 1.5)),
            radius: t.radius_control_small(),
            ..m
        };
        let tiny = |m: Metrics| Metrics {
            height: m.height - pts(t, 3.0),
            padding_x: m.padding_x - pts(t, 2.0),
            gap: m.gap.min(pts(t, 1.0)),
            radius: t.radius_control_small(),
            text: xs_text(t),
        };
        SelectLook {
            sizes: Keyed::new(Size::DEFAULT, control)
                .with(size::SM, small(control))
                .with(size::XS, tiny(control)),
            chevron: Points::new(16.0),
            chevron_opacity: Opacity::new(0.5),
        }
    }

    /// shadcn's DropdownMenu: items `px-2 py-1.5` and a `text-xs`
    /// shortcut. The look is the generated sheet's.
    fn menu(t: &Tokens) -> MenuLook {
        MenuLook {
            item_padding: Padding::new(
                Points::new(t.points(t.item_padding.x)),
                Points::new(t.points(t.item_padding.y)),
            ),
            gap: Distance::new(4.0),
            text: None,
            shortcut_text: TextSpec {
                size: 12.0,
                line_height: 16.0,
                family: FontFamily::Proportional,
                weight: Weight::Normal,
            },
        }
    }

    /// shadcn's typography: a link is `font-medium text-primary underline`,
    /// inline code `rounded bg-muted px-[0.3rem] py-[0.2rem] font-mono text-sm`.
    fn rich(t: &Tokens) -> RichTextLook {
        RichTextLook {
            link: t.primary,
            link_underline: None,
            link_weight: Weight::Medium,
            link_focus: LinkFocus {
                ring: t.focus(),
                offset: Distance::ZERO,
                radius: Em::new(0.125),
            },
            code: InlineCode {
                fill: t.muted,
                radius: t.radius_sm(),
                padding_x: Points::new(4.8),
                padding_y: Points::new(3.2),
                size: Em::new(0.875),
            },
        }
    }

    /// shadcn's TooltipContent: a 10 pt arrow, flush with the trigger. The
    /// delay is deliberately not shadcn's 0 ms, which assumes tooltips are
    /// rare (desktop apps use them densely); the grace is Radix's
    /// `skipDelayDuration`.
    fn tooltip() -> TooltipLook {
        TooltipLook {
            arrow: Some(Arrow {
                size: Points::new(10.0),
            }),
            gap: Distance::new(0.0),
            delay: Duration::from_millis(300),
            grace: Duration::from_millis(300),
        }
    }

    /// shadcn's Kbd: `bg-muted text-muted-foreground h-5 min-w-5 rounded-sm
    /// px-1 text-xs font-medium`, and inside a tooltip `bg-background/20
    /// text-background` (`/10` in the dark theme).
    fn kbd(t: &Tokens) -> KbdLook {
        KbdLook {
            page: flat(t.muted, t.muted_foreground),
            tooltip: flat(
                if t.theme == Theme::Dark {
                    t.background_10()
                } else {
                    t.background_20()
                },
                t.background,
            ),
            border_width: Points::ZERO,
            radius: t.radius_sm(),
            padding_x: Points::new(4.0),
            height: Points::new(20.0),
            text: Some(TextSpec {
                size: 12.0,
                line_height: 16.0,
                family: FontFamily::Proportional,
                weight: t.control_weight,
            }),
        }
    }

    /// A captioned mount: `text-muted-foreground` above `border rounded-md
    /// p-4`, as the docs page's examples were rendered for the pick.
    fn mount(t: &Tokens) -> MountLook {
        MountLook {
            caption: t.muted_foreground,
            caption_text: None,
            gap: Points::new(6.0),
            border: t.border,
            border_width: Points::new(1.0),
            radius: t.radius_md(),
            padding: Points::new(16.0),
            bare_padding: Points::new(8.0),
            selected_ring: t.primary,
        }
    }

    /// shadcn's ScrollArea: `w-2.5` bar, `bg-border` `rounded-full` thumb;
    /// Radix's keeps its thumb at least 18 px long.
    fn scroll(t: &Tokens) -> ScrollLook {
        ScrollLook {
            width: Points::new(10.0),
            reveal: BarReveal::HOVER,
            thumb: t.border,
            thumb_hover: t.border,
            thumb_active: t.border,
            track: Color32::TRANSPARENT,
            radius: Radius::Full,
            min_thumb_length: Points::new(18.0),
            fade: EdgeFade::OFF,
        }
    }

    /// shadcn's Table: `border-b` rows, none under the last; the stripes and
    /// groups are eggshell's own.
    fn table() -> TableLook {
        TableLook {
            group_text_size: Some(TextSize::new(Points::new(12.0), Points::new(16.0))),
            group_weight: Weight::Medium,
            group_end: GroupEnd::Gap(Points::new(12.0)),
        }
    }
}

/// Writes the widgets' look: the generated sheets of the tokens' style and
/// theme, eggshell's own rules around them, the recorded exceptions over
/// them, and the tokens' refinements over all of those.
fn write_look(look: &mut Look) {
    crate::owned::table::write_group_band(&mut look.sheet);
    crate::sheets::write(&mut look.sheet, look.tokens.shadcn_style, look.tokens.theme);
    crate::owned::input::write_field_sizes(&mut look.sheet);
    write_exceptions(look);
    #[cfg(feature = "disclosure")]
    {
        crate::owned::disclosure::write_exceptions(&mut look.sheet);
        crate::owned::disclosure::write_collapsible_exceptions(&mut look.sheet);
        crate::owned::disclosure::write_tree_exceptions(&mut look.sheet);
    }
    #[cfg(feature = "command")]
    crate::owned::command::write_exceptions(look);
    #[cfg(feature = "notify")]
    crate::owned::notify::write_exceptions(&look.notify, &mut look.sheet);
    #[cfg(feature = "alert")]
    crate::owned::alert::write_exceptions(&mut look.sheet, look.tokens.shadcn_style);
    #[cfg(feature = "menubar")]
    crate::owned::menubar::write_exceptions(&mut look.sheet, look.tokens.shadcn_style);
    #[cfg(feature = "navigation-menu")]
    crate::owned::navigation_menu::write_exceptions(&mut look.sheet, look.tokens.shadcn_style);
    #[cfg(feature = "badge")]
    crate::owned::badge::write_exceptions(&mut look.sheet, look.tokens.shadcn_style);
    #[cfg(feature = "form")]
    crate::owned::form::write_exceptions(&mut look.sheet);
    #[cfg(feature = "sidebar")]
    crate::owned::sidebar::write_exceptions(&mut look.sheet);
    #[cfg(feature = "markdown")]
    crate::owned::markdown::Typeset::default().write_rules(&mut look.sheet);
    look.tokens.refinements.write(&mut look.sheet);
}

/// Writes the recorded exceptions over the rules at the sheet's current
/// layer. The input's: the sizes other than the default keep their metrics.
/// The select's: a size the trigger's rules leave out keeps its metrics. The
/// tabs': the trigger's 1 px trim comes out of its padding, the sizes other
/// than the default keep their metrics, and wrapping lists keep their rows.
/// The menu's: an item of the default variant keeps the generated look. The
/// table's: its bands' borders, the last row's, a selected row's fill under
/// the pointer, stripes and the first column's inset. The splitter's: its hit
/// area, and the band and line it lights while hot (#53). The choice
/// controls': a radio's dot is centered in its circle, and a size their rules
/// leave out keeps its metrics.
fn write_exceptions(look: &mut Look) {
    #[cfg(feature = "style-nova")]
    crate::owned::button::write_exceptions(&mut look.sheet, look.tokens.shadcn_style);
    crate::owned::toggle::write_exceptions(&mut look.sheet);
    crate::owned::input::write_exceptions(&mut look.sheet, &look.input, look.tokens.shadcn_style);
    crate::owned::select::write_select_exceptions(&mut look.sheet, &look.select);
    crate::owned::tabs::write_exceptions(&mut look.sheet);
    crate::owned::menu::write_exceptions(&mut look.sheet, look.tokens.shadcn_style);
    crate::owned::slider::write_exceptions(&mut look.sheet, look.tokens.shadcn_style);
    crate::owned::table::write_exceptions(&mut look.sheet);
    crate::owned::splitter::write_exceptions(&mut look.sheet);
    crate::owned::field::write_exceptions(
        &mut look.sheet,
        (&look.checkbox, &look.radio, &look.switch),
    );
}
