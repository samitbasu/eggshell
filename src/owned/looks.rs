//! What the widgets' looks share.

#[cfg(any(feature = "badge", feature = "spinner"))]
use egui::{Context, Id};

#[cfg(any(feature = "badge", feature = "spinner"))]
/// The entry of `keyed` under `key`, reporting a key the look does not
/// define as core's own widgets do.
#[track_caller]
pub(crate) fn entry<'k, K: Ord + Copy + std::fmt::Debug, T>(
    ctx: &Context,
    keyed: &'k crate::contract::Keyed<K, T>,
    key: K,
) -> &'k T {
    if !keyed.keys().any(|defined| defined == key) {
        crate::report(
            ctx,
            crate::Problem::MissingLookEntry,
            Some(Id::NULL.with(("style-entry", format!("{key:?}")))),
            || format!("the look defines no {key:?}; drawing its default entry"),
        );
    }
    keyed.get(key)
}

#[cfg(any(feature = "command", feature = "hover-card", feature = "notify"))]
/// TODO(prose): the box a widget draws as `style`'s menus draw theirs: the popover's colours and shadow from the tokens, a 1 pt border, and the radius of the sheet's menu box.
#[derive(Clone, Copy)]
pub(crate) struct Popover {
    pub colors: crate::contract::Colors,
    pub border_width: f32,
    pub radius: u8,
    pub shadow: egui::Shadow,
}

#[cfg(any(feature = "command", feature = "hover-card", feature = "notify"))]
impl Popover {
    #[cfg(feature = "command")]
    pub(crate) fn of(look: &crate::Look) -> Self {
        let k = &look.tokens;
        Self {
            colors: crate::contract::Colors {
                fill: k.popover,
                border: k.border,
                text: k.popover_foreground,
            },
            border_width: 1.0,
            radius: menu_part(look, crate::owned::menu::Part::Content, &[])
                .paint_at(k.radius)
                .radius
                .nw,
            shadow: k.shadow_md,
        }
    }

    /// The box from the tokens alone, with [`radius`]'s corners.
    #[cfg(any(feature = "hover-card", feature = "notify"))]
    pub(crate) fn of_tokens(k: &crate::theme::Tokens) -> Self {
        Self {
            colors: crate::contract::Colors {
                fill: k.popover,
                border: k.border,
                text: k.popover_foreground,
            },
            border_width: 1.0,
            radius: radius(k),
            shadow: k.shadow_md,
        }
    }

    /// The box as a [`BoxLook`](crate::contract::BoxLook), the same in every
    /// state.
    #[cfg(feature = "hover-card")]
    pub(crate) fn look(&self) -> crate::contract::BoxLook {
        crate::contract::BoxLook::new(crate::contract::States::still(
            self.colors,
            self.colors.fill,
        ))
        .bordered(self.border_width)
        .shadowed(self.shadow)
    }
}

#[cfg(feature = "command")]
/// The classes `look`'s sheet gives the menu's `part` under `keys`.
pub(crate) fn menu_part(
    look: &crate::Look,
    part: crate::owned::menu::Part,
    keys: &[crate::sheet::Key],
) -> crate::Tw {
    look.sheet.resolve(part, keys, &look.tokens)
}

/// The generated menu's radius, from the tokens alone: `rounded-md`,
/// `rounded-lg` in Nova and Mira (`style-nova.css` 538, `style-mira.css`
/// 538), `rounded-none` in Lyra and Sera (`style-sera.css` 529),
/// `rounded-2xl` in Maia and Rhea (`style-maia.css` 539, `style-rhea.css`
/// 790) and `rounded-3xl` in Luma (`style-luma.css` 790).
#[cfg(any(feature = "hover-card", feature = "notify", feature = "skeleton"))]
pub(crate) fn radius(k: &crate::theme::Tokens) -> u8 {
    match k.shadcn_style {
        #[cfg(feature = "style-vega")]
        crate::theme::ShadcnStyle::Vega => k.radius_md(),
        #[cfg(feature = "style-nova")]
        crate::theme::ShadcnStyle::Nova => k.radius_lg(),
        #[cfg(feature = "style-maia")]
        crate::theme::ShadcnStyle::Maia => crate::contract::corner(k.radius.xl2()),
        #[cfg(feature = "style-lyra")]
        crate::theme::ShadcnStyle::Lyra => 0,
        #[cfg(feature = "style-mira")]
        crate::theme::ShadcnStyle::Mira => k.radius_lg(),
        #[cfg(feature = "style-luma")]
        crate::theme::ShadcnStyle::Luma => crate::contract::corner(k.radius.xl3()),
        #[cfg(feature = "style-sera")]
        crate::theme::ShadcnStyle::Sera => 0,
        #[cfg(feature = "style-rhea")]
        crate::theme::ShadcnStyle::Rhea => crate::contract::corner(k.radius.xl2()),
    }
}
