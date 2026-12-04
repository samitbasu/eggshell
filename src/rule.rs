//! A rule body as data: the setter calls it makes, recorded once by
//! [`RuleTw`] and replayed onto a [`Tw`] by [`Rule::apply`] through `Tw`'s own
//! setters. Every setter, its recorded form and its replay come from the
//! tables in `src/tw` (see `tw::table`), so the three cannot drift.
//!
//! Each argument of a table's setter has a *kind*, which says how the
//! recorder takes it, how a [`Setting`] stores it, and how it is passed back:
//!
//! - `Len`: a length or other number, a [`Value<f32>`].
//! - `Color`: a colour, a [`Value<Color32>`].
//! - `TextSize`: a step of the text scale, a [`Value<TextSize>`].
//! - `Shadow`: a box shadow, a [`Value<Shadow>`].
//! - `Tracks`: a grid track list, taken as `&[Track]`.
//! - `[T]`: any other `Copy` value, as is.
//! - `{T}`: any other `Clone` value, as is.
//!
//! A [`Value`] is a literal, a token, or an op over values; it is resolved
//! against the [`Tokens`] when the rule is applied, so a rule written once
//! follows the tokens of the style it is resolved in.

#![allow(dead_code, reason = "the sheet records rules from #569 on")]

use std::time::Duration;

use std::hash::{Hash, Hasher};

use egui::{Color32, FontFamily, Shadow};

use crate::contract::{Size, TextSize};
use crate::theme::Tokens;
use crate::tw::{BoxState, BoxTw, Paint, Reserve, State, Track};
use crate::{Aria, Match, Opacity, TextSpec, Tracking, Tw, Weight};

mod hash;
mod value;

pub(crate) use hash::content_hash;
pub(crate) use value::{F32, Value};

/// The recorder's parameter type for a kind.
macro_rules! rule_param {
    (Len) => { impl Into<Value<f32>> };
    (Color) => { impl Into<Value<Color32>> };
    (TextSize) => { impl Into<Value<TextSize>> };
    (Shadow) => { impl Into<Value<Shadow>> };
    (Tracks) => { &[Track] };
    ([$t:ty]) => { $t };
    ({$t:ty}) => { $t };
}

/// How a [`Setting`] stores a kind.
macro_rules! rule_store {
    (Len) => { Value<f32> };
    (Color) => { Value<Color32> };
    (TextSize) => { Value<TextSize> };
    (Shadow) => { Value<Shadow> };
    (Tracks) => { Plain<TrackList> };
    ([$t:ty]) => { Plain<$t> };
    ({$t:ty}) => { Plain<$t> };
}

/// The recorder's parameter, as stored.
macro_rules! rule_save {
    (Tracks, $v:expr) => {
        Plain(TrackList($v.to_vec()))
    };
    ([$t:ty], $v:expr) => {
        Plain($v)
    };
    ({$t:ty}, $v:expr) => {
        Plain($v)
    };
    ($kind:tt, $v:expr) => {
        $v.into()
    };
}

