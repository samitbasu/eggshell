//! Parsed blocks into eggshell nodes.

use std::cell::RefCell;
use std::collections::HashSet;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use crate::owned::table::{Cells, Column};
use std::time::Duration;

use crate::Align;
use crate::owned::button::variant;
use crate::owned::options::{Configure as _, Options, Resolved};
use crate::scroll::Axis;
use crate::theme::size;
use crate::{Builder, Icon, Key, Opacity, Shell, Span, Spans, Track, Tw, child_id, icons, tw};
use egui::load::{SizeHint, TexturePoll};
use egui::{Id, ImageSource, TextureOptions};

use super::parse::{Block, Construct, Item, List, Table, Task};
use super::typeset::Viewport;
use super::{Directive, Directives, HeadingHref, Highlights, Look, OnLink, Part};
use crate::owned::separator::{self, Orientation};
use crate::sheet::Key as SheetKey;
use crate::spans::LinkLook;

pub(super) struct Context<'s, 'f, A> {
    pub look: Arc<Look>,
    pub viewport: Viewport,
    pub links: Rc<Links<A>>,
    pub directives: Option<(&'s Directives<A>, &'f A)>,
    pub highlights: Option<&'s Highlights>,
    pub heading_href: Option<HeadingHref>,
    pub ctx: egui::Context,
}

/// Where a document's links go: an anchor naming one of its headings
/// scrolls to that heading, as in a browser, and any other link goes to
/// `on_link`.
pub(super) struct Links<A> {
    on_link: Option<OnLink<A>>,
    fragments: Fragments,
    shell: Shell,
    doc: Id,
    /// Filled as the document is built; read when a link is followed, which
    /// is after, so a link may name a heading below it.
    anchors: RefCell<HashSet<String>>,
}

impl<A> Links<A> {
    pub fn new(on_link: Option<OnLink<A>>, fragments: Fragments, shell: Shell, doc: Id) -> Self {
        Self {
            on_link,
            fragments,
            shell,
            doc,
            anchors: RefCell::default(),
        }
    }

    fn heading(&self, anchor: &str) {
        self.anchors.borrow_mut().insert(anchor.to_owned());
    }

    fn follow(&self, app: &mut A, href: &str) {
        let heading = href
            .strip_prefix('#')
            .filter(|_| self.fragments == Fragments::Scroll)
            .filter(|anchor| self.anchors.borrow().contains(*anchor));
        match (heading, &self.on_link) {
            (Some(anchor), _) => self
                .shell
                .scroll_into_view(heading_id(self.doc, anchor), Some(Align::Start)),
            (None, Some(on_link)) => on_link(app, href),
            (None, None) => {}
        }
    }
}

/// Where a link to one of the document's headings (`#anchor`) goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fragments {
    /// The document scrolls to the heading.
    Scroll,
    /// To `on_link`: the document is built a block at a time, and the
    /// heading may not be built.
    OnLink,
}

/// The id of the heading with `anchor` in the document `doc`: headings are
/// keyed under the document, however deep they sit, so that this needs no
/// layout.
pub(super) fn heading_id(doc: Id, anchor: &str) -> Id {
    child_id(doc, &Node::Heading(anchor.to_owned()))
}

/// The keys of a document's nodes. A heading is keyed by its anchor, so that
/// its id survives edits above it.
#[derive(Clone, Debug, Hash)]
enum Node {
    Block(usize),
    Heading(String),
    Item(usize),
    Marker,
    Content,
    Source,
    Sizer,
    Scroll,
    Copy,
    Table,
    Cell,
}

/// A heading's `spans` as one link to `href` that shows it only under the
/// pointer, with the `#` after them.
fn anchored<A>(
    spans: &Spans<crate::Links>,
    href: &str,
    context: &Context<'_, '_, A>,
) -> Spans<crate::Links> {
    let anchor = &context.look.rich.anchor;
    let look = LinkLook::Quiet {
        underline_offset: anchor.underline_offset,
    };
    let marker = Span::new("#")
        .text_color(anchor.marker)
        .leading(anchor.marker_gap)
        .shown_on_link_hover();
    spans
        .iter()
        .cloned()
        .chain(std::iter::once(marker))
        .map(|span| span.link_in(href, look))
        .collect::<Spans>()
        .into_links()
}

#[track_caller]
pub(super) fn document<'f, A: 'static, K: Key>(
    b: &mut Builder<'_, 'f, A>,
    key: K,
    opts: Options,
    blocks: &[Block],
    context: &Context<'_, 'f, A>,
) {
    root(b, key, opts, context, |s| {
        emit(s, blocks, 0..blocks.len(), context, Depth::default());
    });
}

