//! A tab's value keys its panel, so it must be a `Key`: `Hash` and `Debug`.
use eggshell_ui::Builder;
use eggshell_ui::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Lang {
    Rust,
    Html,
}

fn view(b: &mut Builder<'_, '_, ()>) {
    b.tabs("lang", Lang::Rust, [(Lang::Rust, "Rust"), (Lang::Html, "HTML")])
        .on_change(|_, _| {})
        .panel(|_, _| {});
}

fn main() {}
