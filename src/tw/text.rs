//! Text classes. They are inherited by descendants (see [`TextClasses`]).

use egui::{Color32, FontFamily};

#[cfg(feature = "inspect")]
use super::Property;
use super::Tw;
use crate::contract::TextStep;
use crate::text::{
    FontSize, FontStyle, Leading, LineHeight, Numerals, TextAlign, TextCase, TextClasses,
    TextDecoration, TextSpec, Tracking, UserSelect, Weight, WhiteSpace,
};

/// The properties `after` sets differently from `before`.
#[cfg(feature = "inspect")]
fn changed_text(before: &TextClasses, after: &TextClasses) -> Vec<Property> {
    [
        (before.size != after.size, Property::TextSize),
        (
            before.line_height != after.line_height || before.leading != after.leading,
            Property::TextLineHeight,
        ),
        (before.family != after.family, Property::TextFamily),
        (before.weight != after.weight, Property::TextWeight),
        (before.color != after.color, Property::TextColor),
        (
            before.font_style != after.font_style,
            Property::TextFontStyle,
        ),
        (
            before.decoration != after.decoration,
            Property::TextDecoration,
        ),
        (
            before.white_space != after.white_space,
            Property::TextWhiteSpace,
        ),
        (before.align != after.align, Property::TextAlign),
        (before.tracking != after.tracking, Property::TextTracking),
        (before.case != after.case, Property::TextCase),
        (before.select != after.select, Property::TextSelect),
        (before.numerals != after.numerals, Property::TextNumerals),
    ]
    .into_iter()
    .filter_map(|(changed, property)| changed.then_some(property))
    .collect()
}

impl Tw {
    #[cfg_attr(feature = "inspect", track_caller)]
    fn texted(mut self, set: impl FnOnce(&mut TextClasses)) -> Self {
        let mut after = self.text.clone();
        set(&mut after);
        let before = std::mem::take(&mut self.text);
        #[cfg(feature = "inspect")]
        let changed = changed_text(&before, &after);
        self.text = self.lengths.keep(before, after, |text| {
            text.size.is_none_or(FontSize::is_finite)
                && text.line_height.is_none_or(LineHeight::is_finite)
                && text.leading.is_none_or(f32::is_finite)
        });
        #[cfg(feature = "inspect")]
        if self.lengths != super::Lengths::Rejected {
            self.note_all(changed);
        }
        self
    }
}