/// The top-level block `index` of `blocks` alone, spaced from the block
/// before it as it is in the whole document. Nothing is built for an
/// `index` past the last block.
#[track_caller]
pub(super) fn block<'f, A: 'static, K: Key>(
    b: &mut Builder<'_, 'f, A>,
    key: K,
    opts: Options,
    blocks: &[Block],
    index: usize,
    context: &Context<'_, 'f, A>,
) {
    if index >= blocks.len() {
        return;
    }
    root(b, key, opts, context, |s| {
        emit(s, blocks, index..index + 1, context, Depth::default());
    });
}

/// The document's root keyed `key`, with the chain's options, that `body`
/// fills in the document's look.
#[track_caller]
fn root<'f, A: 'static, K: Key>(
    b: &mut Builder<'_, 'f, A>,
    key: K,
    opts: Options,
    context: &Context<'_, 'f, A>,
    body: impl FnOnce(&mut Builder<'_, 'f, A>),
) {
    let build = |b: &mut Builder<'_, 'f, A>| {
        let slot = b.slot(&key);
        let Resolved {
            name,
            classes,
            tooltip,
            ..
        } = opts.resolve(b, slot.id);
        // A node shows its name to assistive technology only if it senses.
        let own = match name {
            Some(_) => tw().sense_hover(),
            None => tw(),
        };
        let root = b.part(Part::Root, context.viewport.keys(), own.merge(classes));
        let node = b.div_in(&slot, root, body).tip_whole(tooltip);
        if let Some(name) = name {
            node.named(name);
        }
    };
    b.with_look(|page| context.look.over_page(page), build);
}

/// How many lists the blocks are inside, and how many of those are
/// unordered.
#[derive(Clone, Copy, Default)]
struct Depth {
    lists: usize,
    bullets: usize,
}

impl Depth {
    /// The space between blocks: a list item's blocks sit as close as its
    /// items do.
    fn gap(self, look: &Look) -> f32 {
        match self.lists {
            0 => look.block_gap,
            _ => look.item_gap,
        }
    }

    /// The depth inside an item of `list`.
    fn inside(self, list: &List) -> Self {
        Self {
            lists: self.lists + 1,
            bullets: self.bullets + usize::from(list.start.is_none()),
        }
    }
}

/// Emits `blocks[range]`, the first spaced from the block before it.
fn emit<'f, A: 'static>(
    s: &mut Builder<'_, 'f, A>,
    blocks: &[Block],
    range: Range<usize>,
    context: &Context<'_, 'f, A>,
    depth: Depth,
) {
    let look = &context.look;
    let mut previous = range
        .start
        .checked_sub(1)
        .and_then(|before| blocks.get(before));
    for (index, block) in blocks.iter().enumerate().take(range.end).skip(range.start) {
        let top = match previous {
            None => 0.0,
            Some(previous) => space_above(look, depth, previous, block),
        };
        previous = Some(block);
        let at = tw().mt(top);
        let key = Node::Block(index);
        match block {
            Block::Paragraph(spans) => {
                let at = s.part(Part::Paragraph, context.viewport.keys(), at);
                paragraph(s, key, at, spans, context);
            }
            Block::Heading(heading) => {
                let level = SheetKey::Attr("level", heading.level.attr());
                let keys = [&[level][..], context.viewport.keys()].concat();
                let at = s.part(Part::Heading, &keys, at);
                context.links.heading(&heading.anchor);
                s.keyed_under(context.links.doc, |s| {
                    let key = Node::Heading(heading.anchor.clone());
                    match &context.heading_href {
                        Some(href) => {
                            let spans = anchored(&heading.spans, &href(&heading.anchor), context);
                            paragraph(s, key, at, &spans, context);
                        }
                        None => paragraph(s, key, at, &heading.spans, context),
                    }
                });
            }
            Block::List(list_) => list(s, key, at, list_, context, depth),
            Block::Quote(inner) => {
                let at = s.part(Part::Blockquote, context.viewport.keys(), at);
                s.div_with_key(key, at, |s| emit(s, inner, 0..inner.len(), context, depth));
            }
            Block::Code { info, text } => code(s, key, at, info, text, context),
            Block::Image { uri, alt } => image(s, key, at, uri, alt, context),
            Block::Rule => {
                let horizontal = Orientation::Horizontal.key();
                let at = s.part(separator::Part::Root, &[horizontal], at);
                s.div(at, |_| {});
            }
            Block::Table(table_) => table(s, key, at, table_, context),
            Block::Unsupported { construct, source } => {
                let name = match construct {
                    Construct::Html => "HTML",
                };
                unsupported(
                    s,
                    key,
                    at,
                    &format!("Not shown: {name}"),
                    source,
                    context.viewport.keys(),
                );
            }
        }
    }
}

