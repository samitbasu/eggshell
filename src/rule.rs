//! A sheet rule's body as data: [`Sheet::rule`](crate::sheet::Sheet::rule)
//! hands it a [`RuleTw`], which has [`Tw`]'s setters and records the calls
//! made on it, once, when the rule is written. Where the part is resolved,
//! the calls are made again on a `Tw`, through its own setters.
//!
//! A setter takes a [`Value`]: a literal, a token of the [`k`] module, such as
//! `k::primary` or `k::radius.md()`, or an op over values, such as
//! `k::ring.gamma_multiply(Opacity::new(0.5))`. Tokens are read when the rule is
//! resolved, so a rule written once follows the tokens of the look it is
//! resolved in.
//!
//! A sheet compares rules by what they record. A build keeps what it resolved
//! for a sheet, so a [`Builder::with_look`](crate::Builder::with_look) scope that
//! writes the same rule each frame resolves its parts once.
//!
//! ```
//! use eggshell_ui::Opacity;
//! use eggshell_ui::rule::k;
//! use eggshell_ui::sheet::{Part, Sheet};
//!
//! #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
//! struct Chip;
//!
//! impl Part for Chip {
//!     const SOURCE: &'static str = "badge.tsx";
//!
//!     fn slot(self) -> &'static str {
//!         "badge"
//!     }
//! }
//!
//! let mut sheet = Sheet::new();
//! sheet.rule(Chip, |t| t.px(2.0).bg(k::muted.gamma_multiply(Opacity::new(0.5))).rounded_px(k::radius.md()));
//! ```

// Each argument of a table's setter has a *kind*, which says how the recorder
// takes it, how a `Setting` stores it, and how it is passed back:
//
// - `Len`: a length or other number, a `Value<f32>`.
// - `Color`: a colour, a `Value<Color32>`.
// - `Shadow`: a box shadow, a `Value<Shadow>`.
// - `Tracks`: a grid track list, taken as `&[Track]`.
// - `[T]`: any other `Copy` value, as is.
// - `{T}`: any other `Clone` value, as is.

use std::time::Duration;

use std::hash::{Hash, Hasher};

use egui::{Color32, FontFamily, Shadow};

#[cfg(feature = "inspect")]
use crate::Source;
use crate::contract::Size;
use crate::theme::Tokens;
use crate::tw::{BoxState, BoxTw, Paint, Reserve, State, Track};
use crate::{Aria, Leading, Match, Opacity, TextSpec, Tracking, Tw, Weight};

mod hash;
pub(crate) mod table;
pub(crate) mod value;

pub(crate) use hash::content_hash;
pub(crate) use table::rule_table;
pub(crate) use value::{F32, Shared};
pub use value::{Value, k};

/// The recorder's parameter type for a kind.
macro_rules! rule_param {
    (Len) => { impl Into<Value<f32>> };
    (Color) => { impl Into<Value<Color32>> };
    (Shadow) => { impl Into<Value<Shadow>> };
    (Tracks) => { &[Track] };
    ([$t:ty]) => { $t };
    ({$t:ty}) => { $t };
}

/// How a [`Setting`] stores a kind.
macro_rules! rule_store {
    (Len) => { Value<f32> };
    (Color) => { Value<Color32> };
    (Shadow) => { Value<Shadow> };
    (Tracks) => { Plain<Shared<TrackList>> };
    ([$t:ty]) => { Plain<$t> };
    ({$t:ty}) => { Plain<Shared<$t>> };
}

/// How a [`Setting`] stores a setter's arguments: alone, or more than one
/// behind a [`Shared`], so that the settings stay narrow.
macro_rules! rule_fields {
    () => { () };
    ($kind:tt) => { rule_store!($kind) };
    ($($kind:tt),+) => { Shared<($(rule_store!($kind)),+)> };
}

/// A setter's stored arguments, as [`rule_fields`] stores them.
macro_rules! rule_pack {
    () => { () };
    ($v:expr) => { $v };
    ($($v:expr),+) => { Shared::new(($($v),+)) };
}

/// Binds each of a setter's stored arguments, from `$fields`, by reference.
macro_rules! rule_unpack {
    ($fields:ident;) => {
        let () = $fields;
    };
    ($fields:ident; $arg:ident) => {
        let $arg = $fields;
    };
    ($fields:ident; $($arg:ident)+) => {
        let ($($arg),+) = &**$fields;
    };
}

/// The recorder's parameter, as stored.
macro_rules! rule_save {
    (Tracks, $v:expr) => {
        Plain(Shared::new(TrackList($v.to_vec().into())))
    };
    ([$t:ty], $v:expr) => {
        Plain($v)
    };
    ({$t:ty}, $v:expr) => {
        Plain(Shared::new($v))
    };
    ($kind:tt, $v:expr) => {
        $v.into()
    };
}

/// A stored value, by reference, as the setter takes it, resolved against
/// the tokens `$k`.
macro_rules! rule_pass {
    (Tracks, $v:expr, $k:expr) => {
        &*$v.0.0
    };
    ([$t:ty], $v:expr, $k:expr) => {
        $v.0
    };
    ({$t:ty}, $v:expr, $k:expr) => {
        (*$v.0).clone()
    };
    ($kind:tt, $v:expr, $k:expr) => {
        $v.get($k)
    };
}

/// Adds a stored value to `$w`, a [`Written`], if it is a [`Value`].
#[cfg(feature = "inspect")]
macro_rules! rule_written {
    (Tracks, $v:expr, $w:ident) => {
        let _ = $v;
    };
    ([$t:ty], $v:expr, $w:ident) => {
        let _ = $v;
    };
    ({$t:ty}, $v:expr, $w:ident) => {
        let _ = $v;
    };
    ($kind:tt, $v:expr, $w:ident) => {
        $w.value($v)
    };
}

/// A setting's values as a rule wrote them, for the inspector.
#[cfg(feature = "inspect")]
#[derive(Default)]
struct Written {
    values: Vec<String>,
    token: bool,
}

#[cfg(feature = "inspect")]
impl Written {
    fn value<T: value::Kind>(&mut self, value: &Value<T>) {
        self.token |= !value.is_literal();
        self.values.push(value.describe());
    }

    /// The values, if one is not a literal: a literal is no more than the
    /// value the inspector shows already.
    fn done(self) -> Option<String> {
        self.token.then(|| self.values.join(", "))
    }
}