/// The text setters, on [`Tw`]: a table for
/// [`tw_setters`](super::table::tw_setters) and the rules' recorder.
macro_rules! text_table {
    ($($emit:ident)::+ $(, $mode:tt)*) => { $($emit)::+! { ($($mode),*)
        text_flags {
        font_normal, "`font-normal`.", FontNormal, |t| t.weight = Some(Weight::Normal);
        font_medium, "`font-medium`.", FontMedium, |t| t.weight = Some(Weight::Medium);
        font_semibold, "`font-semibold`.", FontSemibold, |t| t.weight = Some(Weight::SemiBold);
        font_bold, "`font-bold`.", FontBold, |t| t.weight = Some(Weight::Bold);
        italic, "`italic`.", Italic, |t| t.font_style = Some(FontStyle::Italic);
        not_italic, "`not-italic`.", NotItalic, |t| t.font_style = Some(FontStyle::Normal);
        underline, "`underline`.", Underline, |t| t.decoration = Some(TextDecoration::Underline);
        no_underline, "`no-underline`.", NoUnderline, |t| t.decoration = Some(TextDecoration::None);
        whitespace_nowrap, "`whitespace-nowrap`.", WhitespaceNowrap, |t| t.white_space = Some(WhiteSpace::NoWrap);
        whitespace_normal, "`whitespace-normal`.", WhitespaceNormal, |t| t.white_space = Some(WhiteSpace::Normal);
        text_left, "`text-left`.", TextLeft, |t| t.align = Some(TextAlign::Left);
        text_center, "`text-center`.", TextCenter, |t| t.align = Some(TextAlign::Center);
        text_right, "`text-right`.", TextRight, |t| t.align = Some(TextAlign::Right);
        uppercase, "`uppercase`.", Uppercase, |t| t.case = Some(TextCase::Upper);
        capitalize, "`capitalize`.", Capitalize, |t| t.case = Some(TextCase::Capitalize);
        normal_case, "`normal-case`.", NormalCase, |t| t.case = Some(TextCase::Normal);
        select_text, "`select-text`: selectable even inside a node that takes clicks or drags.", SelectText, |t| t.select = Some(UserSelect::Text);
        select_none, "`select-none`.", SelectNone, |t| t.select = Some(UserSelect::None);
        text_xs, "`text-xs`: the theme's smallest text, 12 points on 16 at Tailwind's scale.", TextXs, |t| t.step(TextStep::Xs);
        text_sm, "`text-sm`: the theme's small text, 14 points on 20 at Tailwind's scale.", TextSm, |t| t.step(TextStep::Sm);
        text_base, "`text-base`: the theme's body text, 16 points on 24 at Tailwind's scale.", TextBase, |t| t.step(TextStep::Base);
        text_lg, "`text-lg`: the theme's large text, 18 points on 28 at Tailwind's scale.", TextLg, |t| t.step(TextStep::Lg);
        leading_none, "`leading-none`: a line as tall as the text's size.", LeadingNone, |t| t.leading = Some(Leading::None.ratio());
        leading_tight, "`leading-tight`: lines 1.25 times the size.", LeadingTight, |t| t.leading = Some(Leading::Tight.ratio());
        leading_snug, "`leading-snug`: lines 1.375 times the size.", LeadingSnug, |t| t.leading = Some(Leading::Snug.ratio());
        leading_normal, "`leading-normal`: lines 1.5 times the size.", LeadingNormal, |t| t.leading = Some(Leading::Normal.ratio());
        leading_relaxed, "`leading-relaxed`: lines 1.625 times the size.", LeadingRelaxed, |t| t.leading = Some(Leading::Relaxed.ratio());
        leading_loose, "`leading-loose`: lines twice the size.", LeadingLoose, |t| t.leading = Some(Leading::Loose.ratio());
        tabular_nums, "`tabular-nums`: every digit as wide as the widest, so a number's width does not depend on its digits.", TabularNums, |t| t.numerals = Some(Numerals::Tabular);
        proportional_nums, "`proportional-nums`.", ProportionalNums, |t| t.numerals = Some(Numerals::Proportional);
        }
        methods {
    /// The text role: size, line height, family and weight.
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn role(self, spec: TextSpec) -> Self as Role({TextSpec}) {
        self.texted(|t| {
            t.size = Some(FontSize::Points(spec.size));
            t.line_height = Some(LineHeight::Points(spec.line_height));
            t.family = Some(spec.family);
            t.weight = Some(spec.weight);
        })
    }

    /// `text-[<n>px]`: the font size in points, off the theme's scale, as
    /// Tailwind's arbitrary `text-[0.625rem]` (10). The line height stays
    /// the inherited one unless [`leading_px`](Self::leading_px) sets it.
    ///
    /// ```
    /// use eggshell_ui::{Builder, tw};
    ///
    /// fn fine_print(b: &mut Builder<'_, '_, ()>) {
    ///     b.text(tw().text_px(11.0).leading_px(16.0), "Prices include tax.");
    /// }
    /// ```
    pub fn text_px(self, size: f32) -> Self as TextPx(Len) {
        self.texted(|t| t.size = Some(FontSize::Points(size)))
    }

    /// The line height in points, as an arbitrary Tailwind leading in
    /// pixels. A later step of the scale, as text_sm, sets its own.
    pub fn leading_px(self, height: f32) -> Self as LeadingPx(Len) {
        self.texted(|t| t.line_height = Some(LineHeight::Points(height)))
    }

    /// The line height as a multiple of the size, as the slash of Tailwind's
    /// text-xs/relaxed: text_xs().leading(Leading::Relaxed). Unlike the
    /// leading_* classes, which win whatever the order, a later size with
    /// its own line height (a step, a role, leading_px) replaces it, and a
    /// size alone (text_px) keeps the multiple.
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn leading(self, leading: Leading) -> Self as Leading([Leading]) {
        self.texted(|t| t.line_height = Some(LineHeight::Ratio(leading.ratio())))
    }

    /// `font-normal`, `font-medium`, `font-semibold` or `font-bold`.
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn font_weight(self, weight: Weight) -> Self as FontWeight([Weight]) {
        self.texted(|t| t.weight = Some(weight))
    }

    /// `text-<color>`.
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn text_color(self, color: impl Into<Color32>) -> Self as TextColor(Color) {
        self.texted(|t| t.color = Some(color.into()))
    }

    /// `font-<family>`: the family only, keeping the inherited size.
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn font(self, family: FontFamily) -> Self as Font({FontFamily}) {
        self.texted(|t| t.family = Some(family))
    }

    /// `tracking-*`.
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn tracking(self, tracking: Tracking) -> Self as Tracking([Tracking]) {
        self.texted(|t| t.tracking = Some(tracking))
    }


    /// `line-clamp-<lines>`: wraps over at most `lines` lines (at least one),
    /// the last ending with an ellipsis where the text overflows.
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn line_clamp(self, lines: u32) -> Self as LineClamp([u32]) {
        self.texted(|t| t.white_space = Some(WhiteSpace::Clamp(lines.max(1))))
    }

    /// `truncate`: no wrapping, an ellipsis at the end, and `overflow-hidden`
    /// so the node may shrink below its text.
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn truncate(self) -> Self as Truncate() {
        self.texted(|t| t.white_space = Some(WhiteSpace::Truncate))
            .overflow_x_hidden()
    }
        }
    } };
}

