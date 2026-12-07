# Placeholder: highlighted code

Placeholder page for code highlighting: the prose is to be written. The fences below show Rust, TOML and shell, coloured when the site is built, and a language the highlighter does not know.

## Rust

```rust
use eggshell_ui::prelude::*;

/// A counter, the state of the app.
#[derive(Default)]
struct Counter {
    count: u32,
}

fn view<'f>(b: &mut Builder<'_, 'f, Counter>, app: &'f Counter) {
    b.div(tw().flex().gap(2.0), |b| {
        b.text(tw(), format!("Clicked {} times", app.count));
        b.button("add", "Add one").on_click(|app: &mut Counter| app.count += 1);
    });
}
```

## TOML

```toml
[package]
name = "counter" # a placeholder
edition = "2024"

[dependencies]
eggshell-ui = { version = "0.1", features = ["markdown"] }
```

## Shell

```sh
# Run the site natively, then in the browser.
cargo run -p eggshell-docs --release
cargo xtask web counter --port 8080 && echo "served"
```

## Not highlighted

```python
print("a language the highlighter does not know")
```