/// A value of a kind to test a setter with.
#[cfg(test)]
macro_rules! rule_sample {
    (Len) => {
        2.5
    };
    (Color) => {
        Color32::RED
    };
    (Shadow) => {
        Shadow {
            offset: [1, 2],
            blur: 3,
            spread: 1,
            color: Color32::BLUE,
        }
    };
    (Tracks) => {
        &[Track::px(48.0), Track::fr(1.0)]
    };
    ([$t:ty]) => {
        <$t as tests::Sample>::sample()
    };
    ({$t:ty}) => {
        <$t as tests::Sample>::sample()
    };
}

/// Writes, from a table in `src/tw`, as `mode` says:
///
/// - `(enum, Name)`: the enum of the table's settings.
/// - `(apply, name, Target, Name)`: `fn name(Target, &Name) -> Target`, the
///   replay.
/// - `(record, Recorder, Name, (wrap))`: the recorder's methods, each pushing
///   `wrap(Name::…)`.
/// - `(sample, name, (start), Recorder, check)`: a test calling each setter on
///   `start` and on the recorder, and handing both to `check`.
/// - `(table, name, Name, $)`: the macro `name!((wrap), next; setter(args))`,
///   which writes a setter's call as a constant `wrap(Name::…)`, or hands it
///   to the macro `next` if the table has no such setter. `$` is passed in
///   for the macro's own metavariables.
macro_rules! rule_setters {
    (
        (enum, $E:ident)
        $(keywords { $($kname:ident, $kdoc:literal, $kcamel:ident, |$ks:ident| $kset:expr;)* })?
        $(text_flags { $($tname:ident, $tdoc:literal, $tcamel:ident, |$tt:ident| $tset:expr;)* })?
        $(rounded { $($rname:ident, $rdoc:literal, $rcamel:ident, $rpoints:expr;)* })?
        $(side_colors { $($cname:ident, $cdoc:literal, $ccamel:ident, |$cp:ident, $cc:ident| $cset:expr;)* })?
        $(spacing { $($sname:ident, $spx:ident, $sdoc:literal, $scamel:ident, |$ss:ident, $sv:ident| $sset:expr;)* })?
        $(lengths {
            $($lname:ident, $lpx:ident, $lfrac:ident, $lfull:ident, $lauto:ident, $lwhat:literal, $lcamel:ident,
              |$ls:ident, $ll:ident| $lset:expr;)*
        })?
        methods {
            $(
                $(#[$m:meta])*
                pub fn $name:ident ($($recv:ident)+ $(, $arg:ident : $ty:ty)* $(,)?) -> Self
                    as $camel:ident ($($kind:tt),*) $body:block
            )*
        }
    ) => {
        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        pub(crate) enum $E {
            $($($kcamel,)*)?
            $($($tcamel,)*)?
            $($($rcamel,)*)?
            $($($ccamel(rule_store!(Color)),)*)?
            $($($scamel(Unit, rule_store!(Len)),)*)?
            $($($lcamel(Length),)*)?
            $($camel(rule_fields!($($kind),*)),)*
        }
    };

    (
        (apply, $f:ident, $T:ty, $E:ident)
        $(keywords { $($kname:ident, $kdoc:literal, $kcamel:ident, |$ks:ident| $kset:expr;)* })?
        $(text_flags { $($tname:ident, $tdoc:literal, $tcamel:ident, |$tt:ident| $tset:expr;)* })?
        $(rounded { $($rname:ident, $rdoc:literal, $rcamel:ident, $rpoints:expr;)* })?
        $(side_colors { $($cname:ident, $cdoc:literal, $ccamel:ident, |$cp:ident, $cc:ident| $cset:expr;)* })?
        $(spacing { $($sname:ident, $spx:ident, $sdoc:literal, $scamel:ident, |$ss:ident, $sv:ident| $sset:expr;)* })?
        $(lengths {
            $($lname:ident, $lpx:ident, $lfrac:ident, $lfull:ident, $lauto:ident, $lwhat:literal, $lcamel:ident,
              |$ls:ident, $ll:ident| $lset:expr;)*
        })?
        methods {
            $(
                $(#[$m:meta])*
                pub fn $name:ident ($($recv:ident)+ $(, $arg:ident : $ty:ty)* $(,)?) -> Self
                    as $camel:ident ($($kind:tt),*) $body:block
            )*
        }
    ) => {
        #[allow(unused_variables, reason = "a table without values reads no token")]
        fn $f(t: $T, setting: &$E, k: &Tokens) -> $T {
            match setting {
                $($($E::$kcamel => t.$kname(),)*)?
                $($($E::$tcamel => t.$tname(),)*)?
                $($($E::$rcamel => t.$rname(),)*)?
                $($($E::$ccamel(color) => t.$cname(color.get(k)),)*)?
                $($(
                    $E::$scamel(Unit::Units, units) => t.$sname(rule_pass!(Len, units, k)),
                    $E::$scamel(Unit::Points, points) => t.$spx(rule_pass!(Len, points, k)),
                )*)?
                $($(
                    $E::$lcamel(length) => match length {
                        Length::Units(units) => t.$lname(rule_pass!(Len, units, k)),
                        Length::Points(points) => t.$lpx(rule_pass!(Len, points, k)),
                        Length::Frac(fraction) => {
                            let (numerator, denominator) = &**fraction;
                            t.$lfrac(rule_pass!(Len, numerator, k), rule_pass!(Len, denominator, k))
                        }
                        Length::Full => t.$lfull(),
                        Length::Auto => t.$lauto(),
                    },
                )*)?
                $($E::$camel(fields) => {
                    rule_unpack!(fields; $($arg)*);
                    t.$name($(rule_pass!($kind, $arg, k)),*)
                })*
            }
        }
    };

    (
        (written, $E:ident)
        $(keywords { $($kname:ident, $kdoc:literal, $kcamel:ident, |$ks:ident| $kset:expr;)* })?
        $(text_flags { $($tname:ident, $tdoc:literal, $tcamel:ident, |$tt:ident| $tset:expr;)* })?
        $(rounded { $($rname:ident, $rdoc:literal, $rcamel:ident, $rpoints:expr;)* })?
        $(side_colors { $($cname:ident, $cdoc:literal, $ccamel:ident, |$cp:ident, $cc:ident| $cset:expr;)* })?
        $(spacing { $($sname:ident, $spx:ident, $sdoc:literal, $scamel:ident, |$ss:ident, $sv:ident| $sset:expr;)* })?
        $(lengths {
            $($lname:ident, $lpx:ident, $lfrac:ident, $lfull:ident, $lauto:ident, $lwhat:literal, $lcamel:ident,
              |$ls:ident, $ll:ident| $lset:expr;)*
        })?
        methods {
            $(
                $(#[$m:meta])*
                pub fn $name:ident ($($recv:ident)+ $(, $arg:ident : $ty:ty)* $(,)?) -> Self
                    as $camel:ident ($($kind:tt),*) $body:block
            )*
        }
    ) => {
        impl $E {
            /// The setting's values as the rule wrote them, if one names a
            /// token.
            #[allow(unused_mut, reason = "a table may have no values")]
            fn written(&self) -> Option<String> {
                let mut w = Written::default();
                match self {
                    $($($E::$kcamel => {})*)?
                    $($($E::$tcamel => {})*)?
                    $($($E::$rcamel => {})*)?
                    $($($E::$ccamel(color) => w.value(color),)*)?
                    $($($E::$scamel(_, length) => w.value(length),)*)?
                    $($(
                        $E::$lcamel(length) => match length {
                            Length::Units(length) | Length::Points(length) => w.value(length),
                            Length::Frac(fraction) => {
                                let (numerator, denominator) = &**fraction;
                                w.value(numerator);
                                w.value(denominator);
                            }
                            Length::Full | Length::Auto => {}
                        },
                    )*)?
                    $($E::$camel(fields) => {
                        rule_unpack!(fields; $($arg)*);
                        $(rule_written!($kind, $arg, w);)*
                    })*
                }
                w.done()
            }
        }
    };

    (
        (record, $Rec:ident, $E:ident, $wrap:tt)
        $(keywords { $($kname:ident, $kdoc:literal, $kcamel:ident, |$ks:ident| $kset:expr;)* })?
        $(text_flags { $($tname:ident, $tdoc:literal, $tcamel:ident, |$tt:ident| $tset:expr;)* })?
        $(rounded { $($rname:ident, $rdoc:literal, $rcamel:ident, $rpoints:expr;)* })?
        $(side_colors { $($cname:ident, $cdoc:literal, $ccamel:ident, |$cp:ident, $cc:ident| $cset:expr;)* })?
        $(spacing { $($sname:ident, $spx:ident, $sdoc:literal, $scamel:ident, |$ss:ident, $sv:ident| $sset:expr;)* })?
        $(lengths {
            $($lname:ident, $lpx:ident, $lfrac:ident, $lfull:ident, $lauto:ident, $lwhat:literal, $lcamel:ident,
              |$ls:ident, $ll:ident| $lset:expr;)*
        })?
        methods {
            $(
                $(#[$m:meta])*
                pub fn $name:ident ($($recv:ident)+ $(, $arg:ident : $ty:ty)* $(,)?) -> Self
                    as $camel:ident ($($kind:tt),*) $body:block
            )*
        }
    ) => {
        impl $Rec {
            $($(
                #[doc = $kdoc]
                #[cfg_attr(feature = "inspect", track_caller)]
                pub fn $kname(self) -> Self {
                    self.push($wrap($E::$kcamel))
                }
            )*)?
            $($(
                #[doc = $tdoc]
                #[cfg_attr(feature = "inspect", track_caller)]
                pub fn $tname(self) -> Self {
                    self.push($wrap($E::$tcamel))
                }
            )*)?
            $($(
                #[doc = $rdoc]
                #[cfg_attr(feature = "inspect", track_caller)]
                pub fn $rname(self) -> Self {
                    self.push($wrap($E::$rcamel))
                }
            )*)?
            $($(
                #[doc = $cdoc]
                #[cfg_attr(feature = "inspect", track_caller)]
                pub fn $cname(self, color: rule_param!(Color)) -> Self {
                    self.push($wrap($E::$ccamel(rule_save!(Color, color))))
                }
            )*)?
            $($(
                #[doc = $sdoc]
                #[cfg_attr(feature = "inspect", track_caller)]
                pub fn $sname(self, units: rule_param!(Len)) -> Self {
                    self.push($wrap($E::$scamel(Unit::Units, rule_save!(Len, units))))
                }

                #[doc = concat!("[`", stringify!($sname), "`](Self::", stringify!($sname), ") in points.")]
                #[cfg_attr(feature = "inspect", track_caller)]
                pub fn $spx(self, points: rule_param!(Len)) -> Self {
                    self.push($wrap($E::$scamel(Unit::Points, rule_save!(Len, points))))
                }
            )*)?
            $($(
                #[doc = concat!("Sets ", $lwhat, " in spacing units.")]
                #[cfg_attr(feature = "inspect", track_caller)]
                pub fn $lname(self, units: rule_param!(Len)) -> Self {
                    self.push($wrap($E::$lcamel(Length::Units(rule_save!(Len, units)))))
                }

                #[doc = concat!("Sets ", $lwhat, " in points.")]
                #[cfg_attr(feature = "inspect", track_caller)]
                pub fn $lpx(self, points: rule_param!(Len)) -> Self {
                    self.push($wrap($E::$lcamel(Length::Points(rule_save!(Len, points)))))
                }

                #[doc = concat!("Sets ", $lwhat, " to the fraction `numerator / denominator` of the parent.")]
                #[cfg_attr(feature = "inspect", track_caller)]
                pub fn $lfrac(self, numerator: rule_param!(Len), denominator: rule_param!(Len)) -> Self {
                    self.push($wrap($E::$lcamel(Length::Frac(Shared::new((
                        rule_save!(Len, numerator),
                        rule_save!(Len, denominator),
                    ))
                    ))))
                }

                #[doc = concat!("Sets ", $lwhat, " to 100% of the parent.")]
                #[cfg_attr(feature = "inspect", track_caller)]
                pub fn $lfull(self) -> Self {
                    self.push($wrap($E::$lcamel(Length::Full)))
                }

                #[doc = concat!("Sets ", $lwhat, " to `auto`.")]
                #[cfg_attr(feature = "inspect", track_caller)]
                pub fn $lauto(self) -> Self {
                    self.push($wrap($E::$lcamel(Length::Auto)))
                }
            )*)?
            $(
                $(#[$m])*
                pub fn $name(self $(, $arg: rule_param!($kind))*) -> Self {
                    self.push($wrap($E::$camel(rule_pack!($(rule_save!($kind, $arg)),*))))
                }
            )*
        }
    };

    (
        (table, $mac:ident, $E:ident, $d:tt)
        $(keywords { $($kname:ident, $kdoc:literal, $kcamel:ident, |$ks:ident| $kset:expr;)* })?
        $(text_flags { $($tname:ident, $tdoc:literal, $tcamel:ident, |$tt:ident| $tset:expr;)* })?
        $(rounded { $($rname:ident, $rdoc:literal, $rcamel:ident, $rpoints:expr;)* })?
        $(side_colors { $($cname:ident, $cdoc:literal, $ccamel:ident, |$cp:ident, $cc:ident| $cset:expr;)* })?
        $(spacing { $($sname:ident, $spx:ident, $sdoc:literal, $scamel:ident, |$ss:ident, $sv:ident| $sset:expr;)* })?
        $(lengths {
            $($lname:ident, $lpx:ident, $lfrac:ident, $lfull:ident, $lauto:ident, $lwhat:literal, $lcamel:ident,
              |$ls:ident, $ll:ident| $lset:expr;)*
        })?
        methods {
            $(
                $(#[$m:meta])*
                pub fn $name:ident ($($recv:ident)+ $(, $arg:ident : $ty:ty)* $(,)?) -> Self
                    as $camel:ident ($($kind:tt),*) $body:block
            )*
        }
    ) => {
        #[allow(unused_macros, reason = "a table may have no setter the generated sheets use")]
        macro_rules! $mac {
            $($((($d($d w:tt)*), $d next:ident; $kname ()) => { $d($d w)*(crate::rule::$E::$kcamel) };)*)?
            $($((($d($d w:tt)*), $d next:ident; $tname ()) => { $d($d w)*(crate::rule::$E::$tcamel) };)*)?
            $($((($d($d w:tt)*), $d next:ident; $rname ()) => { $d($d w)*(crate::rule::$E::$rcamel) };)*)?
            $($(
                (($d($d w:tt)*), $d next:ident; $cname ($d($d v:tt)+)) => {
                    $d($d w)*(crate::rule::$E::$ccamel(crate::rule::table::static_value!(Color; $d($d v)+)))
                };
            )*)?
            $($(
                (($d($d w:tt)*), $d next:ident; $sname ($d($d v:tt)+)) => {
                    $d($d w)*(crate::rule::$E::$scamel(
                        crate::rule::Unit::Units,
                        crate::rule::table::static_value!(Len; $d($d v)+),
                    ))
                };
                (($d($d w:tt)*), $d next:ident; $spx ($d($d v:tt)+)) => {
                    $d($d w)*(crate::rule::$E::$scamel(
                        crate::rule::Unit::Points,
                        crate::rule::table::static_value!(Len; $d($d v)+),
                    ))
                };
            )*)?
            $($(
                (($d($d w:tt)*), $d next:ident; $lname ($d($d v:tt)+)) => {
                    $d($d w)*(crate::rule::$E::$lcamel(crate::rule::Length::Units(
                        crate::rule::table::static_value!(Len; $d($d v)+),
                    )))
                };
                (($d($d w:tt)*), $d next:ident; $lpx ($d($d v:tt)+)) => {
                    $d($d w)*(crate::rule::$E::$lcamel(crate::rule::Length::Points(
                        crate::rule::table::static_value!(Len; $d($d v)+),
                    )))
                };
                (($d($d w:tt)*), $d next:ident; $lfrac ($d($d v:tt)+)) => {
                    $d($d w)*(crate::rule::$E::$lcamel(
                        crate::rule::table::static_args!((crate::rule::Length::Frac) [Len Len] [] [] $d($d v)+)
                    ))
                };
                (($d($d w:tt)*), $d next:ident; $lfull ()) => {
                    $d($d w)*(crate::rule::$E::$lcamel(crate::rule::Length::Full))
                };
                (($d($d w:tt)*), $d next:ident; $lauto ()) => {
                    $d($d w)*(crate::rule::$E::$lcamel(crate::rule::Length::Auto))
                };
            )*)?
            $(
                (($d($d w:tt)*), $d next:ident; $name ($d($d v:tt)*)) => {
                    $d($d w)*(crate::rule::table::static_args!((crate::rule::$E::$camel) [$($kind)*] [] [] $d($d v)*))
                };
            )*
            (($d($d w:tt)*), $d next:ident; $d($d t:tt)*) => { crate::rule::table::$d next!($d($d t)*) };
        }

        #[allow(unused_imports, reason = "a table may have no setter the generated sheets use")]
        pub(crate) use $mac;
    };

    (
        (sample, $f:ident, $start:tt, $Rec:ident, $check:ident)
        $(keywords { $($kname:ident, $kdoc:literal, $kcamel:ident, |$ks:ident| $kset:expr;)* })?
        $(text_flags { $($tname:ident, $tdoc:literal, $tcamel:ident, |$tt:ident| $tset:expr;)* })?
        $(rounded { $($rname:ident, $rdoc:literal, $rcamel:ident, $rpoints:expr;)* })?
        $(side_colors { $($cname:ident, $cdoc:literal, $ccamel:ident, |$cp:ident, $cc:ident| $cset:expr;)* })?
        $(spacing { $($sname:ident, $spx:ident, $sdoc:literal, $scamel:ident, |$ss:ident, $sv:ident| $sset:expr;)* })?
        $(lengths {
            $($lname:ident, $lpx:ident, $lfrac:ident, $lfull:ident, $lauto:ident, $lwhat:literal, $lcamel:ident,
              |$ls:ident, $ll:ident| $lset:expr;)*
        })?
        methods {
            $(
                $(#[$m:meta])*
                pub fn $name:ident ($($recv:ident)+ $(, $arg:ident : $ty:ty)* $(,)?) -> Self
                    as $camel:ident ($($kind:tt),*) $body:block
            )*
        }
    ) => {
        #[test]
        fn $f() {
            $($($check(stringify!($kname), $start.$kname(), $Rec::default().$kname());)*)?
            $($($check(stringify!($tname), $start.$tname(), $Rec::default().$tname());)*)?
            $($($check(stringify!($rname), $start.$rname(), $Rec::default().$rname());)*)?
            $($(
                $check(
                    stringify!($cname),
                    $start.$cname(rule_sample!(Color)),
                    $Rec::default().$cname(rule_sample!(Color)),
                );
            )*)?
            $($(
                $check(
                    stringify!($sname),
                    $start.$sname(rule_sample!(Len)),
                    $Rec::default().$sname(rule_sample!(Len)),
                );
                $check(
                    stringify!($spx),
                    $start.$spx(rule_sample!(Len)),
                    $Rec::default().$spx(rule_sample!(Len)),
                );
            )*)?
            $($(
                $check(
                    stringify!($lname),
                    $start.$lname(rule_sample!(Len)),
                    $Rec::default().$lname(rule_sample!(Len)),
                );
                $check(
                    stringify!($lpx),
                    $start.$lpx(rule_sample!(Len)),
                    $Rec::default().$lpx(rule_sample!(Len)),
                );
                $check(
                    stringify!($lfrac),
                    $start.$lfrac(1.0, 3.0),
                    $Rec::default().$lfrac(1.0, 3.0),
                );
                $check(stringify!($lfull), $start.$lfull(), $Rec::default().$lfull());
                $check(stringify!($lauto), $start.$lauto(), $Rec::default().$lauto());
            )*)?
            $(
                $check(
                    stringify!($name),
                    $start.$name($(rule_sample!($kind)),*),
                    $Rec::default().$name($(rule_sample!($kind)),*),
                );
            )*
        }
    };
}

/// Which of a spacing setter's twins wrote a length.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Unit {
    /// Spacing units: `p`.
    Units,
    /// Points: `p_px`.
    Points,
}

/// Which of a length setter's five spellings wrote a length.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Length {
    Units(rule_store!(Len)),
    Points(rule_store!(Len)),
    Frac(Shared<(rule_store!(Len), rule_store!(Len))>),
    Full,
    Auto,
}

crate::tw::layout_table!(rule_setters, enum, LayoutSetting);
crate::tw::grid_table!(rule_setters, enum, GridSetting);
crate::tw::paint_table!(rule_setters, enum, PaintSetting);
crate::tw::text_table!(rule_setters, enum, TextSetting);
crate::tw::node_table!(rule_setters, enum, NodeSetting);
crate::tw::behavior_table!(rule_setters, enum, BehaviorSetting);
crate::tw::facts_table!(rule_setters, enum, FactSetting);
#[cfg(feature = "inspect")]
crate::tw::layout_table!(rule_setters, written, LayoutSetting);
#[cfg(feature = "inspect")]
crate::tw::grid_table!(rule_setters, written, GridSetting);
#[cfg(feature = "inspect")]
crate::tw::paint_table!(rule_setters, written, PaintSetting);
#[cfg(feature = "inspect")]
crate::tw::text_table!(rule_setters, written, TextSetting);
#[cfg(feature = "inspect")]
crate::tw::node_table!(rule_setters, written, NodeSetting);
#[cfg(feature = "inspect")]
crate::tw::behavior_table!(rule_setters, written, BehaviorSetting);
#[cfg(feature = "inspect")]
crate::tw::facts_table!(rule_setters, written, FactSetting);
#[cfg(feature = "inspect")]
crate::tw::state_paint_table!(rule_setters, written, StatePaint);
#[cfg(feature = "inspect")]
crate::tw::box_state_table!(rule_setters, written, BoxStatePaint);
crate::tw::state_paint_table!(rule_setters, enum, StatePaint);
crate::tw::box_state_table!(rule_setters, enum, BoxStatePaint);

/// One call of a rule body.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Setting {
    Layout(LayoutSetting),
    Grid(GridSetting),
    Paint(PaintSetting),
    Text(TextSetting),
    Node(NodeSetting),
    Behavior(BehaviorSetting),
    Fact(FactSetting),
    /// `hover(|p| …)` and the other states: the paint the state changes.
    State(State, Shared<[StatePaint]>),
    Descendants(Shared<(Match, Recorded<Setting>)>),
    Children(Shared<(Match, Recorded<Setting>)>),
    Has(Shared<(Match, Recorded<BoxSetting>)>),
    HasChild(Shared<(Match, Recorded<BoxSetting>)>),
}

/// One call of a `has` rule's body: `BoxTw`'s setters.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum BoxSetting {
    Layout(LayoutSetting),
    Grid(GridSetting),
    Paint(PaintSetting),
    Hover(Shared<[BoxStatePaint]>),
}

/// A body's settings, in order, and where they were written. Two bodies are
/// equal, and hash the same, by their settings alone: where they were written
/// is not part of them, so builds with and without `inspect` hash alike.
///
/// A generated sheet's bodies are `static` tables, which [`rule_table!`] writes.
#[derive(Clone, Debug)]
pub(crate) struct Recorded<S: 'static> {
    pub(crate) settings: Shared<[S]>,
    /// The source in force from a setting on: a `from`'s, until the next, or
    /// the call that wrote a setting no `from` covers, for it alone.
    #[cfg(feature = "inspect")]
    pub(crate) sources: Shared<[(usize, Source)]>,
}

impl<S: PartialEq> PartialEq for Recorded<S> {
    fn eq(&self, other: &Self) -> bool {
        self.settings == other.settings
    }
}

impl<S: Eq> Eq for Recorded<S> {}

impl<S: Hash> Hash for Recorded<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.settings.hash(state);
    }
}

