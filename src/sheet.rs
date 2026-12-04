//! A style's rules for the parts of its widgets: the classes a part gets, by
//! what it is and what state it is in, written by layers that win in order.

use std::any::TypeId;
use std::collections::HashMap;
use std::fmt::Debug;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::contract::{Size, Variant};
use crate::rule::{Rule, RuleTw, Table, content_hash};
use crate::theme::Tokens;
use crate::{Aria, Tw};

/// TODO(prose): the anatomy of a widget: the nodes a [`Sheet`] styles.
///
/// ```
/// use eggshell_ui::sheet::Part;
///
/// #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
/// enum ChipPart {
///     Root,
///     Label,
/// }
///
/// impl Part for ChipPart {
///     const SOURCE: &'static str = "badge.tsx";
///
///     fn slot(self) -> &'static str {
///         match self {
///             Self::Root => "badge",
///             Self::Label => "badge-label",
///         }
///     }
/// }
/// ```
pub trait Part: Copy + Eq + Ord + Debug + Send + Sync + 'static {
    /// TODO(prose): the shadcn component the widget's look comes from.
    const SOURCE: &'static str;

    /// TODO(prose): the part's `data-slot`, which rules match and the part's node declares.
    fn slot(self) -> &'static str;
}

/// TODO(prose): who wrote a rule, which decides whose wins. A later layer's classes win per property over an earlier one's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Layer {
    /// TODO(prose): the widgets' look: the generated sheets and the recorded
    /// exceptions.
    Base,
    /// TODO(prose): the application's.
    App,
    /// TODO(prose): a [`Builder::styled`](crate::Builder::styled) scope's.
    Scope,
    /// TODO(prose): the rules of the containers above a node.
    Ancestor,
    /// TODO(prose): the classes given where the widget is built.
    CallSite,
    /// TODO(prose): an `important` rule of a container above.
    Important,
}

/// TODO(prose): one fact about a node that a rule can ask for.
///
/// ```
/// use eggshell_ui::Aria;
/// use eggshell_ui::contract::Variant;
/// use eggshell_ui::sheet::Key;
///
/// let keys = [Key::Variant(Variant::DEFAULT), Key::Aria(Aria::Invalid)];
/// assert_eq!(keys.len(), 2);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    /// TODO(prose): the node's variant.
    Variant(Variant),
    /// TODO(prose): the node's size.
    Size(Size),
    /// TODO(prose): an attribute, as `data-[orientation=vertical]`.
    Attr(&'static str, &'static str),
    /// TODO(prose): an ARIA state.
    Aria(Aria),
    /// TODO(prose): in a rule: the node says no such attribute.
    NotAttr(&'static str, &'static str),
    /// TODO(prose): in a rule: the node says no such ARIA state.
    NotAria(Aria),
}

/// TODO(prose): the keys a rule needs: it applies to a node whose keys include all of them.
///
/// ```
/// use eggshell_ui::Aria;
/// use eggshell_ui::contract::{Size, Variant};
/// use eggshell_ui::sheet::When;
///
/// let invalid_small = When::always().size(Size("sm")).aria(Aria::Invalid);
/// let primary = When::always().variant(Variant("primary"));
/// assert_ne!(invalid_small, primary);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct When {
    keys: [Option<Key>; 4],
}

impl When {
    /// TODO(prose): no keys: every node of the part.
    pub const fn always() -> Self {
        Self { keys: [None; 4] }
    }

    /// TODO(prose): and the node has `variant`.
    #[must_use]
    pub fn variant(self, variant: Variant) -> Self {
        self.and(Key::Variant(variant))
    }

    /// TODO(prose): and the node is `size`.
    #[must_use]
    pub fn size(self, size: Size) -> Self {
        self.and(Key::Size(size))
    }

    /// TODO(prose): and the node says the attribute `name` is `value`.
    #[must_use]
    pub fn attr(self, name: &'static str, value: &'static str) -> Self {
        self.and(Key::Attr(name, value))
    }

    /// TODO(prose): and the node says `state`.
    #[must_use]
    pub fn aria(self, state: Aria) -> Self {
        self.and(Key::Aria(state))
    }