pub(crate) use text_table;

impl Tw {
    text_table!(super::table::tw_setters);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::{Points, TextScale, TextSize};
    use crate::text::TextStyle;
    use crate::tw::tw;
    use taffy::Overflow;

    fn base() -> TextStyle {
        TextStyle::new(
            TextSpec {
                size: 14.0,
                line_height: 18.0,
                family: FontFamily::Proportional,
                weight: Weight::Normal,
            },
            Color32::BLACK,
        )
    }

    fn resolved(tw: Tw) -> TextStyle {
        tw.text.over(&base(), &TextScale::default())
    }

    #[test]
    fn role_sets_size_line_height_and_family() {
        let spec = TextSpec {
            size: 48.0,
            line_height: 60.0,
            family: FontFamily::Monospace,
            weight: Weight::Normal,
        };
        assert_eq!(resolved(tw().role(spec.clone())).spec, spec);
    }

    #[test]
    fn font_changes_only_the_family() {
        let got = resolved(tw().font(FontFamily::Monospace));
        assert_eq!(got.spec.family, FontFamily::Monospace);
        assert_eq!((got.spec.size, got.spec.line_height), (14.0, 18.0));
    }

    #[test]
    fn font_after_role_wins_and_role_after_font_wins() {
        let role = TextSpec {
            size: 20.0,
            line_height: 24.0,
            family: FontFamily::Monospace,
            weight: Weight::Normal,
        };
        let name = FontFamily::Name("Bold".into());
        assert_eq!(
            resolved(tw().role(role.clone()).font(name.clone()))
                .spec
                .family,
            name
        );
        assert_eq!(
            resolved(tw().font(name).role(role.clone())).spec.family,
            role.family
        );
    }