/// A body being recorded.
#[derive(Debug)]
struct Recording<S> {
    settings: Vec<S>,
    #[cfg(feature = "inspect")]
    sources: Vec<(usize, Source)>,
}

impl<S> Default for Recording<S> {
    fn default() -> Self {
        Self {
            settings: Vec::new(),
            #[cfg(feature = "inspect")]
            sources: Vec::new(),
        }
    }
}

impl<S> Recording<S> {
    #[cfg_attr(feature = "inspect", track_caller)]
    fn push(&mut self, setting: S, covered: Covered) {
        #[cfg(feature = "inspect")]
        if covered == Covered::Not {
            let at = Source::Rust(std::panic::Location::caller());
            self.sources.push((self.settings.len(), at));
        }
        #[cfg(not(feature = "inspect"))]
        let _ = covered;
        self.settings.push(setting);
    }

    fn done(self) -> Recorded<S> {
        Recorded {
            settings: self.settings.into(),
            #[cfg(feature = "inspect")]
            sources: self.sources.into(),
        }
    }
}

impl<S: Replayed> Recorded<S> {
    /// `t` with each setting made on it by `set`, each from where it was
    /// written.
    fn replay<T: Noted>(&self, t: T, set: impl Fn(T, &S) -> T) -> T {
        #[cfg(feature = "inspect")]
        {
            let mut sources = self.sources.iter().peekable();
            let mut t = t;
            for (at, setting) in self.settings.iter().enumerate() {
                let mut call = None;
                while let Some((_, source)) = sources.next_if(|(from, _)| *from == at) {
                    match source {
                        Source::Rust(_) => call = Some(*source),
                        Source::Shadcn { .. } => t = t.sourced_from(*source),
                    }
                }
                let written = |t: T| match crate::tw::tracing().then(|| setting.written()).flatten()
                {
                    Some(written) => t.written(written, |t| set(t, setting)),
                    None => set(t, setting),
                };
                t = match call {
                    Some(call) => t.noted_at(call, written),
                    None => written(t),
                };
            }
            sources.fold(t, |t, (_, source)| t.sourced_from(*source))
        }
        #[cfg(not(feature = "inspect"))]
        self.settings.iter().fold(t, set)
    }
}

