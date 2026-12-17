use std::time::Duration;

use egui::{Color32, FontFamily};

use super::value::{ColorOp, ColorToken, Shared, Spec, k};
use super::*;
use crate::contract::Units;
use crate::theme::ShadcnStyle;
use crate::tw::tw;
use crate::{Opacity, Progress};

fn tokens() -> Tokens {
    Tokens::light(ShadcnStyle::first_enabled())
}

/// A value to call a setter with, other than its default, so that the call
/// shows.
pub(super) trait Sample {
    fn sample() -> Self;
}

impl Sample for u16 {
    fn sample() -> Self {
        3
    }
}

impl Sample for i16 {
    fn sample() -> Self {
        -2
    }
}

impl Sample for u32 {
    fn sample() -> Self {
        2
    }
}

impl Sample for &'static str {
    fn sample() -> Self {
        "sample"
    }
}

impl Sample for Opacity {
    fn sample() -> Self {
        Opacity::new(0.5)
    }
}

impl Sample for Weight {
    fn sample() -> Self {
        Weight::Bold
    }
}

impl Sample for Tracking {
    fn sample() -> Self {
        Tracking::em(0.1)
    }
}

impl Sample for Size {
    fn sample() -> Self {
        Size("sm")
    }
}

impl Sample for Duration {
    fn sample() -> Self {
        Duration::from_millis(150)
    }
}

impl Sample for Aria {
    fn sample() -> Self {
        Aria::Invalid
    }
}

impl Sample for Reserve {
    fn sample() -> Self {
        Reserve::digits(4)
    }
}

impl Sample for Leading {
    fn sample() -> Self {
        Leading::Snug
    }
}

impl Sample for FontFamily {
    fn sample() -> Self {
        FontFamily::Monospace
    }
}

impl Sample for TextSpec {
    fn sample() -> Self {
        TextSpec {
            size: 13.0,
            line_height: 17.0,
            family: FontFamily::Monospace,
            weight: Weight::SemiBold,
        }
    }
}

/// `debug` without the Rust locations `inspect`'s origins hold: the
/// setters called here and the ones `apply` calls are on different lines.
fn without_locations(debug: String) -> String {
    let mut out = String::with_capacity(debug.len());
    let mut rest = debug.as_str();
    while let Some(at) = rest.find("Location {") {
        out.push_str(&rest[..at]);
        let end = rest[at..].find('}').expect("a location closes");
        rest = &rest[at + end + 1..];
    }
    out.push_str(rest);
    out
}

#[track_caller]
fn same_tw(setter: &str, direct: Tw, recorded: RuleTw) {
    let replayed = Rule::record(|_| recorded).apply(tw(), &tokens());
    assert_eq!(
        without_locations(format!("{replayed:?}")),
        without_locations(format!("{direct:?}")),
        "`{setter}` replays as it was called"
    );
}

#[track_caller]
fn same_paint(setter: &str, direct: Paint, recorded: RulePaint) {
    let replayed = recorded
        .settings
        .iter()
        .fold(Paint::default(), |p, s| state_paint(p, s, &tokens()));
    assert_eq!(replayed, direct, "`{setter}` replays as it was called");
}

#[track_caller]
fn same_box_state(setter: &str, direct: BoxState, recorded: RuleBoxState) {
    let replayed = recorded
        .settings
        .iter()
        .fold(BoxState::default(), |b, s| box_state(b, s, &tokens()));
    assert_eq!(replayed, direct, "`{setter}` replays as it was called");
}

crate::tw::layout_table!(
    rule_setters,
    sample,
    every_layout_setter_replays,
    (tw()),
    RuleTw,
    same_tw
);
crate::tw::grid_table!(
    rule_setters,
    sample,
    every_grid_setter_replays,
    (tw()),
    RuleTw,
    same_tw
);
crate::tw::paint_table!(
    rule_setters,
    sample,
    every_paint_setter_replays,
    (tw()),
    RuleTw,
    same_tw
);
crate::tw::text_table!(
    rule_setters,
    sample,
    every_text_setter_replays,
    (tw()),
    RuleTw,
    same_tw
);
crate::tw::node_table!(
    rule_setters,
    sample,
    every_node_setter_replays,
    (tw()),
    RuleTw,
    same_tw
);
crate::tw::behavior_table!(
    rule_setters,
    sample,
    every_behavior_setter_replays,
    (tw()),
    RuleTw,
    same_tw
);
crate::tw::facts_table!(
    rule_setters,
    sample,
    every_fact_setter_replays,
    (tw()),
    RuleTw,
    same_tw
);
crate::tw::state_paint_table!(
    rule_setters,
    sample,
    every_state_paint_setter_replays,
    (Paint::default()),
    RulePaint,
    same_paint
);
crate::tw::box_state_table!(
    rule_setters,
    sample,
    every_box_state_setter_replays,
    (BoxState::default()),
    RuleBoxState,
    same_box_state
);