/// The space above `block`, which follows `previous`: typeset.css's
/// cascade, in which a heading owns the space below it and a list item's
/// blocks sit as close as its items.
fn space_above(look: &Look, depth: Depth, previous: &Block, block: &Block) -> f32 {
    match (previous, block) {
        (Block::Heading(_), Block::Heading(heading)) => look.heading(heading.level).after_heading,
        (Block::Rule, Block::Heading(heading)) => look.heading(heading.level).after_rule,
        (_, Block::Heading(heading)) => look.heading(heading.level).margin_top,
        (_, Block::Rule) => look.rule_gap,
        _ if depth.lists > 0 => depth.gap(look),
        (Block::Heading(_), Block::Paragraph(_)) => look.after_heading,
        _ => look.block_gap,
    }
}

fn paragraph<'f, A: 'static>(
    s: &mut Builder<'_, 'f, A>,
    key: impl Key,
    at: Tw,
    spans: &Spans<crate::Links>,
    context: &Context<'_, 'f, A>,
) {
    let node = s.spans_with_key(key, at, spans.clone());
    if spans.iter().any(|span| span.href().is_some()) {
        let links = context.links.clone();
        node.on_link(move |app, href| links.follow(app, href));
    }
}

/// A GFM table through `b.table`: a content-sized column per alignment, and
/// every row padded or cut to that many cells, whose text wraps.
fn table<'f, A: 'static>(
    s: &mut Builder<'_, 'f, A>,
    key: Node,
    at: Tw,
    table: &Table,
    context: &Context<'_, 'f, A>,
) {
    let width = table.align.len();
    let columns = table
        .align
        .iter()
        .map(|align| Column::new(Track::auto()).align(*align));
    let row = |cells: &mut Cells<'_, 'f, A>, row: &[Spans<crate::Links>]| {
        for column in 0..width {
            let spans = row.get(column);
            cells.cell(|b| {
                if let Some(spans) = spans {
                    let at = tw().whitespace_normal();
                    paragraph(b, Node::Cell, at, spans, context);
                }
            });
        }
    };
    let rows: Vec<(usize, &Vec<Spans<crate::Links>>)> = table.rows.iter().enumerate().collect();
    s.div_with_key(key, at, |s| {
        s.table(Node::Table)
            .attr(super::typeset::TABLE.0, super::typeset::TABLE.1)
            .when_some(context.viewport.attr(), |table, (name, value)| {
                table.attr(name, value)
            })
            .columns(columns)
            .header(|cells| row(cells, &table.header))
            .rows(
                &rows,
                |(index, _)| *index,
                |cells, (_, cells_of)| row(cells, cells_of),
            )
            .add();
    });
}

fn list<'f, A: 'static>(
    s: &mut Builder<'_, 'f, A>,
    key: Node,
    at: Tw,
    list: &List,
    context: &Context<'_, 'f, A>,
    depth: Depth,
) {
    let at = s.part(Part::List, context.viewport.keys(), at);
    let inner = depth.inside(list);
    s.div_with_key(key, at, |s| {
        for (index, item) in list.items.iter().enumerate() {
            let row = s.part(Part::ListItem, context.viewport.keys(), tw());
            s.div_with_key(Node::Item(index), row, |s| {
                // A browser's `::marker` is neither selected nor copied.
                let column = s.part(
                    Part::ListMarker,
                    context.viewport.keys(),
                    tw().select_none(),
                );
                let text = s
                    .resolved_part(Part::ListMarker, context.viewport.keys())
                    .text
                    .over(s.text_style(), &s.look().tokens.text);
                match marker(list, index, item, inner) {
                    Marker::Number(number) => {
                        let space = context.ctx.fonts_mut(|fonts| {
                            fonts.glyph_width(&text.spec.font_id(&context.ctx), ' ')
                        });
                        let column = column.whitespace_nowrap().pr_px(space);
                        s.text_with_key(Node::Marker, column, format!("{number}."));
                    }
                    Marker::Shape(shape) => {
                        let (em, color) = (text.spec.size, text.color);
                        s.text_with_key(Node::Marker, column, " ")
                            .draw(move |_, ui| shape.paint(ui, em, color));
                    }
                }
                let content = tw().flex().flex_col().grow().min_w_0();
                s.div_with_key(Node::Content, content, |s| {
                    emit(s, &item.blocks, 0..item.blocks.len(), context, inner);
                });
            });
        }
    });
}

