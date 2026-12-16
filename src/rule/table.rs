//! [`rule_table!`]: a generated sheet's rule body as a `static` table, written as
//! the recorder's chain of setters, so that nothing runs when the sheet is
//! written but its hash.
//!
//! ```text
//! static ROOT_1: Table = rule_table! {
//!     from(RHEA, 154, "bg-input/50")
//!         .bg(k.input.gamma_multiply(Opacity::new(0.5)))
//!     from(RHEA, 154, "focus-visible:border-ring")
//!         .focus(|p| p.border_color(k.ring))
//! };
//! ```
//!
//! Each setter is found in the tables of `src/tw`, through the macros
//! `rule_setters` writes from them (`layout_static!` and the rest): a macro
//! that has no such setter hands it to the next one in the chain below.
//! `from` is kept only with the `inspect` feature, as the recorder's is.

#[cfg(feature = "inspect")]
use crate::Source;

/// A table of setters, each group after the `from` that names its class.
macro_rules! rule_table {
    ($(from($f:expr, $l:expr, $c:expr) $(. $n:ident ($($a:tt)*))+)*) => {
        crate::rule::Recorded {
            settings: crate::rule::Shared::Static(&[$($(
                crate::rule::table::static_setting!(($f, $l, $c) $n ($($a)*))
            ),+),*]),
            #[cfg(feature = "inspect")]
            sources: crate::rule::Shared::Static(&crate::rule::table::sources([$((
                [$(stringify!($n)),+].len(),
                crate::Source::Shadcn { file: $f, line: $l, class: $c },
            )),*])),
        }
    };
}

/// Each group's source, at the index of its first setting: the groups'
/// lengths summed.
#[cfg(feature = "inspect")]
pub(crate) const fn sources<const N: usize>(groups: [(usize, Source); N]) -> [(usize, Source); N] {
    let mut sourced = groups;
    let mut rest: &mut [(usize, Source)] = &mut sourced;
    let mut at = 0;
    while let [(first, _), tail @ ..] = rest {
        let length = *first;
        *first = at;
        at += length;
        rest = tail;
    }
    sourced
}

/// A nested body, its settings from the dispatcher `$each`. With `inspect`
/// it is sourced from the `from` of the group it is in.
macro_rules! static_body {
    ($each:ident ($f:expr, $l:expr, $c:expr) $(. $n:ident ($($a:tt)*))*) => {
        crate::rule::Recorded {
            settings: crate::rule::Shared::Static(&[$(
                crate::rule::table::$each!(($f, $l, $c) $n ($($a)*))
            ),*]),
            #[cfg(feature = "inspect")]
            sources: crate::rule::Shared::Static(&[(
                0,
                crate::Source::Shadcn { file: $f, line: $l, class: $c },
            )]),
        }
    };
}

/// A state's paint: `hover(|p| p.bg(..))`.
macro_rules! static_state {
    ($state:ident (|$p:ident| $q:ident $(. $n:ident ($($a:tt)*))*)) => {
        crate::rule::Setting::State(
            crate::tw::State::$state,
            crate::rule::Shared::Static(&[$(
                crate::rule::state_paint_static!(
                    (),
                    static_unknown;
                    $n ($($a)*)
                )
            ),*]),
        )
    };
}