#[test]
fn a_chain_replays_in_order_later_calls_winning() {
    same_tw(
        "a chain",
        tw().p(2.0)
            .flex()
            .p_px(5.0)
            .bg(Color32::RED)
            .bg(Color32::BLUE),
        RuleTw::default()
            .p(2.0)
            .flex()
            .p_px(5.0)
            .bg(Color32::RED)
            .bg(Color32::BLUE),
    );
}

#[test]
fn every_state_replays_with_the_paint_it_accumulates() {
    let paint = |p: Paint| p.bg(Color32::RED).ring(2.0).ring_color(Color32::BLUE);
    let recorded = |p: RulePaint| p.bg(Color32::RED).ring(2.0).ring_color(Color32::BLUE);
    let more = |p: Paint| p.underline();
    let recorded_more = |p: RulePaint| p.underline();
    same_tw(
        "every state",
        tw().group_hover(paint)
            .hover(paint)
            .hover(more)
            .focus_within(paint)
            .focus(paint)
            .highlighted(paint)
            .active(paint)
            .drag_accepts(paint)
            .drag_over(paint)
            .drag_lifted(paint),
        RuleTw::default()
            .group_hover(recorded)
            .hover(recorded)
            .hover(recorded_more)
            .focus_within(recorded)
            .focus(recorded)
            .highlighted(recorded)
            .active(recorded)
            .drag_accepts(recorded)
            .drag_over(recorded)
            .drag_lifted(recorded),
    );
}

#[test]
fn nested_rules_replay_inside_their_parent() {
    let glyph = Match::icon();
    let field = Match::slot("field");
    same_tw(
        "descendants, children, has and has_child",
        tw().descendants(glyph, |t| t.size(4.0).important())
            .children(glyph, |t| t.shrink_0().hover(|p| p.underline()))
            .has(field, |b| {
                b.px(2.0)
                    .grid_cols(2)
                    .bg(Color32::RED)
                    .hover(|s| s.bg(Color32::BLUE))
            })
            .has_child(field, |b| b.border(1.0)),
        RuleTw::default()
            .descendants(glyph, |t| t.size(4.0).important())
            .children(glyph, |t| t.shrink_0().hover(|p| p.underline()))
            .has(field, |b| {
                b.px(2.0)
                    .grid_cols(2)
                    .bg(Color32::RED)
                    .hover(|s| s.bg(Color32::BLUE))
            })
            .has_child(field, |b| b.border(1.0)),
    );
}

#[test]
fn a_rule_records_its_body_once() {
    let mut runs = 0;
    let rule = Rule::record(|t| {
        runs += 1;
        t.flex().gap(2.0)
    });
    let (one, other) = (rule.apply(tw(), &tokens()), rule.apply(tw(), &tokens()));
    assert_eq!(runs, 1);
    assert_eq!(format!("{one:?}"), format!("{other:?}"));
}

#[test]
fn a_token_is_read_when_the_rule_is_applied() {
    let rule = Rule::record(|t| {
        t.bg(k::input.gamma_multiply(Opacity::new(0.5)))
            .border_color(k::ring)
            .rounded_px(k::radius.xl2())
            .text_sm()
    });
    let mut tokens = tokens();
    tokens.input = Color32::from_rgb(1, 2, 3);
    tokens.ring = Color32::from_rgb(4, 5, 6);
    tokens.radius = crate::contract::RadiusScale::new(4.0);
    let applied = rule.apply(tw(), &tokens);
    let direct = tw()
        .bg(Color32::from_rgb(1, 2, 3).gamma_multiply(0.5))
        .border_color(Color32::from_rgb(4, 5, 6))
        .rounded_px(7.0)
        .text_sm();
    assert_eq!(
        without_locations(format!("{applied:?}")),
        without_locations(format!("{direct:?}"))
    );
    let other = rule.apply(tw(), &self::tokens());
    assert_ne!(
        other.paint_classes().background,
        applied.paint_classes().background,
        "the same rule follows other tokens"
    );
}