    #[test]
    fn weight_classes_set_only_the_weight_and_a_role_resets_it() {
        let got = resolved(tw().font_semibold());
        assert_eq!(got.spec.weight, Weight::SemiBold);
        assert_eq!(got.spec.family, base().spec.family);
        for (class, weight) in [
            (tw().font_normal(), Weight::Normal),
            (tw().font_medium(), Weight::Medium),
            (tw().font_bold(), Weight::Bold),
            (tw().font_weight(Weight::SemiBold), Weight::SemiBold),
        ] {
            assert_eq!(resolved(class).spec.weight, weight);
        }
        let role = TextSpec {
            weight: Weight::Medium,
            ..base().spec
        };
        assert_eq!(
            resolved(tw().font_bold().role(role)).spec.weight,
            Weight::Medium
        );
    }

    #[test]
    fn text_px_and_leading_px_set_size_and_line_height_and_keep_family_and_weight() {
        let got = resolved(tw().font_bold().text_px(12.0).leading_px(16.0));
        assert_eq!((got.spec.size, got.spec.line_height), (12.0, 16.0));
        assert_eq!(got.spec.family, base().spec.family);
        assert_eq!(got.spec.weight, Weight::Bold);
        let got = resolved(tw().text_px(10.0));
        assert_eq!(
            (got.spec.size, got.spec.line_height),
            (10.0, base().spec.line_height),
            "a size alone keeps the inherited line height"
        );
    }

    #[test]
    fn a_step_of_the_scale_is_its_size_and_line_height_on_the_theme_s_scale() {
        let at = |size, line_height| TextSize::new(Points::new(size), Points::new(line_height));
        let scale = TextScale {
            xs: at(11.0, 15.0),
            sm: at(13.0, 17.0),
            base: at(17.0, 23.0),
            lg: at(19.0, 27.0),
        };
        for (classes, want) in [
            (tw().text_xs(), scale.xs),
            (tw().text_sm(), scale.sm),
            (tw().text_base(), scale.base),
            (tw().text_lg(), scale.lg),
        ] {
            let got = classes.text.over(&base(), &scale).spec;
            assert_eq!(
                (got.size, got.line_height),
                (f32::from(want.size), f32::from(want.line_height))
            );
        }
        let got = resolved(tw().text_sm());
        assert_eq!(
            (got.spec.size, got.spec.line_height),
            (14.0, 20.0),
            "Tailwind's scale by default"
        );
    }

    #[test]
    fn leading_is_the_line_height_as_a_multiple_of_the_size() {
        let got = resolved(tw().text_sm().leading_none());
        assert_eq!(got.spec.line_height, 14.0, "leading-none over text-sm");
        let got = resolved(tw().leading_normal().text_px(12.0).leading_px(16.0));
        assert_eq!(got.spec.line_height, 18.0, "it wins whatever the order");
        let got = resolved(tw().text_xs().leading(Leading::Relaxed));
        assert_eq!((got.spec.size, got.spec.line_height), (12.0, 19.5));
        let got = resolved(tw().text_xs().leading(Leading::Relaxed).text_px(10.0));
        assert_eq!(
            got.spec.line_height, 16.25,
            "a size alone keeps the multiple"
        );
        let merged = tw()
            .text_xs()
            .leading(Leading::Relaxed)
            .merge(tw().text_px(21.0).leading_px(28.0));
        assert_eq!(
            resolved(merged).spec.line_height,
            28.0,
            "a later size with its line height replaces it"
        );
        let got = resolved(tw().leading_none().text_xs().leading(Leading::Loose));
        assert_eq!(got.spec.line_height, 12.0, "`leading-*` still wins");
    }

    #[test]
    fn a_text_size_is_inherited_and_the_later_one_wins() {
        let scale = TextScale::default();
        let parent = resolved(tw().text_px(20.0).leading_px(28.0));
        let child = tw().italic().text.over(&parent, &scale).spec;
        assert_eq!((child.size, child.line_height), (20.0, 28.0));
        let merged = resolved(tw().text_xs().merge(tw().text_px(20.0).leading_px(28.0)));
        assert_eq!((merged.spec.size, merged.spec.line_height), (20.0, 28.0));
        let merged = resolved(tw().text_px(20.0).leading_px(28.0).merge(tw().text_xs()));
        assert_eq!((merged.spec.size, merged.spec.line_height), (12.0, 16.0));
        let kept = resolved(tw().text_xs().merge(tw().font_medium()));
        assert_eq!((kept.spec.size, kept.spec.line_height), (12.0, 16.0));
    }