    /// TODO(prose): and the node does not say the attribute `name` is `value`: `not-data-[name=value]`.
    #[must_use]
    pub fn not_attr(self, name: &'static str, value: &'static str) -> Self {
        self.and(Key::NotAttr(name, value))
    }

    /// TODO(prose): and the node does not say `state`: `not-aria-*`.
    #[must_use]
    pub fn not_aria(self, state: Aria) -> Self {
        self.and(Key::NotAria(state))
    }

    /// TODO(prose): and the node has `key`.
    #[must_use]
    pub fn and(mut self, key: Key) -> Self {
        match self.keys.iter_mut().find(|slot| slot.is_none()) {
            Some(slot) => *slot = Some(key),
            None => {
                // TODO(#279): report a rule that asks for more than four keys
            }
        }
        self
    }

    fn named(&self) -> impl Iterator<Item = Key> + '_ {
        self.keys.iter().flatten().copied()
    }

    fn holds(&self, keys: &[Key]) -> bool {
        self.named().all(|key| match key {
            Key::NotAttr(name, value) => !keys.contains(&Key::Attr(name, value)),
            Key::NotAria(state) => !keys.contains(&Key::Aria(state)),
            key => keys.contains(&key),
        })
    }
}

/// What a part is named by: its widget's parts, and its slot.
type PartKey = (TypeId, &'static str);

type BodyFn = Arc<dyn Fn(Tw, &Tokens) -> Tw + Send + Sync>;

/// A rule's body: data, compared by what it sets, or a closure, compared by
/// the write that added it.
#[derive(Clone)]
enum Body {
    Data(Rule),
    /// The id is given when the rule is written, never taken from the
    /// closure's address: a later frame's closure, which may capture other
    /// values, can be allocated where an earlier one was.
    Fn(BodyFn, u64),
}

impl Body {
    fn closure(body: impl Fn(Tw, &Tokens) -> Tw + Send + Sync + 'static) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self::Fn(Arc::new(body), NEXT.fetch_add(1, Ordering::Relaxed))
    }

    fn run(&self, k: &Tokens) -> Tw {
        match self {
            Self::Data(rule) => rule.apply(Tw::blank(), k),
            Self::Fn(body, _) => body(Tw::blank(), k),
        }
    }

    fn content_hash(&self) -> u64 {
        match self {
            Self::Data(rule) => rule.content_hash(),
            Self::Fn(_, id) => content_hash(&("fn", *id)),
        }
    }
}

impl PartialEq for Body {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Data(a), Self::Data(b)) => a == b,
            (Self::Fn(_, a), Self::Fn(_, b)) => a == b,
            _ => false,
        }
    }
}

/// Whether a rule adds to the rules below it or drops them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Replace {
    Keep,
    Below,
}

/// Where a rule is written among the part's rules so far.
#[derive(Clone, Copy, Debug, Hash)]
enum Order {
    After,
    #[cfg(any(feature = "command", feature = "notify"))]
    Under,
}

#[derive(Clone, PartialEq)]
struct Stored {
    when: When,
    layer: Layer,
    replace: Replace,
    body: Body,
}

impl Debug for Stored {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Stored")
            .field("when", &self.when)
            .field("layer", &self.layer)
            .field("replace", &self.replace)
            .finish_non_exhaustive()
    }
}

type Rules = HashMap<PartKey, Vec<Stored>>;

/// TODO(prose): the rules of a style: for each part of each widget, the classes it gets when its keys hold.
///
/// ```
/// use eggshell_ui::contract::Variant;
/// use eggshell_ui::theme::Tokens;
/// use eggshell_ui::sheet::{Key, Part, Sheet, When};
/// use eggshell_ui::tw;
///
/// #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
/// struct Chip;
///
/// impl Part for Chip {
///     const SOURCE: &'static str = "badge.tsx";
///
///     fn slot(self) -> &'static str {
///         "badge"
///     }
/// }
///
/// let tokens = Tokens::light(eggshell_ui::theme::ShadcnStyle::Vega);
/// let mut sheet = Sheet::new();
/// sheet
///     .rule(Chip, |t| t.px(2.0).rounded_md())
///     .rule_when(Chip, When::always().variant(Variant("wide")), |t| t.px(4.0));
/// let wide = sheet.resolve(Chip, &[Key::Variant(Variant("wide"))], &tokens);
/// assert_eq!(wide.style(), tw().px(4.0).style());
/// ```
#[derive(Clone, Debug)]
pub struct Sheet {
    layer: Layer,
    rules: Arc<Rules>,
    /// The hash of the rules, in the order they were written, folded in as
    /// each is written: what a build's memo is keyed by.
    hash: u64,
}