#[test]
fn ops_compute_from_their_values() {
    let k = tokens();
    let md = k.radius.md();
    let get = |value: Value<f32>| value.get(&k);
    assert_eq!(get(k::radius.md().scale(2.0)), md * 2.0);
    assert_eq!(get(k::radius.md().offset(-1.5)), md - 1.5);
    assert_eq!(get(k::radius.md().min(3.0)), md.min(3.0));
    assert_eq!(get(k::radius.md().max(100.0)), 100.0);
    assert_eq!(get(Value::from(7.6).corner()), 8.0);
    assert_eq!(get(k::radius_control), f32::from(k.radius_control()));
    assert_eq!(get(k::control_height), k.control_height());
    assert_eq!(get(k::button_padding_y), f32::from(k.button_padding.y));
    assert_eq!(
        k::accent
            .towards(k::foreground, Progress::new(0.05))
            .get(&k),
        k.accent.lerp_to_gamma(k.foreground, 0.05)
    );
    assert_eq!(k::control_text_size.get(&k), k.control_text_size());
    assert_eq!(k::control_shadow.get(&k), k.control_shadow());
    let (lg, sm) = (k.radius.lg(), k.radius.sm());
    assert_eq!(get(k::radius.lg().add(k::radius.sm())), lg + sm);
    assert_eq!(get(k::radius.lg().sub(k::radius.sm())), lg - sm);
    assert_eq!(
        get(k::radius.lg().mul(k::spacing)),
        lg * k.points(Units::new(1.0))
    );
    assert_eq!(get(k::radius.lg().div(k::radius.sm())), lg / sm);
    assert_eq!(get(k::points(3.5)), k.points(Units::new(3.5)));
    assert_eq!(get(k::text.sm.size()), k.text.sm.size);
    assert_eq!(get(k::text.sm.line_height()), k.text.sm.line_height);
    assert_eq!(get(k::focus.width), f32::from(k.focus().width));
    assert_eq!(k::focus.color.get(&k), k.focus().color);
    let faded = crate::contract::Colors {
        fill: k.input,
        border: Color32::WHITE,
        text: Color32::TRANSPARENT,
    }
    .faded_over(Opacity::new(0.5), k.background);
    let fade = |color: Value<Color32>| color.faded_over(Opacity::new(0.5), k::background).get(&k);
    assert_eq!(fade(k::input), faded.fill);
    assert_eq!(fade(Color32::WHITE.into()), faded.border);
    assert_eq!(fade(Color32::TRANSPARENT.into()), faded.text);
}

#[test]
fn equal_bodies_hash_equal_and_any_difference_shows() {
    let body = |t: RuleTw| {
        t.p(4.0)
            .bg(k::muted.gamma_multiply(Opacity::new(0.5)))
            .hover(|p| p.bg(k::muted))
    };
    let (one, same) = (Rule::record(body), Rule::record(body));
    assert_eq!(one, same);
    assert_eq!(one.content_hash(), same.content_hash());
    let others = [
        Rule::record(|t| {
            t.p(4.0)
                .bg(k::muted.gamma_multiply(Opacity::new(0.6)))
                .hover(|p| p.bg(k::muted))
        }),
        Rule::record(|t| {
            t.p(4.0)
                .bg(k::accent.gamma_multiply(Opacity::new(0.5)))
                .hover(|p| p.bg(k::muted))
        }),
        Rule::record(|t| {
            t.p_px(4.0)
                .bg(k::muted.gamma_multiply(Opacity::new(0.5)))
                .hover(|p| p.bg(k::muted))
        }),
        Rule::record(|t| {
            t.p(4.0)
                .bg(k::muted.gamma_multiply(Opacity::new(0.5)))
                .focus(|p| p.bg(k::muted))
        }),
        Rule::record(|t| {
            t.bg(k::muted.gamma_multiply(Opacity::new(0.5)))
                .p(4.0)
                .hover(|p| p.bg(k::muted))
        }),
    ];
    for other in &others {
        assert_ne!(*other, one);
        assert_ne!(other.content_hash(), one.content_hash(), "{other:?}");
    }
}

#[test]
fn a_literal_and_the_token_it_equals_are_different_rules() {
    let k = tokens();
    let literal = Rule::record(|t| t.bg(k.ring));
    let token = Rule::record(|t| t.bg(k::ring));
    assert_ne!(literal, token);
    assert_eq!(
        without_locations(format!("{:?}", literal.apply(tw(), &k))),
        without_locations(format!("{:?}", token.apply(tw(), &k))),
        "precondition: they give the same now"
    );
}

