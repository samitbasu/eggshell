//! `Tw`'s setters as tables: each table is a macro that hands its rows to
//! another, so that one list makes both the setters here and the recorded
//! form of a rule in [`crate::rule`].
//!
//! A table is written
//!
//! ```text
//! macro_rules! layout_table {
//!     ($emit:path $(, $mode:tt)*) => { $emit! { ($($mode),*) keywords { … } methods { … } } };
//! }
//! ```
//!
//! Its families, each optional but in this order:
//!
//! - `keywords`: `name, "doc", Camel, |s| set;`, a setter taking nothing that
//!   writes layout.
//! - `text_flags`: the same, writing text classes.
//! - `rounded`: `name, "doc", Camel, rounding;`, a corner radius.
//! - `side_colors`: `name, "doc", Camel, |p, c| set;`, a border colour.
//! - `spacing`: `name, name_px, "doc", Camel, |s, v| set;`, a length in
//!   spacing units and its twin in points.
//! - `lengths`: `name, px, frac, full, auto, "what", Camel, |s, l| set;`, the
//!   five spellings of a length.
//! - `methods`: whole setters, `pub fn name(self, args) -> Self as Camel(kinds) { body }`,
//!   with one kind per argument (see [`crate::rule`]).

/// Writes a table's setters, inside an `impl` block.
macro_rules! tw_setters {
    (
        ($($mode:tt),*)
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
        $($(
            #[doc = $kdoc]
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn $kname(self) -> Self {
                self.with_layout(|$ks| $kset)
            }
        )*)?

        $($(
            #[doc = $tdoc]
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn $tname(self) -> Self {
                self.texted(|$tt| $tset)
            }
        )*)?

        $($(
            #[doc = $rdoc]
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn $rname(self) -> Self {
                self.shaped(|p| p.round($rpoints))
            }
        )*)?

        $($(
            #[doc = $cdoc]
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn $cname(self, color: impl Into<Color32>) -> Self {
                self.painted(|$cp| { let $cc = Some(color.into()); $cset })
            }
        )*)?

        $($(
            #[doc = $sdoc]
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn $sname(self, units: f32) -> Self {
                self.spaced(|$ss| { let $sv = units; $sset })
            }

            #[doc = concat!("[`", stringify!($sname), "`](Self::", stringify!($sname), ") in points.")]
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn $spx(self, points: f32) -> Self {
                self.with_layout(|$ss| { let $sv = points; $sset })
            }
        )*)?

        $($(
            #[doc = concat!("Sets ", $lwhat, " in spacing units.")]
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn $lname(self, units: f32) -> Self {
                self.spaced(|$ls| { let $ll = Len::Length(units); $lset })
            }

            #[doc = concat!("Sets ", $lwhat, " in points.")]
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn $lpx(self, points: f32) -> Self {
                self.with_layout(|$ls| { let $ll = Len::Length(points); $lset })
            }

            #[doc = concat!("Sets ", $lwhat, " to the fraction `numerator / denominator` of the parent.")]
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn $lfrac(self, numerator: f32, denominator: f32) -> Self {
                self.with_layout(|$ls| { let $ll = Len::fraction(numerator, denominator); $lset })
            }

            #[doc = concat!("Sets ", $lwhat, " to 100% of the parent.")]
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn $lfull(self) -> Self {
                self.with_layout(|$ls| { let $ll = Len::Fraction(1.0); $lset })
            }

            #[doc = concat!("Sets ", $lwhat, " to `auto`.")]
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn $lauto(self) -> Self {
                self.with_layout(|$ls| { let $ll = Len::Auto; $lset })
            }
        )*)?

        $(
            $(#[$m])*
            pub fn $name($($recv)+ $(, $arg: $ty)*) -> Self $body
        )*
    };
}

pub(crate) use tw_setters;