impl Default for Sheet {
    fn default() -> Self {
        Self::new()
    }
}

/// Two sheets are equal when their rules are: rules written as data by what
/// they set, and rules written as closures by the write that added them.
impl PartialEq for Sheet {
    fn eq(&self, other: &Self) -> bool {
        self.layer == other.layer
            && self.hash == other.hash
            && same_rules(&self.rules, &other.rules)
    }
}

impl Eq for Sheet {}

fn same_rules(one: &Arc<Rules>, other: &Arc<Rules>) -> bool {
    Arc::ptr_eq(one, other) || one == other
}

impl Sheet {
    /// TODO(prose): a sheet with no rules, written at the base layer.
    pub fn new() -> Self {
        Self {
            layer: Layer::Base,
            rules: Arc::default(),
            hash: 0,
        }
    }

    /// TODO(prose): the rules written from here on are the widgets' look's,
    /// under the application's.
    pub fn as_base(&mut self) -> &mut Self {
        self.layer = Layer::Base;
        self
    }

    /// TODO(prose): the rules written from here on are the application's.
    pub fn as_app(&mut self) -> &mut Self {
        self.layer = Layer::App;
        self
    }

    pub(crate) fn as_scope(&mut self) -> &mut Self {
        self.layer = Layer::Scope;
        self
    }

    /// TODO(prose): the layer the rules written now are in.
    pub fn layer(&self) -> Layer {
        self.layer
    }

    /// TODO(prose): adds the classes `body` sets for every node of `part`, at this sheet's layer, after the rules it has. The body is run once, now, on a [`RuleTw`], which records what it sets; its tokens, such as [`k::primary`](crate::rule::k::primary), are read where the part is resolved.
    pub fn rule<P: Part>(&mut self, part: P, body: impl FnOnce(RuleTw) -> RuleTw) -> &mut Self {
        self.add(
            part,
            When::always(),
            Replace::Keep,
            Body::Data(Rule::record(body)),
        )
    }

    /// TODO(prose): [`rule`](Self::rule) for the nodes of `part` while `when` holds.
    pub fn rule_when<P: Part>(
        &mut self,
        part: P,
        when: When,
        body: impl FnOnce(RuleTw) -> RuleTw,
    ) -> &mut Self {
        self.add(part, when, Replace::Keep, Body::Data(Rule::record(body)))
    }

    /// TODO(prose): [`rule`](Self::rule), but the part's classes start empty under it: every rule below that holds with it is dropped.
    ///
    /// ```
    /// use eggshell_ui::theme::Tokens;
    /// use eggshell_ui::sheet::{Part, Sheet, When};
    /// use eggshell_ui::tw;
    ///
    /// #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    /// struct Chip;
    ///
    /// impl Part for Chip {
    ///     const SOURCE: &'static str = "badge.tsx";
    ///
    ///     fn slot(self) -> &'static str {
    ///         "badge"
    ///     }
    /// }
    ///
    /// let tokens = Tokens::light(eggshell_ui::theme::ShadcnStyle::Vega);
    /// let mut sheet = Sheet::new();
    /// sheet.rule(Chip, |t| t.px(2.0).gap(1.0));
    /// sheet.as_app().replace(Chip, |t| t.px(4.0));
    /// let chip = sheet.resolve(Chip, &[], &tokens);
    /// assert_eq!(chip.style(), tw().px(4.0).style());
    /// ```
    pub fn replace<P: Part>(&mut self, part: P, body: impl FnOnce(RuleTw) -> RuleTw) -> &mut Self {
        self.add(
            part,
            When::always(),
            Replace::Below,
            Body::Data(Rule::record(body)),
        )
    }