#[test]
fn a_static_value_equals_and_hashes_as_a_recorded_one() {
    const HALF_INPUT: Value<Color32> = Value(Spec::Op(Shared::Static(&ColorOp::Alpha(
        Value::token(ColorToken::Input),
        F32(0.5),
    ))));
    let recorded = k::input.gamma_multiply(Opacity::new(0.5));
    assert!(
        matches!(recorded.0, Spec::Op(Shared::Owned(_))),
        "precondition"
    );
    assert_eq!(HALF_INPUT, recorded);
    assert_eq!(content_hash(&HALF_INPUT), content_hash(&recorded));
}

#[test]
fn floats_compare_by_their_bits() {
    let zero = Rule::record(|t| t.p(0.0));
    let negative_zero = Rule::record(|t| t.p(-0.0));
    assert_ne!(zero, negative_zero);
    let nan = Rule::record(|t| t.p(f32::NAN));
    assert_eq!(
        nan,
        Rule::record(|t| t.p(f32::NAN)),
        "a NaN rule equals itself"
    );
}

#[test]
fn where_a_rule_was_written_is_not_part_of_it() {
    let one = Rule::record(|t| t.p(2.0).descendants(Match::icon(), |t| t.size(4.0)));
    let other = Rule::record(|t| {
        t.from("registry/styles/style-vega.css", 3, "p-2")
            .p(2.0)
            .descendants(Match::icon(), |t| t.size(4.0))
    });
    #[cfg(feature = "inspect")]
    assert_ne!(one.body.sources, other.body.sources, "precondition");
    assert_eq!(one, other);
    assert_eq!(one.content_hash(), other.content_hash());
}

static INPUT_ROOT: Table = crate::rule::rule_table! {
    from("style.css", 154, "bg-input/50")
        .bg(k.input.gamma_multiply(Opacity::new(0.5)))
    from("style.css", 154, "focus-visible:ring-ring/30 focus-visible:ring-3")
        .focus(|p| p.ring(3.0).ring_color(k.ring.gamma_multiply(Opacity::new(0.3))))
    from("style.css", 154, "h-8 rounded-md ring-black/10")
        .h(8.0)
        .rounded_px(k.radius.md().min(10.0))
        .ring(1.0).ring_color(Color32::BLACK.gamma_multiply(Opacity::new(0.1)))
    from("style.css", 154, "text-sm opacity-50 w-1/2")
        .text_sm()
        .opacity(Opacity::new(0.5))
        .w_frac(1.0, 2.0)
        .transition(Duration::from_millis(150))
        .important()
};

/// [`INPUT_ROOT`], recorded.
fn input_root() -> Rule {
    Rule::record(|t| {
        t.from("style.css", 154, "bg-input/50")
            .bg(k::input.gamma_multiply(Opacity::new(0.5)))
            .from(
                "style.css",
                154,
                "focus-visible:ring-ring/30 focus-visible:ring-3",
            )
            .focus(|p| {
                p.ring(3.0)
                    .ring_color(k::ring.gamma_multiply(Opacity::new(0.3)))
            })
            .from("style.css", 154, "h-8 rounded-md ring-black/10")
            .h(8.0)
            .rounded_px(k::radius.md().min(10.0))
            .ring(1.0)
            .ring_color(Value::from(Color32::BLACK).gamma_multiply(Opacity::new(0.1)))
            .from("style.css", 154, "text-sm opacity-50 w-1/2")
            .text_sm()
            .opacity(Opacity::new(0.5))
            .w_frac(1.0, 2.0)
            .transition(Duration::from_millis(150))
            .important()
    })
}

static NESTED: Table = crate::rule::rule_table! {
    from("style.css", 154, "[&_svg]:size-4 has-[>svg]:px-2")
        .descendants(Match::icon(), |t| t.size(4.0).shrink_0())
        .has_child(Match::any().with_slot("icon"), |b| b.px(2.0).hover(|s| s.bg(Color32::TRANSPARENT)))
};

/// [`NESTED`], recorded.
fn nested() -> Rule {
    Rule::record(|t| {
        t.from("style.css", 154, "[&_svg]:size-4 has-[>svg]:px-2")
            .descendants(Match::icon(), |t| t.size(4.0).shrink_0())
            .has_child(Match::any().with_slot("icon"), |b| {
                b.px(2.0).hover(|s| s.bg(Color32::TRANSPARENT))
            })
    })
}

