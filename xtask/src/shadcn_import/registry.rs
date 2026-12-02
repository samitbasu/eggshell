//! shadcn's list of styles, `apps/v4/registry/styles.tsx`, and the font and
//! base colour each style's Radix preset (`registry/config.ts`) pairs it with.

use anyhow::{Context as _, Result, bail};

/// One of shadcn's styles, as its registry describes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Style {
    /// The name, as in `style-<name>.css`.
    pub name: String,
    /// The display name, which is also `ShadcnStyle`'s variant.
    pub title: String,
    pub description: String,
    /// The body font of the style's preset, as shadcn names it (`inter`).
    pub font: String,
    /// The heading font, if the preset gives headings their own.
    pub font_heading: Option<String>,
    /// The preset's base colour (`neutral`, `taupe`).
    pub base_color: String,
}

/// The styles of `styles_tsx`'s `STYLES`, in its order, each with what the
/// Radix preset of `config_ts` pairs it with.
pub fn styles(styles_tsx: &str, config_ts: &str) -> Result<Vec<Style>> {
    let start = styles_tsx
        .find("export const STYLES = [")
        .context("no `export const STYLES = [` in registry/styles.tsx")?;
    let list = &styles_tsx[start..];
    let list = &list[..list.find("] as const").unwrap_or(list.len())];
    let mut out = Vec::new();
    for entry in list.split("name: \"").skip(1) {
        let name = literal_head(entry).context("an unterminated style name")?;
        let title = field(entry, "title").with_context(|| format!("style `{name}`"))?;
        let description = field(entry, "description").with_context(|| format!("style `{name}`"))?;
        let preset = preset(config_ts, &format!("radix-{name}"))?;
        let font_heading = field(preset, "fontHeading")?;
        out.push(Style {
            font: field(preset, "font")?.to_owned(),
            font_heading: (font_heading != "inherit").then(|| font_heading.to_owned()),
            base_color: field(preset, "baseColor")?.to_owned(),
            name: name.to_owned(),
            title: title.to_owned(),
            description: description.trim_end_matches('.').to_owned(),
        });
    }
    if out.is_empty() {
        bail!("registry/styles.tsx's `STYLES` names no style");
    }
    Ok(out)
}

/// The text of `config_ts`'s preset named `name`, up to the next preset.
fn preset<'a>(config_ts: &'a str, name: &str) -> Result<&'a str> {
    let marker = format!("name: \"{name}\"");
    let at = config_ts
        .find(&marker)
        .with_context(|| format!("no preset `{name}` in registry/config.ts"))?;
    let rest = &config_ts[at + marker.len()..];
    Ok(&rest[..rest.find("name: \"").unwrap_or(rest.len())])
}

/// The string literal of the first `key: "…"` in `text`.
fn field<'a>(text: &'a str, key: &str) -> Result<&'a str> {
    let marker = format!("{key}: \"");
    text.find(&marker)
        .and_then(|at| literal_head(&text[at + marker.len()..]))
        .with_context(|| format!("no `{key}: \"…\"`"))
}

/// `text` up to the quote that closes it.
fn literal_head(text: &str) -> Option<&str> {
    text.find('"').map(|end| &text[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    const STYLES_TSX: &str = r#"export const STYLES = [
  {
    name: "vega",
    title: "Vega",
    description: "Clean, neutral, and familiar",
    icon: (
      <svg width="128" color="currentColor"></svg>
    ),
  },
  {
    name: "sera",
    title: "Sera",
    description: "Editorial and typographic.",
    icon: <svg />,
  },
] as const

export type Style = (typeof STYLES)[number]
"#;

    const CONFIG_TS: &str = r#"export const PRESETS: Preset[] = [
  {
    name: "radix-vega",
    style: "vega",
    baseColor: "neutral",
    font: "inter",
    fontHeading: "inherit",
  },
  {
    name: "base-vega",
    font: "geist",
    fontHeading: "inherit",
  },
  {
    name: "radix-sera",
    style: "sera",
    baseColor: "taupe",
    font: "noto-sans",
    fontHeading: "playfair-display",
  },
]"#;

    #[test]
    fn the_registry_lists_each_style_with_its_radix_preset() {
        let styles = styles(STYLES_TSX, CONFIG_TS).unwrap();
        assert_eq!(
            styles,
            [
                Style {
                    name: "vega".into(),
                    title: "Vega".into(),
                    description: "Clean, neutral, and familiar".into(),
                    font: "inter".into(),
                    font_heading: None,
                    base_color: "neutral".into(),
                },
                Style {
                    name: "sera".into(),
                    title: "Sera".into(),
                    description: "Editorial and typographic".into(),
                    font: "noto-sans".into(),
                    font_heading: Some("playfair-display".into()),
                    base_color: "taupe".into(),
                },
            ]
        );
    }

    #[test]
    fn a_style_without_a_radix_preset_is_an_error() {
        let config = CONFIG_TS.replace("radix-sera", "aria-sera");
        let error = styles(STYLES_TSX, &config).unwrap_err();
        assert!(format!("{error:#}").contains("radix-sera"), "{error:#}");
    }
}
