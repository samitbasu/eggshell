//! TODO(prose)
//!
//! ```
//! use eggshell_ui::{Builder, tw};
//! use eggshell_ui::prelude::*;
//! use eggshell_ui::owned::markdown::Directives;
//!
//! struct Docs {
//!     page: String,
//! }
//!
//! fn view<'f>(b: &mut Builder<'_, 'f, Docs>, docs: &'f Docs, directives: &Directives<Docs>) {
//!     b.markdown("intro", "# Hello\n\nSee [the guide](guide.md).")
//!         .on_link(|docs: &mut Docs, href: &str| docs.page = href.to_owned())
//!         .directives(directives, docs)
//!         .add();
//! }
//! ```

mod build;
mod look;
mod parse;
mod syntax;
mod typeset;

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use crate::owned::options::Options;
use crate::{Builder, Key, Problem};
use egui::cache::{ComputerMut, FrameCache};

pub use eggshell_highlight::{Class, Highlights};
use look::Look;
pub use parse::{Heading, Level};
pub use typeset::{LineLength, Narrow, Typeset};

/// TODO(prose): a Markdown document's anatomy for the style's sheet. shadcn
/// has no Markdown component: these are eggshell's, and [`Typeset`] writes
/// their rules, after typeset.css. A thematic break (`---`) is a
/// [`separator`](crate::owned::separator).
///
/// TODO(prose): the keys its rules see: a heading's `data-[level=1..6]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Part {
    /// TODO(prose): the document.
    Root,
    /// TODO(prose): a paragraph, and a table cell's text.
    Paragraph,
    /// TODO(prose): a heading, keyed by its level.
    Heading,
    /// TODO(prose)
    Blockquote,
    /// TODO(prose): a fenced or indented code block's box.
    CodeBlock,
    /// TODO(prose): a code block's text, and the source of what is not shown.
    Code,
    /// TODO(prose)
    List,
    /// TODO(prose): a list item: its marker and its content.
    ListItem,
    /// TODO(prose)
    ListMarker,
    /// TODO(prose): the box of a construct the widget does not show.
    Unsupported,
    /// TODO(prose): the label naming it, and a pending image's alt text.
    UnsupportedLabel,
    /// The button in a code block's top right corner that copies the
    /// block's text. It shows while the pointer is over the block or it has
    /// focus, and always on a touch screen.
    CopyButton,
}

impl crate::sheet::Part for Part {
    const SOURCE: &'static str = "typeset.css";

    fn slot(self) -> &'static str {
        match self {
            Self::Root => "markdown",
            Self::Paragraph => "markdown-paragraph",
            Self::Heading => "markdown-heading",
            Self::Blockquote => "markdown-blockquote",
            Self::CodeBlock => "markdown-code-block",
            Self::Code => "markdown-code",
            Self::List => "markdown-list",
            Self::ListItem => "markdown-list-item",
            Self::ListMarker => "markdown-list-marker",
            Self::Unsupported => "markdown-unsupported",
            Self::UnsupportedLabel => "markdown-unsupported-label",
            Self::CopyButton => "markdown-copy-button",
        }
    }
}

impl Level {
    const ALL: [Self; 6] = [Self::H1, Self::H2, Self::H3, Self::H4, Self::H5, Self::H6];

    /// The `level` attribute of a heading at this level.
    fn attr(self) -> &'static str {
        match self {
            Self::H1 => "1",
            Self::H2 => "2",
            Self::H3 => "3",
            Self::H4 => "4",
            Self::H5 => "5",
            Self::H6 => "6",
        }
    }
}

/// TODO(prose)
pub trait Ext<'b, 'f, A> {
    /// TODO(prose)
    fn markdown<'s, K: Key + Clone>(
        &'s mut self,
        key: K,
        source: &'s str,
    ) -> Markdown<'s, 'b, 'f, A, K>;
}