/// Whether a `from` covers the settings a recorder writes next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Covered {
    #[default]
    Not,
    #[cfg(test)]
    ByFrom,
}

/// What a body is replayed on: its sources set as a body's calls set them.
trait Noted: Sized {
    #[cfg(feature = "inspect")]
    fn sourced_from(self, source: Source) -> Self;
    #[cfg(feature = "inspect")]
    fn noted_at(self, at: Source, set: impl FnOnce(Self) -> Self) -> Self;
    #[cfg(feature = "inspect")]
    fn written(self, written: String, set: impl FnOnce(Self) -> Self) -> Self;
}

impl Noted for Tw {
    #[cfg(feature = "inspect")]
    fn sourced_from(self, source: Source) -> Self {
        Tw::sourced_from(self, source)
    }

    #[cfg(feature = "inspect")]
    fn noted_at(self, at: Source, set: impl FnOnce(Self) -> Self) -> Self {
        Tw::noted_at(self, at, set)
    }

    #[cfg(feature = "inspect")]
    fn written(self, written: String, set: impl FnOnce(Self) -> Self) -> Self {
        Tw::written(self, written, set)
    }
}

impl Noted for BoxTw {
    #[cfg(feature = "inspect")]
    fn sourced_from(self, source: Source) -> Self {
        BoxTw::sourced_from(self, source)
    }