    #[test]
    fn a_text_size_that_is_not_finite_is_rejected_and_the_last_one_stays() {
        let set = || tw().text_px(14.0).leading_px(20.0);
        for classes in [set().text_px(f32::NAN), set().leading_px(f32::INFINITY)] {
            assert_eq!(classes.lengths, super::super::Lengths::Rejected);
            let got = resolved(classes);
            assert_eq!((got.spec.size, got.spec.line_height), (14.0, 20.0));
        }
    }

    #[test]
    fn a_weight_is_inherited() {
        let parent = resolved(tw().font_medium());
        assert_eq!(
            tw().italic()
                .text
                .over(&parent, &TextScale::default())
                .spec
                .weight,
            Weight::Medium
        );
    }

    #[test]
    fn flags_and_values() {
        assert_eq!(resolved(tw().text_color(Color32::RED)).color, Color32::RED);
        assert_eq!(resolved(tw().italic()).font_style, FontStyle::Italic);
        assert_eq!(
            resolved(tw().italic().not_italic()).font_style,
            FontStyle::Normal
        );
        assert_eq!(
            resolved(tw().underline()).decoration,
            TextDecoration::Underline
        );
        assert_eq!(
            resolved(tw().underline().no_underline()).decoration,
            TextDecoration::None
        );
        assert_eq!(
            resolved(tw().whitespace_nowrap()).white_space,
            WhiteSpace::NoWrap
        );
        assert_eq!(
            resolved(tw().whitespace_nowrap().whitespace_normal()).white_space,
            WhiteSpace::Normal
        );
        assert_eq!(resolved(tw().text_center()).align, TextAlign::Center);
        assert_eq!(resolved(tw().text_right()).align, TextAlign::Right);
        assert_eq!(
            resolved(tw().text_center().text_left()).align,
            TextAlign::Left
        );
        assert_eq!(resolved(tw().uppercase()).case, TextCase::Upper);
        assert_eq!(resolved(tw().capitalize()).case, TextCase::Capitalize);
        assert_eq!(
            resolved(tw().uppercase().normal_case()).case,
            TextCase::Normal
        );
        assert_eq!(
            resolved(tw().tracking(Tracking::points(0.5))).tracking,
            Tracking::points(0.5)
        );
    }

    #[test]
    fn numerals_inherit_and_the_later_class_wins() {
        assert_eq!(resolved(tw()).numerals, Numerals::Proportional);
        assert_eq!(resolved(tw().tabular_nums()).numerals, Numerals::Tabular);
        assert_eq!(
            resolved(tw().tabular_nums().proportional_nums()).numerals,
            Numerals::Proportional
        );
        assert_eq!(
            resolved(tw().proportional_nums().tabular_nums()).numerals,
            Numerals::Tabular
        );
    }

    #[test]
    fn line_clamp_keeps_at_least_one_line() {
        assert_eq!(
            resolved(tw().line_clamp(3)).white_space,
            WhiteSpace::Clamp(3)
        );
        assert_eq!(
            resolved(tw().line_clamp(0)).white_space,
            WhiteSpace::Clamp(1)
        );
    }

    #[test]
    fn truncate_also_lets_the_node_shrink() {
        let truncated = tw().truncate();
        assert_eq!(
            resolved(truncated.clone()).white_space,
            WhiteSpace::Truncate
        );
        assert_eq!(truncated.taffy_style().overflow.x, Overflow::Hidden);
        assert_eq!(truncated.taffy_style().overflow.y, Overflow::Visible);
    }

    #[test]
    fn text_classes_leave_layout_alone() {
        let classes = tw()
            .role(base().spec)
            .text_color(Color32::RED)
            .italic()
            .text_center();
        assert_eq!(*classes.taffy_style(), *tw().taffy_style());
    }
}
