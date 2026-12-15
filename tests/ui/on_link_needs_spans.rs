#![allow(dead_code)]
use eggshell_ui::{Builder, tw};

fn keyed_text_has_no_links(b: &mut Builder<'_, '_, ()>) {
    b.text_with_key("plain", tw(), "Plain").on_link(|_, _| {});
}

fn spans_take_them(b: &mut Builder<'_, '_, ()>) {
    b.spans_with_key("rich", tw(), "Rich").on_link(|_, _| {});
}

fn main() {}