    #[cfg(feature = "inspect")]
    fn noted_at(self, at: Source, set: impl FnOnce(Self) -> Self) -> Self {
        BoxTw::noted_at(self, at, set)
    }

    #[cfg(feature = "inspect")]
    fn written(self, written: String, set: impl FnOnce(Self) -> Self) -> Self {
        BoxTw::written(self, written, set)
    }
}

/// What a body holds: settings that say how a rule wrote their values.
pub(crate) trait Replayed {
    /// The setting's values as the rule wrote them, if one names a token.
    #[cfg(feature = "inspect")]
    fn written(&self) -> Option<String>;
}

impl Replayed for Setting {
    #[cfg(feature = "inspect")]
    fn written(&self) -> Option<String> {
        match self {
            Self::Layout(setting) => setting.written(),
            Self::Grid(setting) => setting.written(),
            Self::Paint(setting) => setting.written(),
            Self::Text(setting) => setting.written(),
            Self::Node(setting) => setting.written(),
            Self::Behavior(setting) => setting.written(),
            Self::Fact(setting) => setting.written(),
            Self::State(_, settings) => written_all(settings.iter().map(StatePaint::written)),
            // A nested body's settings say their own.
            Self::Descendants(_) | Self::Children(_) | Self::Has(_) | Self::HasChild(_) => None,
        }
    }
}