    /// TODO(prose): [`replace`](Self::replace) for the nodes of `part` while `when` holds.
    pub fn replace_when<P: Part>(
        &mut self,
        part: P,
        when: When,
        body: impl FnOnce(RuleTw) -> RuleTw,
    ) -> &mut Self {
        self.add(part, when, Replace::Below, Body::Data(Rule::record(body)))
    }

    /// TODO(prose): [`rule`](Self::rule) with a closure for a body, run each time the part is resolved. A sheet cannot compare closures, so a [`Builder::styled`](crate::Builder::styled) scope that writes one resolves its parts again every frame.
    #[deprecated(
        note = "write the body as data with `rule`: `|t| t.bg(k::primary)`, the tokens from `eggshell_ui::rule::k`"
    )]
    pub fn rule_fn<P: Part>(
        &mut self,
        part: P,
        body: impl Fn(Tw, &Tokens) -> Tw + Send + Sync + 'static,
    ) -> &mut Self {
        self.add(part, When::always(), Replace::Keep, Body::closure(body))
    }

    /// TODO(prose): [`rule_when`](Self::rule_when) with a closure for a body, as [`rule_fn`](Self::rule_fn).
    #[deprecated(
        note = "write the body as data with `rule_when`: `|t| t.bg(k::primary)`, the tokens from `eggshell_ui::rule::k`"
    )]
    pub fn rule_when_fn<P: Part>(
        &mut self,
        part: P,
        when: When,
        body: impl Fn(Tw, &Tokens) -> Tw + Send + Sync + 'static,
    ) -> &mut Self {
        self.add(part, when, Replace::Keep, Body::closure(body))
    }

    /// TODO(prose): [`replace`](Self::replace) with a closure for a body, as [`rule_fn`](Self::rule_fn).
    #[deprecated(
        note = "write the body as data with `replace`: `|t| t.bg(k::primary)`, the tokens from `eggshell_ui::rule::k`"
    )]
    pub fn replace_fn<P: Part>(
        &mut self,
        part: P,
        body: impl Fn(Tw, &Tokens) -> Tw + Send + Sync + 'static,
    ) -> &mut Self {
        self.add(part, When::always(), Replace::Below, Body::closure(body))
    }

    /// TODO(prose): [`replace_when`](Self::replace_when) with a closure for a body, as [`rule_fn`](Self::rule_fn).
    #[deprecated(
        note = "write the body as data with `replace_when`: `|t| t.bg(k::primary)`, the tokens from `eggshell_ui::rule::k`"
    )]
    pub fn replace_when_fn<P: Part>(
        &mut self,
        part: P,
        when: When,
        body: impl Fn(Tw, &Tokens) -> Tw + Send + Sync + 'static,
    ) -> &mut Self {
        self.add(part, when, Replace::Below, Body::closure(body))
    }

    /// A generated sheet's rule: its body a `static` table.
    pub(crate) fn set_static<P: Part>(
        &mut self,
        part: P,
        when: When,
        replace: Replace,
        body: &'static Table,
    ) -> &mut Self {
        self.add(part, when, replace, Body::Data(Rule::of_static(body)))
    }

    fn add<P: Part>(&mut self, part: P, when: When, replace: Replace, body: Body) -> &mut Self {
        self.write(part, when, replace, body, Order::After)
    }

    /// A rule for every node of `part`, under the part's rules so far: a
    /// widget's own look, which its generated look's classes win over and a
    /// rule that replaces drops.
    #[cfg(any(feature = "command", feature = "notify"))]
    pub(crate) fn rule_under<P: Part>(
        &mut self,
        part: P,
        body: impl Fn(Tw, &Tokens) -> Tw + Send + Sync + 'static,
    ) -> &mut Self {
        self.write(
            part,
            When::always(),
            Replace::Keep,
            Body::closure(body),
            Order::Under,
        )
    }

    fn write<P: Part>(
        &mut self,
        part: P,
        when: When,
        replace: Replace,
        body: Body,
        order: Order,
    ) -> &mut Self {
        let layer = self.layer;
        self.hash = content_hash(&(
            self.hash,
            std::any::type_name::<P>(),
            part.slot(),
            when,
            layer,
            replace,
            body.content_hash(),
            order,
        ));
        let stored = Stored {
            when,
            layer,
            replace,
            body,
        };
        let rules = Arc::make_mut(&mut self.rules)
            .entry(part_key(part))
            .or_default();
        match order {
            Order::After => rules.push(stored),
            #[cfg(any(feature = "command", feature = "notify"))]
            Order::Under => rules.insert(0, stored),
        }
        self
    }

    /// The rules of the part at `at` that a later rule replacing all of
    /// its nodes leaves standing, the lowest layer's first.
    fn live(&self, at: PartKey) -> impl Iterator<Item = &Stored> {
        let mut rules: Vec<&Stored> = self.rules.get(&at).into_iter().flatten().collect();
        rules.sort_by_key(|rule| rule.layer);
        let from = rules
            .iter()
            .rposition(|rule| rule.replace == Replace::Below && rule.when == When::always())
            .unwrap_or(0);
        rules.into_iter().skip(from)
    }

    /// TODO(prose): the classes of `part` for a node with `keys`: the rules that hold, the lowest layer's first, each over the last, their bodies given `tokens`. The node's `data-slot` is the part's.
    ///
    /// A builder keeps what it resolved, so this runs each rule's body: for a call outside a build, such as a test's.
    pub fn resolve<P: Part>(&self, part: P, keys: &[Key], tokens: &Tokens) -> Tw {
        self.resolved(part, part_key(part), keys, tokens)
    }

    fn resolved<P: Part>(&self, part: P, at: PartKey, keys: &[Key], tokens: &Tokens) -> Tw {
        let mut holding: Vec<&Stored> = self
            .rules
            .get(&at)
            .into_iter()
            .flatten()
            .filter(|rule| rule.when.holds(keys))
            .collect();
        holding.sort_by_key(|rule| rule.layer);
        let from = holding
            .iter()
            .rposition(|rule| rule.replace == Replace::Below)
            .unwrap_or(0);
        holding
            .iter()
            .skip(from)
            .fold(Tw::blank(), |classes, rule| {
                classes.merge(rule.body.run(tokens).staged(rule.layer))
            })
            .slot(part.slot())
    }

    /// TODO(prose): the variants and sizes the sheet's rules name for the parts of `P`'s widget.
    pub fn keys<P: Part>(&self) -> impl Iterator<Item = Key> + use<P> {
        let widget = TypeId::of::<P>();
        let mut named = Vec::new();
        let rules = self
            .rules
            .keys()
            .filter(|at| at.0 == widget)
            .flat_map(|at| self.live(*at));
        for key in rules.flat_map(|rule| rule.when.named()) {
            if matches!(key, Key::Variant(_) | Key::Size(_)) && !named.contains(&key) {
                named.push(key);
            }
        }
        named.into_iter()
    }

    /// The first variant or size in `keys` that `part`'s rules leave out while naming others of its kind.
    pub(crate) fn unnamed<P: Part>(&self, part: P, keys: &[Key]) -> Option<Key> {
        let named: Vec<Key> = self
            .live(part_key(part))
            .flat_map(|rule| rule.when.named())
            .collect();
        let same_kind = |a: &Key, b: &Key| {
            matches!(
                (a, b),
                (Key::Variant(_), Key::Variant(_)) | (Key::Size(_), Key::Size(_))
            )
        };
        keys.iter()
            .find(|key| !named.contains(key) && named.iter().any(|known| same_kind(known, key)))
            .copied()
    }
}

