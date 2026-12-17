//! The tooltip's part, and how it is drawn without a preset.

/// TODO(prose): the anatomy of a tooltip: shadcn's `tooltip`, of which eggshell draws the content. The arrow takes its colour from the content's background.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Part {
    /// TODO(prose): the box that holds what the tooltip says.
    Content,
}

impl crate::sheet::Part for Part {
    const SOURCE: &'static str = "tooltip.tsx";

    fn slot(self) -> &'static str {
        "tooltip-content"
    }
}