impl Replayed for BoxSetting {
    #[cfg(feature = "inspect")]
    fn written(&self) -> Option<String> {
        match self {
            Self::Layout(setting) => setting.written(),
            Self::Grid(setting) => setting.written(),
            Self::Paint(setting) => setting.written(),
            Self::Hover(settings) => written_all(settings.iter().map(BoxStatePaint::written)),
        }
    }
}

/// A state's settings as the rule wrote them, if one names a token: the
/// state is noted once, for all of them.
#[cfg(feature = "inspect")]
fn written_all(settings: impl Iterator<Item = Option<String>>) -> Option<String> {
    let written: Vec<String> = settings.flatten().collect();
    (!written.is_empty()).then(|| written.join("; "))
}

crate::tw::layout_table!(rule_setters, apply, layout, Tw, LayoutSetting);
crate::tw::layout_table!(rule_setters, apply, layout_box, BoxTw, LayoutSetting);
crate::tw::grid_table!(rule_setters, apply, grid, Tw, GridSetting);
crate::tw::grid_table!(rule_setters, apply, grid_box, BoxTw, GridSetting);
crate::tw::paint_table!(rule_setters, apply, paint, Tw, PaintSetting);
crate::tw::paint_table!(rule_setters, apply, paint_box, BoxTw, PaintSetting);
crate::tw::text_table!(rule_setters, apply, text, Tw, TextSetting);
crate::tw::node_table!(rule_setters, apply, node, Tw, NodeSetting);
crate::tw::behavior_table!(rule_setters, apply, behavior, Tw, BehaviorSetting);
crate::tw::facts_table!(rule_setters, apply, fact, Tw, FactSetting);
crate::tw::state_paint_table!(rule_setters, apply, state_paint, Paint, StatePaint);
crate::tw::box_state_table!(rule_setters, apply, box_state, BoxState, BoxStatePaint);

impl Setting {
    fn apply(&self, t: Tw, k: &Tokens) -> Tw {
        match self {
            Self::Layout(setting) => layout(t, setting, k),
            Self::Grid(setting) => grid(t, setting, k),
            Self::Paint(setting) => paint(t, setting, k),
            Self::Text(setting) => text(t, setting, k),
            Self::Node(setting) => node(t, setting, k),
            Self::Behavior(setting) => behavior(t, setting, k),
            Self::Fact(setting) => fact(t, setting, k),
            Self::State(state, settings) => {
                let paint = |p: Paint| settings.iter().fold(p, |p, s| state_paint(p, s, k));
                match state {
                    State::GroupHover => t.group_hover(paint),
                    State::Hover => t.hover(paint),
                    State::FocusWithin => t.focus_within(paint),
                    State::Focus => t.focus(paint),
                    State::Highlighted => t.highlighted(paint),
                    State::Active => t.active(paint),
                    State::DragAccepts => t.drag_accepts(paint),
                    State::DragOver => t.drag_over(paint),
                    State::DragLifted => t.drag_lifted(paint),
                }
            }
            Self::Descendants(rule) => {
                let (when, body) = &**rule;
                t.descendants(*when, |t| replay(t, body, k))
            }
            Self::Children(rule) => {
                let (when, body) = &**rule;
                t.children(*when, |t| replay(t, body, k))
            }
            Self::Has(rule) => {
                let (when, body) = &**rule;
                t.has(*when, |b| body.replay(b, |b, s| s.apply(b, k)))
            }
            Self::HasChild(rule) => {
                let (when, body) = &**rule;
                t.has_child(*when, |b| body.replay(b, |b, s| s.apply(b, k)))
            }
        }
    }
}