/// One of `Tw`'s setters, as `RuleTw` records it.
macro_rules! static_setting {
    ($src:tt group_hover $b:tt) => { crate::rule::table::static_state!(GroupHover $b) };
    ($src:tt hover $b:tt) => { crate::rule::table::static_state!(Hover $b) };
    ($src:tt focus_within $b:tt) => { crate::rule::table::static_state!(FocusWithin $b) };
    ($src:tt focus $b:tt) => { crate::rule::table::static_state!(Focus $b) };
    ($src:tt highlighted $b:tt) => { crate::rule::table::static_state!(Highlighted $b) };
    ($src:tt active $b:tt) => { crate::rule::table::static_state!(Active $b) };
    ($src:tt drag_accepts $b:tt) => { crate::rule::table::static_state!(DragAccepts $b) };
    ($src:tt drag_over $b:tt) => { crate::rule::table::static_state!(DragOver $b) };
    ($src:tt drag_lifted $b:tt) => { crate::rule::table::static_state!(DragLifted $b) };
    ($src:tt descendants ($m:expr, |$t:ident| $u:ident $($chain:tt)*)) => {
        crate::rule::Setting::Descendants(crate::rule::Shared::Static(&(
            $m,
            crate::rule::table::static_body!(static_setting $src $($chain)*),
        )))
    };
    ($src:tt children ($m:expr, |$t:ident| $u:ident $($chain:tt)*)) => {
        crate::rule::Setting::Children(crate::rule::Shared::Static(&(
            $m,
            crate::rule::table::static_body!(static_setting $src $($chain)*),
        )))
    };
    ($src:tt has ($m:expr, |$t:ident| $u:ident $($chain:tt)*)) => {
        crate::rule::Setting::Has(crate::rule::Shared::Static(&(
            $m,
            crate::rule::table::static_body!(static_box_setting $src $($chain)*),
        )))
    };
    ($src:tt has_child ($m:expr, |$t:ident| $u:ident $($chain:tt)*)) => {
        crate::rule::Setting::HasChild(crate::rule::Shared::Static(&(
            $m,
            crate::rule::table::static_body!(static_box_setting $src $($chain)*),
        )))
    };
    ($src:tt $($setter:tt)*) => {
        crate::rule::layout_static!((crate::rule::Setting::Layout), after_layout; $($setter)*)
    };
}

#[allow(unused_macros, reason = "a style may use no setter past this table")]
macro_rules! after_layout {
    ($($setter:tt)*) => {
        crate::rule::grid_static!((crate::rule::Setting::Grid), after_grid; $($setter)*)
    };
}

#[allow(unused_macros, reason = "a style may use no setter past this table")]
macro_rules! after_grid {
    ($($setter:tt)*) => {
        crate::rule::paint_static!((crate::rule::Setting::Paint), after_paint; $($setter)*)
    };
}

#[allow(unused_macros, reason = "a style may use no setter past this table")]
macro_rules! after_paint {
    ($($setter:tt)*) => {
        crate::rule::text_static!((crate::rule::Setting::Text), after_text; $($setter)*)
    };
}

#[allow(unused_macros, reason = "a style may use no setter past this table")]
macro_rules! after_text {
    ($($setter:tt)*) => {
        crate::rule::node_static!((crate::rule::Setting::Node), after_node; $($setter)*)
    };
}

#[allow(unused_macros, reason = "a style may use no setter past this table")]
macro_rules! after_node {
    ($($setter:tt)*) => {
        crate::rule::behavior_static!((crate::rule::Setting::Behavior), after_behavior; $($setter)*)
    };
}

#[allow(unused_macros, reason = "a style may use no setter past this table")]
macro_rules! after_behavior {
    ($($setter:tt)*) => {
        crate::rule::fact_static!((crate::rule::Setting::Fact), static_unknown; $($setter)*)
    };
}

/// One of `BoxTw`'s setters, as `RuleBox` records it.
macro_rules! static_box_setting {
    ($src:tt hover (|$s:ident| $t:ident $(. $n:ident ($($a:tt)*))*)) => {
        crate::rule::BoxSetting::Hover(crate::rule::Shared::Static(&[$(
            crate::rule::box_state_static!((), static_unknown; $n ($($a)*))
        ),*]))
    };
    ($src:tt $($setter:tt)*) => {
        crate::rule::layout_static!((crate::rule::BoxSetting::Layout), box_after_layout; $($setter)*)
    };
}

#[allow(unused_macros, reason = "a style may use no setter past this table")]
macro_rules! box_after_layout {
    ($($setter:tt)*) => {
        crate::rule::grid_static!((crate::rule::BoxSetting::Grid), box_after_grid; $($setter)*)
    };
}

#[allow(unused_macros, reason = "a style may use no setter past this table")]
macro_rules! box_after_grid {
    ($($setter:tt)*) => {
        crate::rule::paint_static!((crate::rule::BoxSetting::Paint), static_unknown; $($setter)*)
    };
}