/// A stored value, by reference, as the setter takes it, resolved against
/// the tokens `$k`.
macro_rules! rule_pass {
    (Tracks, $v:expr, $k:expr) => {
        &$v.0.0
    };
    ([$t:ty], $v:expr, $k:expr) => {
        $v.0
    };
    ({$t:ty}, $v:expr, $k:expr) => {
        $v.0.clone()
    };
    ($kind:tt, $v:expr, $k:expr) => {
        $v.get($k)
    };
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
    (TextSize) => {
        crate::contract::TextSize {
            size: 12.0,
            line_height: 16.0,
        }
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
            $($camel($(rule_store!($kind)),*),)*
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
                        Length::Frac(numerator, denominator) => {
                            t.$lfrac(rule_pass!(Len, numerator, k), rule_pass!(Len, denominator, k))
                        }
                        Length::Full => t.$lfull(),
                        Length::Auto => t.$lauto(),
                    },
                )*)?
                $($E::$camel($($arg),*) => t.$name($(rule_pass!($kind, $arg, k)),*),)*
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
                pub(crate) fn $kname(self) -> Self {
                    self.push($wrap($E::$kcamel))
                }
            )*)?
            $($(
                #[doc = $tdoc]
                pub(crate) fn $tname(self) -> Self {
                    self.push($wrap($E::$tcamel))
                }
            )*)?
            $($(
                #[doc = $rdoc]
                pub(crate) fn $rname(self) -> Self {
                    self.push($wrap($E::$rcamel))
                }
            )*)?
            $($(
                #[doc = $cdoc]
                pub(crate) fn $cname(self, color: rule_param!(Color)) -> Self {
                    self.push($wrap($E::$ccamel(rule_save!(Color, color))))
                }
            )*)?
            $($(
                #[doc = $sdoc]
                pub(crate) fn $sname(self, units: rule_param!(Len)) -> Self {
                    self.push($wrap($E::$scamel(Unit::Units, rule_save!(Len, units))))
                }

                #[doc = concat!("[`", stringify!($sname), "`](Self::", stringify!($sname), ") in points.")]
                pub(crate) fn $spx(self, points: rule_param!(Len)) -> Self {
                    self.push($wrap($E::$scamel(Unit::Points, rule_save!(Len, points))))
                }
            )*)?
            $($(
                #[doc = concat!("Sets ", $lwhat, " in spacing units.")]
                pub(crate) fn $lname(self, units: rule_param!(Len)) -> Self {
                    self.push($wrap($E::$lcamel(Length::Units(rule_save!(Len, units)))))
                }

                #[doc = concat!("Sets ", $lwhat, " in points.")]
                pub(crate) fn $lpx(self, points: rule_param!(Len)) -> Self {
                    self.push($wrap($E::$lcamel(Length::Points(rule_save!(Len, points)))))
                }

                #[doc = concat!("Sets ", $lwhat, " to the fraction `numerator / denominator` of the parent.")]
                pub(crate) fn $lfrac(self, numerator: rule_param!(Len), denominator: rule_param!(Len)) -> Self {
                    self.push($wrap($E::$lcamel(Length::Frac(
                        rule_save!(Len, numerator),
                        rule_save!(Len, denominator),
                    ))))
                }

                #[doc = concat!("Sets ", $lwhat, " to 100% of the parent.")]
                pub(crate) fn $lfull(self) -> Self {
                    self.push($wrap($E::$lcamel(Length::Full)))
                }

                #[doc = concat!("Sets ", $lwhat, " to `auto`.")]
                pub(crate) fn $lauto(self) -> Self {
                    self.push($wrap($E::$lcamel(Length::Auto)))
                }
            )*)?
            $(
                $(#[$m])*
                pub(crate) fn $name(self $(, $arg: rule_param!($kind))*) -> Self {
                    self.push($wrap($E::$camel($(rule_save!($kind, $arg)),*)))
                }
            )*
        }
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
    Frac(rule_store!(Len), rule_store!(Len)),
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
    State(State, Vec<StatePaint>),
    Descendants(Match, Vec<Setting>),
    Children(Match, Vec<Setting>),
    Has(Match, Vec<BoxSetting>),
    HasChild(Match, Vec<BoxSetting>),
}

/// One call of a `has` rule's body: [`BoxTw`]'s setters.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum BoxSetting {
    Layout(LayoutSetting),
    Grid(GridSetting),
    Paint(PaintSetting),
    Hover(Vec<BoxStatePaint>),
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
                let style = |p: Paint| settings.iter().fold(p, |p, s| state_paint(p, s, k));
                match state {
                    State::GroupHover => t.group_hover(style),
                    State::Hover => t.hover(style),
                    State::FocusWithin => t.focus_within(style),
                    State::Focus => t.focus(style),
                    State::Highlighted => t.highlighted(style),
                    State::Active => t.active(style),
                    State::DragAccepts => t.drag_accepts(style),
                    State::DragOver => t.drag_over(style),
                    State::DragLifted => t.drag_lifted(style),
                }
            }
            Self::Descendants(when, body) => t.descendants(*when, |t| replay(t, body, k)),
            Self::Children(when, body) => t.children(*when, |t| replay(t, body, k)),
            Self::Has(when, body) => t.has(*when, |b| replay_box(b, body, k)),
            Self::HasChild(when, body) => t.has_child(*when, |b| replay_box(b, body, k)),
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

fn replay(t: Tw, settings: &[Setting], k: &Tokens) -> Tw {
    settings.iter().fold(t, |t, setting| setting.apply(t, k))
}