static OPS: Table = crate::rule::rule_table! {
    from("style.css", 3, "ops")
        .bg(k.muted.faded_over(Opacity::new(0.5), k.background))
        .ring(k.focus().width).ring_color(k.focus().color)
        .h(k.text.sm.line_height().add(2.0).sub(k.points(1.0)))
        .w(k.text.sm.size().mul(2.0).div(k.control_height))
        .text_sm()
};

/// [`OPS`], recorded.
fn ops() -> Rule {
    Rule::record(|t| {
        t.from("style.css", 3, "ops")
            .bg(k::muted.faded_over(Opacity::new(0.5), k::background))
            .ring(&k::focus.width)
            .ring_color(&k::focus.color)
            .h(k::text.sm.line_height().add(2.0).sub(k::points(1.0)))
            .w(k::text.sm.size().mul(2.0).div(k::control_height))
            .text_sm()
    })
}

#[test]
fn a_static_table_equals_and_hashes_as_the_rule_recorded_from_it() {
    for (table, recorded) in [
        (&INPUT_ROOT, input_root()),
        (&NESTED, nested()),
        (&OPS, ops()),
    ] {
        let table = Rule::of_static(table);
        assert_eq!(table, recorded);
        assert_eq!(table.content_hash(), recorded.content_hash());
    }
}

#[test]
fn a_static_table_resolves_as_its_recorded_rule_does() {
    let k = tokens();
    assert_eq!(
        without_locations(format!(
            "{:?}",
            Rule::of_static(&INPUT_ROOT).apply(tw(), &k)
        )),
        without_locations(format!("{:?}", input_root().apply(tw(), &k))),
    );
}

#[cfg(feature = "inspect")]
#[test]
fn a_static_tables_classes_are_from_their_shadcn_class_nested_ones_too() {
    use crate::tw::Property;
    let k = tokens();
    let shadcn = |classes: &Tw, property| match classes.origin_of(property).map(|o| o.source) {
        Some(Source::Shadcn { class, .. }) => Some(class),
        _ => None,
    };
    let classes = Rule::of_static(&INPUT_ROOT).apply(tw(), &k);
    assert_eq!(shadcn(&classes, Property::Background), Some("bg-input/50"));
    assert_eq!(
        shadcn(&classes, Property::Opacity),
        Some("text-sm opacity-50 w-1/2")
    );
    let debug = format!("{:?}", Rule::of_static(&NESTED).apply(tw(), &k));
    assert!(
        !debug.contains("Rust("),
        "a nested body's classes are its group's class, not a line of `rule.rs`: {debug}"
    );
    assert!(
        format!("{:?}", nested().apply(tw(), &k)).contains("Rust("),
        "precondition: a recorded nested body's classes are where they were written"
    );
}