impl BoxSetting {
    fn apply(&self, b: BoxTw, k: &Tokens) -> BoxTw {
        match self {
            Self::Layout(setting) => layout_box(b, setting, k),
            Self::Grid(setting) => grid_box(b, setting, k),
            Self::Paint(setting) => paint_box(b, setting, k),
            Self::Hover(settings) => b.hover(|s| {
                settings
                    .iter()
                    .fold(s, |s, setting| box_state(s, setting, k))
            }),
        }
    }
}

fn replay(t: Tw, body: &Recorded<Setting>, k: &Tokens) -> Tw {
    body.replay(t, |t, setting| setting.apply(t, k))
}

/// A generated sheet's rule body.
pub(crate) type Table = Recorded<Setting>;

/// A rule body as data: what it sets, in the order it was written, and the
/// hash of that, taken once.
#[derive(Clone, Debug)]
pub(crate) struct Rule {
    body: Recorded<Setting>,
    hash: u64,
}

impl PartialEq for Rule {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash && self.body == other.body
    }
}

impl Eq for Rule {}

impl Hash for Rule {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.hash.hash(state);
    }
}

impl Rule {
    /// What `body` sets, recorded now.
    pub(crate) fn record(body: impl FnOnce(RuleTw) -> RuleTw) -> Self {
        Self::of(body(RuleTw::default()).body.done())
    }

    /// What a generated sheet's table sets.
    pub(crate) fn of_static(table: &'static Table) -> Self {
        Self::of(table.clone())
    }

    fn of(body: Recorded<Setting>) -> Self {
        Self {
            hash: content_hash(&body),
            body,
        }
    }

    /// The hash of what the rule sets, the same in every build and on every
    /// target.
    pub(crate) fn content_hash(&self) -> u64 {
        self.hash
    }

    /// `t` with the settings made on it through `Tw`'s own setters, in order,
    /// each value resolved against `k`.
    pub(crate) fn apply(&self, t: Tw, k: &Tokens) -> Tw {
        replay(t, &self.body, k)
    }
}

/// A value stored as given, compared and hashed exactly: a type whose
/// equality is not `Eq` (it holds floats) says how by [`Exact`].
#[derive(Clone, Debug)]
pub(crate) struct Plain<T>(pub(crate) T);

impl<T: Exact> PartialEq for Plain<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0.same(&other.0)
    }
}

impl<T: Exact> Eq for Plain<T> {}

impl<T: Exact> Hash for Plain<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.key(state);
    }
}

/// Equality and a hash that agree, for a stored value: bit for bit where the
/// value holds floats.
pub(crate) trait Exact {
    fn same(&self, other: &Self) -> bool;
    fn key<H: Hasher>(&self, state: &mut H);
}

impl<T: Eq + Hash> Exact for T {
    fn same(&self, other: &Self) -> bool {
        self == other
    }

    fn key<H: Hasher>(&self, state: &mut H) {
        self.hash(state);
    }
}

// Deriving `Hash` on one of these types means deleting its impl here, which
// would otherwise overlap the blanket impl above.
impl Exact for Opacity {
    fn same(&self, other: &Self) -> bool {
        F32(f32::from(*self)) == F32(f32::from(*other))
    }

    fn key<H: Hasher>(&self, state: &mut H) {
        F32(f32::from(*self)).hash(state);
    }
}

impl Exact for Tracking {
    fn same(&self, other: &Self) -> bool {
        self.bits() == other.bits()
    }

    fn key<H: Hasher>(&self, state: &mut H) {
        self.bits().hash(state);
    }
}

impl Exact for Shared<TextSpec> {
    fn same(&self, other: &Self) -> bool {
        (**self).same(other)
    }

    fn key<H: Hasher>(&self, state: &mut H) {
        (**self).key(state);
    }
}

impl Exact for TextSpec {
    fn same(&self, other: &Self) -> bool {
        F32(self.size) == F32(other.size)
            && F32(self.line_height) == F32(other.line_height)
            && self.family == other.family
            && self.weight == other.weight
    }

    fn key<H: Hasher>(&self, state: &mut H) {
        (
            F32(self.size),
            F32(self.line_height),
            &self.family,
            self.weight,
        )
            .hash(state);
    }
}

/// A grid track list, as a setting stores it.
#[derive(Clone, Debug)]
pub(crate) struct TrackList(pub(crate) Shared<[Track]>);

impl Exact for Shared<TrackList> {
    fn same(&self, other: &Self) -> bool {
        (**self).same(other)
    }

    fn key<H: Hasher>(&self, state: &mut H) {
        (**self).key(state);
    }
}

impl Exact for TrackList {
    fn same(&self, other: &Self) -> bool {
        self.0
            .iter()
            .map(Track::bits)
            .eq(other.0.iter().map(Track::bits))
    }

    fn key<H: Hasher>(&self, state: &mut H) {
        self.0.len().hash(state);
        for track in self.0.iter() {
            track.bits().hash(state);
        }
    }
}

/// Records a rule body: `Tw`'s setters.
#[derive(Debug, Default)]
pub struct RuleTw {
    body: Recording<Setting>,
    from: Covered,
}

impl RuleTw {
    #[cfg_attr(feature = "inspect", track_caller)]
    fn push(mut self, setting: Setting) -> Self {
        self.body.push(setting, self.from);
        self
    }

    #[cfg_attr(feature = "inspect", track_caller)]
    fn state(self, state: State, paint: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.push(Setting::State(
            state,
            paint(RulePaint::default()).settings.into(),
        ))
    }

    /// As [`Tw::from`]: the settings after this, up to the next `from`, were
    /// written for `class` at `file:line` of a shadcn sheet. Kept with the
    /// `inspect` feature only, and never part of what the rule is.
    #[must_use]
    #[cfg(test)]
    pub(crate) fn from(mut self, file: &'static str, line: u32, class: &'static str) -> Self {
        #[cfg(feature = "inspect")]
        {
            let at = Source::Shadcn { file, line, class };
            self.body.sources.push((self.body.settings.len(), at));
        }
        #[cfg(not(feature = "inspect"))]
        let _ = (file, line, class);
        self.from = Covered::ByFrom;
        self
    }