/// typeset.css's markers: numbers for an ordered list, a box for a task,
/// and by how many unordered lists `depth` is inside, counting the item's
/// own, a disc, then a circle, then squares (`ul ul`, `ul ul ul`).
fn marker(list: &List, index: usize, item: &Item, depth: Depth) -> Marker {
    match (item.task, list.start) {
        (Some(task), _) => Marker::Shape(Shape::Task(task)),
        (None, Some(start)) => Marker::Number(start.saturating_add(index as u64)),
        (None, None) => Marker::Shape(match depth.bullets {
            0 | 1 => Shape::Disc,
            2 => Shape::Circle,
            _ => Shape::Square,
        }),
    }
}

enum Marker {
    Number(u64),
    Shape(Shape),
}

/// A marker painted, not written, as fonts seldom have every one.
#[derive(Clone, Copy)]
enum Shape {
    Disc,
    Circle,
    Square,
    Task(Task),
}

/// The space Chrome leaves between a symbol marker and the item's box,
/// `kCMarkerPaddingPx`, in points at any size.
const MARKER_PADDING: f32 = 7.0;

impl Shape {
    /// Paints the marker in the line `ui`'s rect is, whose right edge is the
    /// item's box, for text `em` points in `color`. A symbol is a third of
    /// an `em` across and as far again from the padding, as Chrome draws an
    /// outside `::marker`; a circle's 1 pt stroke straddles its edge.
    fn paint(self, ui: &egui::Ui, em: f32, color: egui::Color32) {
        let line = ui.max_rect();
        let (side, right) = match self {
            Self::Task(_) => (line.height() * 0.6, line.right()),
            Self::Disc | Self::Circle | Self::Square => {
                let side = em / 3.0;
                (side, line.right() - MARKER_PADDING - side)
            }
        };
        let at = egui::Rect::from_center_size(
            egui::pos2(right - side / 2.0, line.center().y),
            egui::vec2(side, side),
        );
        let painter = ui.painter();
        let stroke = egui::Stroke::new(1.0, color);
        match self {
            Self::Disc => {
                painter.circle_filled(at.center(), side / 2.0, color);
            }
            Self::Circle => {
                painter.circle_stroke(at.center(), side / 2.0, stroke);
            }
            Self::Square => {
                painter.rect_filled(at, 0.0, color);
            }
            Self::Task(Task::Open) => {
                painter.rect_stroke(at, 2.0, stroke, egui::StrokeKind::Inside);
            }
            Self::Task(Task::Done) => {
                painter.rect_filled(at, 2.0, color);
                let check = [(0.22, 0.52), (0.42, 0.72), (0.78, 0.3)]
                    .map(|(x, y)| at.lerp_inside(egui::vec2(x, y)));
                let back = ui.visuals().panel_fill;
                painter.line(check.to_vec(), egui::Stroke::new(side * 0.14, back));
            }
        }
    }
}

fn code<'f, A: 'static>(
    s: &mut Builder<'_, 'f, A>,
    key: Node,
    at: Tw,
    info: &str,
    text: &str,
    context: &Context<'_, 'f, A>,
) {
    let (name, arg) = info.split_once(' ').unwrap_or((info, ""));
    if let Some((mount, app)) = context
        .directives
        .and_then(|(all, app)| all.mount(name).map(|mount| (mount, app)))
    {
        let directive = Directive {
            name,
            arg: arg.trim(),
            body: text,
        };
        s.div_with_key(key, at, |s| mount(s, app, &directive));
        return;
    }
    let shown = text.trim_end_matches('\n');
    let spans = highlighted(context, info, text, shown);
    let keys = context.viewport.keys();
    let frame = s.part(Part::CodeBlock, keys, tw());
    let code = s.part(Part::Code, keys, tw());
    // The button's own sheet lays it out; this part only places it.
    let place = s.resolved_part(Part::CopyButton, keys);
    s.div_with_key(key, at.relative().group().sense_hover(), |s| {
        unwrapped(s, frame, code, spans);
        copy_button(s, place, shown, &context.ctx);
    });
}

/// The text of a code block, coloured by its runs if the document's
/// highlights hold the fence.
fn highlighted<A>(context: &Context<'_, '_, A>, info: &str, text: &str, shown: &str) -> Spans {
    let Some(runs) = context.highlights.and_then(|all| all.runs(info, text)) else {
        return Spans::from(shown);
    };
    runs.filter_map(|(range, class)| {
        let piece = shown.get(range.start..range.end.min(shown.len()))?;
        let span = Span::new(piece);
        Some(match context.look.syntax.color(class) {
            Some(color) => span.text_color(color),
            None => span,
        })
    })
    .collect()
}