#[cfg(feature = "inspect")]
#[test]
fn a_value_describes_itself_by_its_tokens() {
    use crate::contract::TextSize;
    let len = |value: Value<f32>| value.describe();
    // Literals, as the inspector writes a value.
    assert_eq!(len(2.5.into()), "2.5");
    assert_eq!(len(8.0.into()), "8");
    assert_eq!(Value::from(Color32::RED).describe(), "#FF_00_00_FF");
    assert_eq!(
        Value::from(TextSize {
            size: 12.0,
            line_height: 16.0
        })
        .describe(),
        format!(
            "{:?}",
            TextSize {
                size: 12.0,
                line_height: 16.0
            }
        )
    );
    // Tokens, by their name in `k`.
    assert_eq!(k::muted.describe(), "muted");
    assert_eq!(k::focus.color.describe(), "focus.color");
    assert_eq!(len(k::radius.md()), "radius.md");
    assert_eq!(len(k::radius.xl2()), "radius.xl2");
    assert_eq!(len(k::control_height), "control_height");
    assert_eq!(len(k::focus.width), "ring_width");
    assert_eq!(k::text.sm.describe(), "text.sm");
    assert_eq!(k::control_text_size.describe(), "control_text_size");
    assert_eq!(k::shadow_2xl.describe(), "shadow_2xl");
    assert_eq!(k::control_shadow.describe(), "control_shadow");
    // Colour ops.
    assert_eq!(
        k::muted.gamma_multiply(Opacity::new(0.5)).describe(),
        "muted / 50%"
    );
    assert_eq!(
        k::ring.gamma_multiply(Opacity::new(0.3)).describe(),
        "ring / 30%"
    );
    assert_eq!(
        k::primary
            .towards(k::background, Progress::new(0.2))
            .describe(),
        "mix(primary, background, 0.2)"
    );
    assert_eq!(
        k::input
            .faded_over(Opacity::new(0.5), k::background)
            .describe(),
        "input / 50% over background"
    );
    assert_eq!(
        k::muted
            .gamma_multiply(Opacity::new(0.5))
            .towards(Color32::BLACK, Progress::new(0.1))
            .describe(),
        "mix(muted / 50%, #00_00_00_FF, 0.1)",
        "a call's arguments need no brackets"
    );
    assert_eq!(
        k::input
            .faded_over(Opacity::new(0.5), k::card)
            .gamma_multiply(Opacity::new(0.8))
            .describe(),
        "(input / 50% over card) / 80%"
    );
    // Length ops.
    assert_eq!(len(k::radius.md().offset(2.0)), "radius.md + 2");
    assert_eq!(len(k::radius.md().offset(-1.5)), "radius.md - 1.5");
    assert_eq!(len(k::points(3.5)), "spacing * 3.5");
    assert_eq!(len(k::radius.md().min(10.0)), "min(radius.md, 10)");
    assert_eq!(
        len(k::radius.md().max(k::radius.sm())),
        "max(radius.md, radius.sm)"
    );
    assert_eq!(len(k::radius.lg().corner()), "corner(radius.lg)");
    assert_eq!(
        len(k::radius.lg().add(k::radius.sm())),
        "radius.lg + radius.sm"
    );
    assert_eq!(
        len(k::radius.lg().sub(k::radius.sm())),
        "radius.lg - radius.sm"
    );
    assert_eq!(len(k::radius.lg().mul(k::spacing)), "radius.lg * spacing");
    assert_eq!(len(k::radius.lg().div(2.0)), "radius.lg / 2");
    assert_eq!(
        len(k::text.sm.line_height().add(2.0).sub(k::points(1.0))),
        "(text.sm line height + 2) - (spacing * 1)"
    );
    assert_eq!(len(k::text.sm.size()), "text.sm size");
    assert_eq!(len(k::text.sm.size().scale(2.0)), "text.sm size * 2");
}

#[cfg(feature = "inspect")]
#[test]
fn a_static_value_describes_itself_as_a_recorded_one() {
    let traced = |rule: Rule| {
        crate::tw::trace(true);
        let classes = rule.apply(tw(), &tokens());
        crate::tw::trace(false);
        classes
    };
    let (table, recorded) = (traced(Rule::of_static(&OPS)), traced(ops()));
    let height = table.why_of(crate::Property::height).expect("set");
    assert_eq!(
        height.winner.written,
        "(text.sm line height + 2) - (spacing * 1)"
    );
    assert_eq!(
        recorded
            .why_of(crate::Property::height)
            .expect("set")
            .winner
            .written,
        height.winner.written
    );
}

#[cfg(feature = "inspect")]
#[test]
fn a_traced_data_rule_notes_the_tokens_each_setting_was_written_with() {
    use crate::tw::Property;
    let rule = || {
        Rule::record(|t| {
            t.bg(k::muted.gamma_multiply(Opacity::new(0.5)))
                .rounded_px(k::radius.md())
                .px(2.0)
                .ring(1.0)
                .ring_color(k::ring)
                .w_frac(1.0, 2.0)
                .hover(|p| {
                    p.bg(k::secondary.towards(k::foreground, Progress::new(0.05)))
                        .text_color(Color32::RED)
                })
        })
    };
    crate::tw::trace(true);
    let classes = rule().apply(tw(), &tokens());
    crate::tw::trace(false);
    let written = |property| classes.why_of(property).expect("set").winner.written;
    assert_eq!(written(Property::Background), "muted / 50%");
    assert_eq!(written(Property::RadiusNw), "radius.md");
    assert_eq!(
        written(Property::Ring),
        "ring",
        "the later of the ring's two settings"
    );
    assert_eq!(
        written(Property::padding_left),
        "",
        "a literal is its value"
    );
    assert_eq!(written(Property::width), "", "literals only");
    assert_eq!(
        written(Property::VariantHover),
        "mix(secondary, foreground, 0.05)",
        "a state's settings that name a token"
    );
    let untraced = rule().apply(tw(), &tokens());
    assert_eq!(
        untraced
            .why_of(Property::Background)
            .expect("set")
            .winner
            .written,
        "",
        "only a traced node pays for it"
    );
}