/// The classes resolved for a part, by the keys they were for.
type Resolved = Vec<(Box<[Key]>, Tw)>;

/// What a build has resolved, by sheet content hash. A [`Tw`] is not `Send`,
/// so the sheet, which a style shares between threads, cannot keep it.
#[derive(Default)]
pub(crate) struct Memo {
    sheets: HashMap<u64, Kept>,
    /// Whether what is kept was resolved while tracing.
    #[cfg(debug_assertions)]
    traced: bool,
}

/// What was resolved for one sheet, the rules it was resolved from, and the
/// tokens it was resolved with: a scope that changes the tokens and not the
/// sheet resolves again.
struct Kept {
    rules: Arc<Rules>,
    tokens: Tokens,
    parts: HashMap<PartKey, Resolved>,
}

impl Memo {
    /// The most sheets kept: scopes that edit theirs make a new one each frame.
    const SHEETS: usize = 16;

    /// [`Sheet::resolve`], and whether it was resolved now rather than found.
    pub(crate) fn resolve<P: Part>(
        &mut self,
        sheet: &Sheet,
        part: P,
        keys: &[Key],
        tokens: &Tokens,
    ) -> (Tw, bool) {
        #[cfg(debug_assertions)]
        if self.traced != crate::tw::tracing() {
            self.sheets.clear();
            self.traced = crate::tw::tracing();
        }
        if self.sheets.len() >= Self::SHEETS && !self.sheets.contains_key(&sheet.hash) {
            self.sheets.clear();
        }
        let at = part_key(part);
        let kept = self.sheets.entry(sheet.hash).or_insert_with(|| Kept {
            rules: sheet.rules.clone(),
            tokens: tokens.clone(),
            parts: HashMap::new(),
        });
        if !same_rules(&kept.rules, &sheet.rules) {
            kept.parts.clear();
        }
        // Equal rules are taken as the sheet's, so that the next part of
        // the same sheet is found by pointer.
        kept.rules = sheet.rules.clone();
        if kept.tokens != *tokens {
            kept.tokens = tokens.clone();
            kept.parts.clear();
        }
        let known = kept.parts.entry(at).or_default();
        if let Some((_, resolved)) = known.iter().find(|(known, _)| **known == *keys) {
            return (resolved.clone(), false);
        }
        let resolved = sheet.resolved(part, at, keys, tokens);
        known.push((keys.into(), resolved.clone()));
        (resolved, true)
    }
}