impl<'b, 'f, A: 'static> Ext<'b, 'f, A> for Builder<'b, 'f, A> {
    fn markdown<'s, K: Key + Clone>(
        &'s mut self,
        key: K,
        source: &'s str,
    ) -> Markdown<'s, 'b, 'f, A, K> {
        Markdown {
            b: self,
            key,
            source,
            on_link: None,
            directives: None,
            highlights: None,
            heading_href: None,
            opts: Options::new(),
        }
    }
}

/// TODO(prose)
#[must_use = "the Markdown is not added until you call `.add()`"]
pub struct Markdown<'s, 'b, 'f, A, K> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    source: &'s str,
    on_link: Option<OnLink<A>>,
    directives: Option<(&'s Directives<A>, &'f A)>,
    highlights: Option<&'s Highlights>,
    heading_href: Option<HeadingHref>,
    opts: Options,
}

impl<A, K> crate::owned::options::sealed::HasOptions for Markdown<'_, '_, '_, A, K> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A, K> crate::owned::options::Configure for Markdown<'_, '_, '_, A, K> {}

type OnLink<A> = Rc<dyn Fn(&mut A, &str)>;
type HeadingHref = Rc<dyn Fn(&str) -> String>;

impl<'s, 'b, 'f, A: 'static, K: Key + Clone> Markdown<'s, 'b, 'f, A, K> {
    /// TODO(prose)
    pub fn on_link(self, on_link: impl Fn(&mut A, &str) + 'static) -> Self {
        Self {
            on_link: Some(Rc::new(on_link)),
            ..self
        }
    }

    /// TODO(prose)
    pub fn directives(self, directives: &'s Directives<A>, app: &'f A) -> Self {
        Self {
            directives: Some((directives, app)),
            ..self
        }
    }

    /// Colours the document's fenced code by `highlights`, the table the
    /// app's build script wrote (see [`eggshell_highlight`]): each run of a
    /// fence's text in the colour of its [`Class`], in GitHub's light or dark
    /// palette by the theme. A fence the table does not hold, such as one in
    /// a language the highlighter does not know or one in Markdown written
    /// while the app runs, is shown in the code font without colours.
    pub fn highlights(self, highlights: &'s Highlights) -> Self {
        Self {
            highlights: Some(highlights),
            ..self
        }
    }

    /// Makes every heading a link to `href` of its anchor, as shadcn's docs
    /// do: under the pointer its text is underlined and a `#` shows after
    /// it, and it is followed as the document's other links are (a `#anchor`
    /// scrolls to the heading in [`add`](Self::add); anything else goes to
    /// [`on_link`](Self::on_link)). Without it a heading is plain text.
    ///
    /// ```
    /// use eggshell_ui::owned::markdown::Ext as _;
    /// use eggshell_ui::Builder;
    ///
    /// fn page(b: &mut Builder<'_, '_, ()>) {
    ///     b.markdown("doc", "## Install")
    ///         .heading_links(|anchor| format!("#/guide#{anchor}"))
    ///         .on_link(|_, href| println!("go to {href}"))
    ///         .add();
    /// }
    /// ```
    pub fn heading_links(self, href: impl Fn(&str) -> String + 'static) -> Self {
        Self {
            heading_href: Some(Rc::new(href)),
            ..self
        }
    }

    /// TODO(prose)
    #[track_caller]
    pub fn add(self) {
        let (b, key, opts, parsed, context) = self.prepare(build::Fragments::Scroll);
        build::document(b, key, opts, &parsed.blocks, &context);
    }

    /// Builds the document's top-level block `index` alone, spaced from the
    /// block before it as it is in the whole document: a row of a
    /// [virtual list](crate::Builder::virtual_list) of the document's
    /// [`block_count`] blocks. Nothing is built past the last block.
    ///
    /// Every link goes to [`on_link`](Self::on_link), a link to one of the
    /// document's own headings (`#anchor`) too: the heading may be in a row
    /// that is not built. [`headings_by_block`] finds its row.
    ///
    /// ```
    /// use eggshell_ui::owned::markdown::block_count;
    /// use eggshell_ui::prelude::*;
    /// use eggshell_ui::{Builder, tw};
    ///
    /// fn page<'f>(b: &mut Builder<'_, 'f, ()>, source: &'f str, rows: &'f [usize]) {
    ///     debug_assert_eq!(rows.len(), block_count(source));
    ///     b.virtual_list("page", tw().h_px(400.0), rows)
    ///         .items(move |s, index| s.markdown("doc", source).block(index));
    /// }
    /// ```
    #[track_caller]
    pub fn block(self, index: usize) {
        let (b, key, opts, parsed, context) = self.prepare(build::Fragments::OnLink);
        build::block(b, key, opts, &parsed.blocks, index, &context);
    }

    #[track_caller]
    fn prepare(
        self,
        fragments: build::Fragments,
    ) -> (
        &'s mut Builder<'b, 'f, A>,
        K,
        Options,
        Arc<parse::Parsed>,
        build::Context<'s, 'f, A>,
    ) {
        let ctx = self.b.ctx().clone();
        let parsed = parsed(&ctx, self.source);
        let doc = self.b.id_of(self.key.clone());
        report_malformed(&ctx, doc, &parsed.malformed);
        let width = ctx.input_for(self.b.viewport(), |i| i.viewport_rect().width());
        let page = self.b.look();
        let (look, viewport) = page.markdown.at(width, &page.tokens);
        let links = build::Links::new(self.on_link, fragments, self.b.shell(), doc);
        let context = build::Context {
            look: Arc::new(look),
            viewport,
            links: Rc::new(links),
            directives: self.directives,
            highlights: self.highlights,
            heading_href: self.heading_href,
            ctx,
        };
        (self.b, self.key, self.opts, parsed, context)
    }
}