#[allow(unused_macros, reason = "expanded only for a setter no table has")]
macro_rules! static_unknown {
    ($n:ident $($args:tt)*) => {
        compile_error!(concat!("no setter `", stringify!($n), "` here"))
    };
}

/// `$f(args)`, each argument a constant of its kind (`[Len Color]`), split
/// at its top-level commas.
macro_rules! static_args {
    (($($f:tt)*) [$k:tt $($ks:tt)*] [$($done:tt)*] [$($arg:tt)+] , $($rest:tt)*) => {
        crate::rule::table::static_args!(
            ($($f)*)
            [$($ks)*]
            [$($done)* crate::rule::table::static_value!($k; $($arg)+),]
            []
            $($rest)*
        )
    };
    (($($f:tt)*) [$k:tt] [$($done:tt)*] [$($arg:tt)+]) => {
        $($f)*(crate::rule::table::static_pack!(
            $($done)* crate::rule::table::static_value!($k; $($arg)+)
        ))
    };
    (($($f:tt)*) [] [] []) => {
        $($f)*(())
    };
    (($($f:tt)*) $ks:tt $done:tt [$($arg:tt)*] $next:tt $($rest:tt)*) => {
        crate::rule::table::static_args!(($($f)*) $ks $done [$($arg)* $next] $($rest)*)
    };
}

/// A setter's arguments, stored as [`Setting`](crate::rule::Setting) stores
/// them: alone, or more than one behind a `Shared`.
macro_rules! static_pack {
    ($v:expr) => { $v };
    ($($v:expr),+) => { crate::rule::Shared::Static(&($($v),+)) };
}