/// Text whose lines keep to their rows, in `frame`, which scrolls sideways
/// when a line is longer than it is wide.
fn unwrapped<'f, A: 'static>(s: &mut Builder<'_, 'f, A>, frame: Tw, text: Tw, spans: Spans) {
    // A scroller's content is laid out apart from the tree around it, so
    // the scroller cannot take its height from it: an unseen copy of the
    // text, no wider than nothing, gives the block its height, and the
    // scroller covers the block.
    s.div_with_key(Node::Sizer, frame.clone().invisible(), |s| {
        s.spans_with_key(
            Node::Source,
            text.clone().whitespace_nowrap().w_px(0.0),
            spans.clone(),
        );
    });
    s.scroll(Node::Scroll, frame.absolute().inset(0.0).flex())
        .axis(Axis::X)
        .children(|s| {
            s.spans_with_key(Node::Source, text.whitespace_nowrap().shrink_0(), spans);
        });
}

/// How long a copy button shows that it copied.
const COPIED_FOR: Duration = Duration::from_secs(2);

/// shadcn's code block copy button: a ghost icon button that copies the
/// block's text, then shows a check for a while.
fn copy_button<'f, A: 'static>(
    s: &mut Builder<'_, 'f, A>,
    place: Tw,
    text: &str,
    ctx: &egui::Context,
) {
    let id = s.id_of(Node::Copy);
    let now = ctx.input(|input| input.time);
    let since = ctx
        .data(|data| data.get_temp::<f64>(id))
        .and_then(|copied| Duration::try_from_secs_f64(now - copied).ok())
        .filter(|since| *since < COPIED_FOR);
    if let Some(left) = since.and_then(|since| COPIED_FOR.checked_sub(since)) {
        ctx.request_repaint_after(left);
    }
    let (icon, name) = match since {
        Some(_) => (icons::CHECK, "Copied"),
        None => (icons::COPY, "Copy"),
    };
    // No pointer hovers on a touch screen, so the button is always shown.
    let place = if ctx.input(|input| input.has_touch_screen()) {
        place.opacity(Opacity::OPAQUE)
    } else {
        place
    };
    let text = text.to_owned();
    s.button(
        Node::Copy,
        crate::owned::button::Face::icon(Icon::new(icon), name),
    )
    .variant(variant::GHOST)
    .size(size::ICON_XS)
    .classes(place)
    .on_click_with(move |_, ctx| {
        ctx.copy_text(text);
        let now = ctx.input(|input| input.time);
        ctx.data_mut(|data| data.insert_temp(id, now));
    });
}

fn image<'f, A: 'static>(
    s: &mut Builder<'_, 'f, A>,
    key: Node,
    at: Tw,
    uri: &str,
    alt: &str,
    context: &Context<'_, 'f, A>,
) {
    match context
        .ctx
        .try_load_texture(uri, TextureOptions::default(), SizeHint::default())
    {
        Ok(TexturePoll::Ready { texture }) => {
            let aspect = texture.size.x / texture.size.y.max(1.0);
            s.div_with_key(key, at, |s| {
                s.image(
                    tw().w_px(texture.size.x).max_w_full().aspect(aspect),
                    ImageSource::Texture(texture),
                );
            });
        }
        Ok(TexturePoll::Pending { .. }) => {
            let pending = s.part(Part::UnsupportedLabel, context.viewport.keys(), tw());
            s.div_with_key(key, at, |s| {
                s.text_with_key(Node::Source, pending, alt.to_owned());
            });
        }
        Err(error) => {
            let label = format!("Image not shown: {alt}");
            unsupported(
                s,
                key,
                at,
                &label,
                &format!("{uri}: {error}"),
                context.viewport.keys(),
            );
        }
    }
}

fn unsupported<'f, A: 'static>(
    s: &mut Builder<'_, 'f, A>,
    key: Node,
    at: Tw,
    label: &str,
    source: &str,
    keys: &[SheetKey],
) {
    let block = s.part(Part::Unsupported, keys, at);
    let (named, code) = (
        s.part(Part::UnsupportedLabel, keys, tw()),
        s.part(Part::Code, keys, tw()),
    );
    s.div_with_key(key, block, |s| {
        s.text(named, label);
        s.div_with_key(Node::Content, tw().relative(), |s| {
            unwrapped(s, tw(), code, Spans::from(source));
        });
    });
}