/// Reports what of the document `doc` the parser had to recover from.
#[track_caller]
fn report_malformed(ctx: &egui::Context, doc: egui::Id, malformed: &[parse::Malformed]) {
    for &problem in malformed {
        crate::report(
            ctx,
            Problem::MalformedMarkdown,
            Some(doc.with(problem.name())),
            || format!("{}; {}", problem.name(), problem.recovery()),
        );
    }
}

/// TODO(prose)
#[non_exhaustive]
pub struct Directive<'a> {
    /// The fence's first info word: the directive's name.
    pub name: &'a str,
    /// The rest of the fence's info string.
    pub arg: &'a str,
    /// The fence's text.
    pub body: &'a str,
}

type Mount<A> = Box<dyn for<'x, 'f> Fn(&mut Builder<'x, 'f, A>, &'f A, &Directive<'_>)>;

/// TODO(prose)
///
/// A fenced code block whose first info word names a directive mounts it in
/// place of the code.
pub struct Directives<A> {
    mounts: HashMap<String, Mount<A>>,
}

impl<A> Default for Directives<A> {
    fn default() -> Self {
        Self {
            mounts: HashMap::new(),
        }
    }
}

impl<A> Directives<A> {
    /// TODO(prose)
    pub fn new() -> Self {
        Self::default()
    }

    /// TODO(prose)
    #[must_use]
    pub fn with(
        mut self,
        name: impl Into<String>,
        mount: impl for<'x, 'f> Fn(&mut Builder<'x, 'f, A>, &'f A, &Directive<'_>) + 'static,
    ) -> Self {
        self.mounts.insert(name.into(), Box::new(mount));
        self
    }

    fn mount(&self, name: &str) -> Option<&Mount<A>> {
        self.mounts.get(name)
    }
}

/// TODO(prose)
///
/// ```
/// # use eggshell_ui::{Builder, Shell};
/// # use eggshell_ui::prelude::*;
/// # use eggshell_ui::owned::markdown::heading_id;
/// fn page(b: &mut Builder<'_, '_, ()>, land_on: Option<&str>) {
///     let shell: Shell = b.shell();
///     if let Some(anchor) = land_on {
///         shell.scroll_into_view(heading_id(b.id_of("doc"), anchor), Some(eggshell_ui::Align::Start));
///     }
///     b.markdown("doc", "# Install").add();
/// }
/// ```
pub fn heading_id(doc: egui::Id, anchor: &str) -> egui::Id {
    build::heading_id(doc, anchor)
}