fn part_key<P: Part>(part: P) -> PartKey {
    (TypeId::of::<P>(), part.slot())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Match, tw};

    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum Test {
        Root,
        Icon,
    }

    impl Part for Test {
        const SOURCE: &'static str = "test.tsx";

        fn slot(self) -> &'static str {
            match self {
                Self::Root => "test",
                Self::Icon => "test-icon",
            }
        }
    }

    fn tokens() -> Tokens {
        Tokens::light(crate::theme::ShadcnStyle::Vega)
    }

    const WIDE: Variant = Variant("wide");
    const NARROW: Variant = Variant("narrow");

    fn sheet() -> Sheet {
        let mut sheet = Sheet::new();
        sheet
            .rule(Test::Root, |t| t.px(2.0).gap(1.0))
            .rule_when(Test::Root, When::always().variant(WIDE), |t| t.px(4.0))
            .rule_when(Test::Root, When::always().variant(NARROW), |t| t.px(1.0))
            .rule_when(
                Test::Root,
                When::always().variant(WIDE).aria(Aria::Invalid),
                |t| t.gap(3.0),
            )
            .rule(Test::Icon, |t| t.size(4.0));
        sheet
    }

    #[test]
    fn the_rules_that_hold_are_merged_in_order_later_winning_per_property() {
        let sheet = sheet();
        let wide = sheet.resolve(Test::Root, &[Key::Variant(WIDE)], &tokens());
        assert_eq!(wide.style(), tw().px(4.0).gap(1.0).style());
        let invalid = sheet.resolve(
            Test::Root,
            &[Key::Variant(WIDE), Key::Aria(Aria::Invalid)],
            &tokens(),
        );
        assert_eq!(invalid.style(), tw().px(4.0).gap(3.0).style());
    }

    #[test]
    fn a_negated_key_holds_while_the_node_lacks_the_state() {
        let mut sheet = Sheet::new();
        sheet
            .rule_when(Test::Root, When::always().not_aria(Aria::Disabled), |t| {
                t.px(2.0)
            })
            .rule_when(Test::Root, When::always().not_attr("side", "top"), |t| {
                t.py(3.0)
            });
        let free = sheet.resolve(Test::Root, &[], &tokens());
        assert_eq!(free.style(), tw().px(2.0).py(3.0).style());
        let keys = [Key::Aria(Aria::Disabled), Key::Attr("side", "top")];
        assert_eq!(
            sheet.resolve(Test::Root, &keys, &tokens()).style(),
            tw().style()
        );
    }

    #[test]
    fn a_part_is_resolved_from_its_own_rules_only() {
        let icon = sheet().resolve(Test::Icon, &[Key::Variant(WIDE)], &tokens());
        assert_eq!(icon.style(), tw().size(4.0).style());
    }

    #[test]
    fn a_later_layer_wins_whatever_the_order_the_rules_were_written_in() {
        let mut sheet = Sheet::new();
        sheet.as_app().rule(Test::Root, |t| t.px(8.0));
        sheet.layer = Layer::Base;
        sheet.rule(Test::Root, |t| t.px(2.0).gap(1.0));
        let root = sheet.resolve(Test::Root, &[], &tokens());
        assert_eq!(root.style(), tw().px(8.0).gap(1.0).style());
    }

    #[test]
    fn replace_drops_what_is_below_it_and_only_where_it_holds() {
        let mut sheet = sheet();
        sheet
            .as_app()
            .replace_when(Test::Root, When::always().variant(WIDE), |t| t.py(5.0));
        let wide = sheet.resolve(Test::Root, &[Key::Variant(WIDE)], &tokens());
        assert_eq!(wide.style(), tw().py(5.0).style());
        let narrow = sheet.resolve(Test::Root, &[Key::Variant(NARROW)], &tokens());
        assert_eq!(narrow.style(), tw().px(1.0).gap(1.0).style());
    }

    #[test]
    fn an_edit_makes_the_sheet_unequal_and_a_clone_equal() {
        let mut sheet = sheet();
        let clone = sheet.clone();
        assert_eq!(sheet, clone);
        sheet.rule(Test::Root, |t| t.px(9.0));
        assert_ne!(sheet, clone);
        assert_eq!(
            clone.resolve(Test::Root, &[], &tokens()).style(),
            tw().px(2.0).gap(1.0).style(),
            "the clone keeps its rules"
        );
    }

    #[test]
    fn sheets_written_apart_are_equal_when_their_data_rules_are() {
        assert_eq!(Sheet::new(), Sheet::new());
        let (one, other) = (sheet(), sheet());
        assert!(!Arc::ptr_eq(&one.rules, &other.rules), "precondition");
        assert_eq!(one.hash, other.hash);
        assert_eq!(one, other);
        let mut wider = sheet();
        wider.rule(Test::Root, |t| t.px(5.0));
        assert_ne!(one, wider);
        let mut base = Sheet::new();
        base.rule(Test::Root, |t| t.px(2.0));
        let mut app = Sheet::new();
        app.as_app().rule(Test::Root, |t| t.px(2.0));
        assert_ne!(base.hash, app.hash, "the layer a rule is in is part of it");
    }

    #[test]
    #[allow(deprecated, reason = "the closure form is what is tested")]
    fn closure_rules_are_equal_only_to_the_write_that_added_them() {
        let closure = |t: Tw, _: &Tokens| t.px(2.0);
        let (mut one, mut other) = (Sheet::new(), Sheet::new());
        one.rule_fn(Test::Root, closure);
        other.rule_fn(Test::Root, closure);
        assert_ne!(one, other);
        assert_eq!(one, one.clone());
    }

    #[test]
    fn the_memo_finds_what_it_resolved_for_an_equal_sheet() {
        let mut memo = Memo::default();
        let resolve = |memo: &mut Memo, sheet: &Sheet| {
            memo.resolve(sheet, Test::Root, &[Key::Variant(WIDE)], &tokens())
        };
        let (classes, fresh) = resolve(&mut memo, &sheet());
        assert!(fresh);
        let (again, fresh) = resolve(&mut memo, &sheet());
        assert!(!fresh, "written apart, equal");
        assert_eq!(again.style(), classes.style());
    }

    #[test]
    fn the_memo_resolves_again_for_a_sheet_that_only_hashes_the_same() {
        let mut memo = Memo::default();
        let one = sheet();
        let mut other = Sheet::new();
        other.rule(Test::Root, |t| t.py(7.0));
        other.hash = one.hash;
        assert!(memo.resolve(&one, Test::Root, &[], &tokens()).1);
        let (classes, fresh) = memo.resolve(&other, Test::Root, &[], &tokens());
        assert!(fresh);
        assert_eq!(classes.style(), tw().py(7.0).style());
        assert!(memo.resolve(&one, Test::Root, &[], &tokens()).1);
    }

    /// A rule written as a closure and as data, from the same tokens, so
    /// that the calls in both are at the same line and column.
    macro_rules! both {
        (|$t:ident| $body:expr) => {{
            let (mut closure, mut data) = (Sheet::new(), Sheet::new());
            #[allow(deprecated, reason = "the closure form is what data is compared with")]
            closure.rule_fn(Test::Root, |$t, _| $body);
            data.rule(Test::Root, |$t| $body);
            (closure, data)
        }};
    }

    #[test]
    fn a_data_rule_resolves_as_its_closure_did_sources_and_all() {
        let (closure, data) = both!(|t| {
            t.px(2.0)
                .from("registry/styles/style-vega.css", 12, "gap-1")
                .gap(1.0)
                .descendants(Match::glyph(), |t| t.size(4.0))
                .has(Match::slot("field"), |b| b.pl(1.5))
                .hover(|p| p.underline())
        });
        let k = tokens();
        let (closure, data) = (
            closure.resolve(Test::Root, &[], &k),
            data.resolve(Test::Root, &[], &k),
        );
        assert_eq!(format!("{data:?}"), format!("{closure:?}"));
        #[cfg(debug_assertions)]
        assert!(
            format!("{data:?}").contains("Location"),
            "precondition: a debug build keeps where each class was written"
        );
    }

    #[test]
    fn a_rule_without_a_from_resolves_as_its_closure_did() {
        let (closure, data) = both!(|t| t.px(2.0).flex());
        let k = tokens();
        assert_eq!(
            format!("{:?}", data.resolve(Test::Root, &[], &k)),
            format!("{:?}", closure.resolve(Test::Root, &[], &k))
        );
    }

    #[test]
    fn a_variant_the_sheet_leaves_out_is_found_when_it_names_others() {
        let sheet = sheet();
        let missing = Key::Variant(Variant("missing"));
        assert_eq!(sheet.unnamed(Test::Root, &[missing]), Some(missing));
        assert_eq!(sheet.unnamed(Test::Root, &[Key::Variant(WIDE)]), None);
        assert_eq!(
            sheet.unnamed(Test::Icon, &[missing]),
            None,
            "a part with no variants takes any"
        );
    }

    #[test]
    fn a_variant_only_a_replaced_rule_names_counts_as_left_out() {
        let mut sheet = sheet();
        sheet.replace(Test::Root, |t| t.px(3.0));
        sheet.rule_when(Test::Root, When::always().variant(NARROW), |t| t);
        let wide = sheet.resolve(Test::Root, &[Key::Variant(WIDE)], &tokens());
        assert_eq!(wide.style(), tw().px(3.0).style(), "precondition: replaced");
        assert_eq!(
            sheet.unnamed(Test::Root, &[Key::Variant(WIDE)]),
            Some(Key::Variant(WIDE))
        );
        assert_eq!(sheet.unnamed(Test::Root, &[Key::Variant(NARROW)]), None);
        let keys: Vec<Key> = sheet.keys::<Test>().collect();
        assert_eq!(keys, [Key::Variant(NARROW)]);
    }

    #[test]
    fn the_keys_a_part_names_are_its_variants_and_sizes() {
        let keys: Vec<Key> = sheet().keys::<Test>().collect();
        assert_eq!(keys.len(), 2);
        assert!(keys.contains(&Key::Variant(WIDE)) && keys.contains(&Key::Variant(NARROW)));
    }
}