fn replay_box(b: BoxTw, settings: &[BoxSetting], k: &Tokens) -> BoxTw {
    settings.iter().fold(b, |b, setting| setting.apply(b, k))
}

/// A rule body as data: what it sets, in the order it was written, and the
/// hash of that, taken once.
#[derive(Clone, Debug)]
pub(crate) struct Rule {
    settings: Vec<Setting>,
    hash: u64,
}

impl PartialEq for Rule {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash && self.settings == other.settings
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
        let settings = body(RuleTw::default()).settings;
        Self {
            hash: content_hash(&settings),
            settings,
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
        replay(t, &self.settings, k)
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
pub(crate) struct TrackList(Vec<Track>);

impl Exact for TrackList {
    fn same(&self, other: &Self) -> bool {
        self.0
            .iter()
            .map(Track::bits)
            .eq(other.0.iter().map(Track::bits))
    }

    fn key<H: Hasher>(&self, state: &mut H) {
        self.0.len().hash(state);
        for track in &self.0 {
            track.bits().hash(state);
        }
    }
}

/// Records a rule body: `Tw`'s setters.
#[derive(Debug, Default)]
pub(crate) struct RuleTw {
    settings: Vec<Setting>,
}

impl RuleTw {
    fn push(mut self, setting: Setting) -> Self {
        self.settings.push(setting);
        self
    }

    fn state(self, state: State, style: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.push(Setting::State(state, style(RulePaint::default()).settings))
    }

    /// As [`Tw::group_hover`].
    pub(crate) fn group_hover(self, style: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::GroupHover, style)
    }

    /// As [`Tw::hover`].
    pub(crate) fn hover(self, style: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::Hover, style)
    }

    /// As [`Tw::focus_within`].
    pub(crate) fn focus_within(self, style: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::FocusWithin, style)
    }

    /// As [`Tw::focus`].
    pub(crate) fn focus(self, style: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::Focus, style)
    }

    /// As [`Tw::highlighted`].
    pub(crate) fn highlighted(self, style: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::Highlighted, style)
    }

    /// As [`Tw::active`].
    pub(crate) fn active(self, style: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::Active, style)
    }

    /// As [`Tw::drag_accepts`].
    pub(crate) fn drag_accepts(self, style: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::DragAccepts, style)
    }

    /// As [`Tw::drag_over`].
    pub(crate) fn drag_over(self, style: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::DragOver, style)
    }

    /// As [`Tw::drag_lifted`].
    pub(crate) fn drag_lifted(self, style: impl FnOnce(RulePaint) -> RulePaint) -> Self {
        self.state(State::DragLifted, style)
    }

    /// As [`Tw::descendants`].
    pub(crate) fn descendants(self, when: Match, body: impl FnOnce(RuleTw) -> RuleTw) -> Self {
        self.push(Setting::Descendants(when, body(RuleTw::default()).settings))
    }

    /// As [`Tw::children`].
    pub(crate) fn children(self, when: Match, body: impl FnOnce(RuleTw) -> RuleTw) -> Self {
        self.push(Setting::Children(when, body(RuleTw::default()).settings))
    }

    /// As [`Tw::has`].
    pub(crate) fn has(self, when: Match, body: impl FnOnce(RuleBox) -> RuleBox) -> Self {
        self.push(Setting::Has(when, body(RuleBox::default()).settings))
    }

    /// As [`Tw::has_child`].
    pub(crate) fn has_child(self, when: Match, body: impl FnOnce(RuleBox) -> RuleBox) -> Self {
        self.push(Setting::HasChild(when, body(RuleBox::default()).settings))
    }
}

/// Records a `has` rule's body: [`BoxTw`]'s setters.
#[derive(Debug, Default)]
pub(crate) struct RuleBox {
    settings: Vec<BoxSetting>,
}

impl RuleBox {
    fn push(mut self, setting: BoxSetting) -> Self {
        self.settings.push(setting);
        self
    }

    /// As [`BoxTw::hover`].
    pub(crate) fn hover(self, style: impl FnOnce(RuleBoxState) -> RuleBoxState) -> Self {
        self.push(BoxSetting::Hover(style(RuleBoxState::default()).settings))
    }
}

/// Records a state's paint: [`Paint`]'s setters.
#[derive(Debug, Default)]
pub(crate) struct RulePaint {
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
pub(crate) struct RuleBoxState {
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

#[cfg(test)]
mod tests;