/// An argument of a kind, as a constant: the token forms the importer
/// writes (`k.ring`, `k.ring.gamma_multiply(Opacity::new(0.5))`,
/// `k.radius.md().min(10.0)`, `k.text.sm`, and the other ops of
/// `rule::value`), or a literal.
macro_rules! static_value {
    ($kind:tt; @ [$($v:tt)*]) => { $($v)* };
    ($kind:tt; @ [$($v:tt)*] . gamma_multiply($a:expr) $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::table::static_op!(
            ColorOp::Alpha($($v)*, crate::rule::F32(crate::Opacity::get($a)))
        )] $($ops)*)
    };
    ($kind:tt; @ [$($v:tt)*] . towards(k . $to:ident, $t:expr) $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::table::static_op!(
            ColorOp::Mix($($v)*, crate::rule::k::$to, crate::rule::F32(crate::Progress::get($t)))
        )] $($ops)*)
    };
    ($kind:tt; @ [$($v:tt)*] . min($($o:tt)+) $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::table::static_op!(
            LenOp::Min($($v)*, crate::rule::table::static_value!(Len; $($o)+))
        )] $($ops)*)
    };
    ($kind:tt; @ [$($v:tt)*] . max($($o:tt)+) $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::table::static_op!(
            LenOp::Max($($v)*, crate::rule::table::static_value!(Len; $($o)+))
        )] $($ops)*)
    };
    ($kind:tt; @ [$($v:tt)*] . faded_over($a:expr, $($surface:tt)+) $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::table::static_op!(
            ColorOp::FadeOver(
                $($v)*,
                crate::rule::table::static_value!(Color; $($surface)+),
                crate::rule::F32(crate::Opacity::get($a)),
            )
        )] $($ops)*)
    };
    ($kind:tt; @ [$($v:tt)*] . add($($o:tt)+) $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::table::static_op!(
            LenOp::Add($($v)*, crate::rule::table::static_value!(Len; $($o)+))
        )] $($ops)*)
    };
    ($kind:tt; @ [$($v:tt)*] . sub($($o:tt)+) $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::table::static_op!(
            LenOp::Sub($($v)*, crate::rule::table::static_value!(Len; $($o)+))
        )] $($ops)*)
    };
    ($kind:tt; @ [$($v:tt)*] . mul($($o:tt)+) $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::table::static_op!(
            LenOp::Mul($($v)*, crate::rule::table::static_value!(Len; $($o)+))
        )] $($ops)*)
    };
    ($kind:tt; @ [$($v:tt)*] . div($($o:tt)+) $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::table::static_op!(
            LenOp::Div($($v)*, crate::rule::table::static_value!(Len; $($o)+))
        )] $($ops)*)
    };
    ($kind:tt; @ [$($v:tt)*] . size() $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::table::static_op!(
            LenOp::TextSize($($v)*)
        )] $($ops)*)
    };
    ($kind:tt; @ [$($v:tt)*] . line_height() $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::table::static_op!(
            LenOp::LineHeight($($v)*)
        )] $($ops)*)
    };
    ($kind:tt; @ [$($v:tt)*] . scale($a:expr) $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::table::static_op!(
            LenOp::Scale($($v)*, crate::rule::F32($a))
        )] $($ops)*)
    };
    ($kind:tt; @ [$($v:tt)*] . offset($a:expr) $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::table::static_op!(
            LenOp::Offset($($v)*, crate::rule::F32($a))
        )] $($ops)*)
    };
    ($kind:tt; @ [$($v:tt)*] . corner() $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::table::static_op!(
            LenOp::Corner($($v)*)
        )] $($ops)*)
    };
    ($kind:tt; k . focus () . width $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::k::ring_width] $($ops)*)
    };
    ($kind:tt; k . focus () . color $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::Value::token(
            crate::rule::value::ColorToken::Focus
        )] $($ops)*)
    };
    ($kind:tt; k . points ($a:expr) $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::table::static_op!(
            LenOp::Scale(crate::rule::k::spacing, crate::rule::F32($a))
        )] $($ops)*)
    };
    ($kind:tt; k . radius . $step:ident () $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::k::radius.$step()] $($ops)*)
    };
    ($kind:tt; k . text . $step:ident $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::value::text_steps::$step] $($ops)*)
    };
    ($kind:tt; k . $token:ident $($ops:tt)*) => {
        crate::rule::table::static_value!($kind; @ [crate::rule::k::$token] $($ops)*)
    };
    ($kind:tt; Color32 :: from_rgb ($r:literal, $g:literal, $b:literal) $($ops:tt)*) => {
        crate::rule::table::static_value!(
            $kind; @ [crate::rule::Value(crate::rule::value::Spec::Lit(
                egui::Color32::from_rgb($r, $g, $b),
            ))] $($ops)*
        )
    };
    ($kind:tt; Color32 :: $color:ident $($ops:tt)+) => {
        crate::rule::table::static_value!(
            $kind; @ [crate::rule::Value(crate::rule::value::Spec::Lit(egui::Color32::$color))] $($ops)+
        )
    };
    (Tracks; $($v:tt)+) => {
        crate::rule::Plain(crate::rule::Shared::Static(&crate::rule::TrackList(
            crate::rule::Shared::Static($($v)+),
        )))
    };
    ([$t:ty]; $($v:tt)+) => { crate::rule::Plain($($v)+) };
    ({$t:ty}; $($v:tt)+) => {
        crate::rule::Plain(crate::rule::Shared::Static(&$($v)+))
    };
    ($kind:tt; $($v:tt)+) => { crate::rule::Value(crate::rule::value::Spec::Lit($($v)+)) };
}

/// A value made by an op.
macro_rules! static_op {
    ($($op:tt)*) => {
        crate::rule::Value(crate::rule::value::Spec::Op(crate::rule::Shared::Static(
            &crate::rule::value::$($op)*
        )))
    };
}

#[allow(unused_imports, reason = "expanded only for a setter no table has")]
pub(crate) use static_unknown;
#[allow(unused_imports, reason = "a style may use no setter past a table")]
pub(crate) use {
    after_behavior, after_grid, after_layout, after_node, after_paint, after_text, box_after_grid,
    box_after_layout, rule_table, static_args, static_body, static_box_setting, static_op,
    static_pack, static_setting, static_state, static_value,
};