    /// As [`Tw::group_hover`].
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn group_hover(self, paint: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::GroupHover, paint)
    }

    /// As [`Tw::hover`].
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn hover(self, paint: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::Hover, paint)
    }

    /// As [`Tw::focus_within`].
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn focus_within(self, paint: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::FocusWithin, paint)
    }

    /// As [`Tw::focus`].
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn focus(self, paint: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::Focus, paint)
    }

    /// As [`Tw::highlighted`].
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn highlighted(self, paint: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::Highlighted, paint)
    }

    /// As [`Tw::active`].
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn active(self, paint: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::Active, paint)
    }

    /// As [`Tw::drag_accepts`].
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn drag_accepts(self, paint: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::DragAccepts, paint)
    }

    /// As [`Tw::drag_over`].
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn drag_over(self, paint: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::DragOver, paint)
    }

    /// As [`Tw::drag_lifted`].
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn drag_lifted(self, paint: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::DragLifted, paint)
    }

    /// As [`Tw::descendants`].
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn descendants(self, when: Match, body: impl FnOnce(RuleTw) -> RuleTw) -> Self {
        self.push(Setting::Descendants(Shared::new((
            when,
            body(RuleTw::default()).body.done(),
        ))))
    }

    /// As [`Tw::children`].
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn children(self, when: Match, body: impl FnOnce(RuleTw) -> RuleTw) -> Self {
        self.push(Setting::Children(Shared::new((
            when,
            body(RuleTw::default()).body.done(),
        ))))
    }

    /// As [`Tw::has`].
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn has(self, when: Match, body: impl FnOnce(RuleBox) -> RuleBox) -> Self {
        self.push(Setting::Has(Shared::new((
            when,
            body(RuleBox::default()).body.done(),
        ))))
    }

    /// As [`Tw::has_child`].
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn has_child(self, when: Match, body: impl FnOnce(RuleBox) -> RuleBox) -> Self {
        self.push(Setting::HasChild(Shared::new((
            when,
            body(RuleBox::default()).body.done(),
        ))))
    }
}

/// Records a [`has`](Tw::has) rule's body: the box classes it may set.
#[derive(Debug, Default)]
pub struct RuleBox {
    body: Recording<BoxSetting>,
}

impl RuleBox {
    #[cfg_attr(feature = "inspect", track_caller)]
    fn push(mut self, setting: BoxSetting) -> Self {
        self.body.push(setting, Covered::Not);
        self
    }

    /// `hover:`, for the node the `has` rule is on: [`BoxState`]'s setters.
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn hover(self, paint: impl FnOnce(RuleBoxState) -> RuleBoxState) -> Self {
        self.push(BoxSetting::Hover(
            paint(RuleBoxState::default()).settings.into(),
        ))
    }
}

/// Records a state's paint: [`Paint`]'s setters.
#[derive(Debug, Default)]
pub struct RulePaint {
    settings: Vec<StatePaint>,
}

impl RulePaint {
    fn push(mut self, setting: StatePaint) -> Self {
        self.settings.push(setting);
        self
    }
}

/// Records a `has` rule's hover: [`BoxState`]'s setters.
#[derive(Debug, Default)]
pub struct RuleBoxState {
    settings: Vec<BoxStatePaint>,
}

impl RuleBoxState {
    fn push(mut self, setting: BoxStatePaint) -> Self {
        self.settings.push(setting);
        self
    }
}

crate::tw::layout_table!(
    rule_setters,
    record,
    RuleTw,
    LayoutSetting,
    (Setting::Layout)
);
crate::tw::layout_table!(
    rule_setters,
    record,
    RuleBox,
    LayoutSetting,
    (BoxSetting::Layout)
);
crate::tw::grid_table!(rule_setters, record, RuleTw, GridSetting, (Setting::Grid));
crate::tw::grid_table!(
    rule_setters,
    record,
    RuleBox,
    GridSetting,
    (BoxSetting::Grid)
);
crate::tw::paint_table!(rule_setters, record, RuleTw, PaintSetting, (Setting::Paint));
crate::tw::paint_table!(
    rule_setters,
    record,
    RuleBox,
    PaintSetting,
    (BoxSetting::Paint)
);
crate::tw::text_table!(rule_setters, record, RuleTw, TextSetting, (Setting::Text));
crate::tw::node_table!(rule_setters, record, RuleTw, NodeSetting, (Setting::Node));
crate::tw::behavior_table!(
    rule_setters,
    record,
    RuleTw,
    BehaviorSetting,
    (Setting::Behavior)
);
crate::tw::facts_table!(rule_setters, record, RuleTw, FactSetting, (Setting::Fact));
crate::tw::state_paint_table!(
    rule_setters,
    record,
    RulePaint,
    StatePaint,
    (std::convert::identity)
);
crate::tw::box_state_table!(
    rule_setters,
    record,
    RuleBoxState,
    BoxStatePaint,
    (std::convert::identity)
);

crate::tw::layout_table!(rule_setters, table, layout_static, LayoutSetting, $);
crate::tw::grid_table!(rule_setters, table, grid_static, GridSetting, $);
crate::tw::paint_table!(rule_setters, table, paint_static, PaintSetting, $);
crate::tw::text_table!(rule_setters, table, text_static, TextSetting, $);
crate::tw::node_table!(rule_setters, table, node_static, NodeSetting, $);
crate::tw::behavior_table!(rule_setters, table, behavior_static, BehaviorSetting, $);
crate::tw::facts_table!(rule_setters, table, fact_static, FactSetting, $);
crate::tw::state_paint_table!(rule_setters, table, state_paint_static, StatePaint, $);
crate::tw::box_state_table!(rule_setters, table, box_state_static, BoxStatePaint, $);

#[cfg(test)]
mod tests;

// A generated sheet's tables hold one `Setting` per class: each byte of it is
// thousands in the release wasm. 48 bytes before the wide payloads moved
// behind `Shared`.
#[cfg(target_arch = "wasm32")]
#[allow(
    clippy::disallowed_macros,
    reason = "evaluated when compiling: it cannot panic"
)]
const _: () = assert!(std::mem::size_of::<Setting>() <= 20);