/// TODO(prose)
pub fn headings(source: &str) -> Vec<Heading> {
    parse::headings(&parse::parse(source).blocks)
}

/// The number of top-level blocks of `source`: the blocks
/// [`Markdown::block`] builds one at a time.
pub fn block_count(source: &str) -> usize {
    parse::parse(source).blocks.len()
}

/// The text of each top-level block of `source`, one per block that
/// [`Markdown::block`] builds: what a reader reads in it, without its
/// Markdown, on one line.
pub fn block_texts(source: &str) -> Vec<String> {
    parse::parse(source)
        .blocks
        .iter()
        .map(|block| {
            let mut text = String::new();
            block.plain_text(&mut text);
            text.split_whitespace().collect::<Vec<_>>().join(" ")
        })
        .collect()
}

/// A heading, and the top-level block it is in.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BlockHeading {
    /// The index of the top-level block, as [`Markdown::block`] takes it.
    pub block: usize,
    /// The heading: the block itself, or inside it (in a quote or a list).
    pub heading: Heading,
}

/// The headings of `source` in order, as [`headings`] finds them, each with
/// the top-level block it is in.
pub fn headings_by_block(source: &str) -> Vec<BlockHeading> {
    parse::parse(source)
        .blocks
        .iter()
        .enumerate()
        .flat_map(|(block, top)| {
            parse::headings(std::slice::from_ref(top))
                .into_iter()
                .map(move |heading| BlockHeading { block, heading })
        })
        .collect()
}

#[derive(Default)]
struct Parse;

impl ComputerMut<&str, Arc<parse::Parsed>> for Parse {
    fn compute(&mut self, source: &str) -> Arc<parse::Parsed> {
        Arc::new(parse::parse(source))
    }
}

/// The blocks of `source`, parsed once while it is shown. The cache is the
/// context's, not the layout's, and keyed by the source alone: sound because
/// the blocks are a function of the source and nothing else. Link handling,
/// directives and the look are applied when the blocks are built into
/// nodes, never when they are parsed.
fn parsed(ctx: &egui::Context, source: &str) -> Arc<parse::Parsed> {
    ctx.memory_mut(|memory| {
        memory
            .caches
            .cache::<FrameCache<Arc<parse::Parsed>, Parse>>()
            .get(source)
            .clone()
    })
}

#[cfg(test)]
mod tests {
    use crate::testing::{assert_no_reports, assert_reported};

    use super::*;

    #[test]
    fn what_the_parser_recovered_from_is_reported_once_per_kind() {
        let ctx = egui::Context::default();
        let doc = egui::Id::NULL.with("doc");
        let malformed = [
            parse::Malformed::CellOutsideTable,
            parse::Malformed::BlockInTable,
            parse::Malformed::CellOutsideTable,
        ];
        report_malformed(&ctx, doc, &malformed);
        let reports = crate::testing::reports(&ctx);
        assert_eq!(reports.len(), 2, "{reports:#?}");
        assert!(
            reports
                .iter()
                .all(|report| report.problem == Problem::MalformedMarkdown)
        );
        let cell = assert_reported(&ctx, Problem::MalformedMarkdown);
        assert_eq!(cell.count, 2);
        assert!(cell.message.contains("paragraph"), "{}", cell.message);
        assert!(
            reports[1].message.contains("inside a table"),
            "{}",
            reports[1].message
        );
    }

    #[test]
    fn a_well_formed_document_reports_nothing() {
        let ctx = egui::Context::default();
        report_malformed(
            &ctx,
            egui::Id::NULL.with("doc"),
            &parse::parse("| a |\n|---|\n| b |").malformed,
        );
        assert_no_reports(&ctx);
    }
}
