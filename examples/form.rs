//! A settings-style form: text fields, switches, selects, a segmented
//! control and toggle buttons, then a swatch grid, a pattern built from
//! sensing nodes rather than widgets.
//!
//! The controls are the owned ones of `eggshell_ui::owned` (text field,
//! select, switch, toggle, button), so they take the selected style's look. A control marked
//! disabled is drawn in the look's disabled colours: the beta switch, the
//! region select and Save until the form can be saved.
//! Tab visits the controls top to bottom, skipping what is inert; Enter or
//! Space presses a focused toggle or swatch.

use eggshell_examples::common;

use eggshell_ui::owned::Enablement;
use eggshell_ui::owned::button::Face;
use eggshell_ui::owned::button::variant;
use eggshell_ui::owned::text_field::Field;
use eggshell_ui::owned::toggle_group::{Group, Multiple};
use eggshell_ui::prelude::*;
use eggshell_ui::{Builder, Key, NodeUi as _, Tw, tw};
use egui::{Color32, Role, WidgetInfo};

type B<'b, 'f> = Builder<'b, 'f, State>;
type S<'b, 'f> = Builder<'b, 'f, State>;

const FIELD_WIDTH: f32 = 240.0;

/// A text style a toggle button turns on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mark {
    Bold,
    Italic,
    Underline,
}

impl Mark {
    pub const ALL: [Self; 3] = [Self::Bold, Self::Italic, Self::Underline];

    fn letter(self) -> &'static str {
        match self {
            Self::Bold => "B",
            Self::Italic => "I",
            Self::Underline => "U",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Bold => "Bold",
            Self::Italic => "Italic",
            Self::Underline => "Underline",
        }
    }

    /// The letter as the style it turns on looks.
    fn classes(self) -> Tw {
        match self {
            Self::Bold => tw(),
            Self::Italic => tw().italic(),
            Self::Underline => tw().underline(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Theme {
    Light,
    Dark,
    System,
}

/// A colour the accent can be set to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Swatch {
    pub name: &'static str,
    pub color: Color32,
}

impl Swatch {
    const fn new(name: &'static str, r: u8, g: u8, b: u8) -> Self {
        Self {
            name,
            color: Color32::from_rgb(r, g, b),
        }
    }
}

pub const SWATCHES: [Swatch; 8] = [
    Swatch::new("Slate", 0x5f, 0x6b, 0x7a),
    Swatch::new("Stone", 0x8a, 0x84, 0x7c),
    Swatch::new("Sand", 0xc9, 0xb8, 0x96),
    Swatch::new("Sky", 0x7f, 0xa8, 0xd0),
    Swatch::new("Sage", 0x8f, 0xae, 0x8b),
    Swatch::new("Rose", 0xd0, 0x9a, 0xa0),
    Swatch::new("Clay", 0xbf, 0x80, 0x66),
    Swatch::new("Plum", 0x8e, 0x70, 0x9a),
];

pub const LANGUAGES: [&str; 4] = ["English", "Deutsch", "Español", "Português"];
pub const REGIONS: [&str; 3] = ["Europe", "North America", "Asia Pacific"];

/// The sections of the form, in Tab order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    Profile,
    Notifications,
    Preferences,
    Footer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Profile {
    Name,
    Email,
    Bio,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Notifications {
    EmailAlerts,
    PushAlerts,
    Beta,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Preferences {
    Language,
    Region,
    Marks,
    Accent(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Footer {
    Save,
}

pub struct State {
    pub name: String,
    pub email: String,
    pub bio: String,
    pub email_alerts: bool,
    pub push_alerts: bool,
    pub beta: bool,
    pub language: usize,
    pub region: usize,
    pub theme: Theme,
    pub marks: Vec<Mark>,
    pub accent: Swatch,
    pub saves: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            name: String::new(),
            email: String::new(),
            bio: String::new(),
            email_alerts: true,
            push_alerts: false,
            beta: false,
            language: 0,
            region: 0,
            theme: Theme::System,
            marks: Vec::new(),
            accent: SWATCHES[3],
            saves: 0,
        }
    }
}

impl State {
    /// A name and an address that could be one.
    pub fn can_save(&self) -> bool {
        !self.name.trim().is_empty() && self.email.contains('@')
    }
}

/// A form row: the label on the left, centred on the first line of
/// controls beside it, which are as tall as the look's controls.
///
/// ```html
/// <div class="flex items-start gap-4">
///   <label class="flex items-center h-(--control-height) w-28 shrink-0 text-muted-foreground">Name</label>
///   <div class="grow min-w-0">…</div>
/// </div>
/// ```
fn row<'f>(b: &mut B<'_, 'f>, label: &str, control: impl FnOnce(&mut B<'_, 'f>)) {
    let t = common::tokens(b.ctx());
    b.div(tw().flex().items_start().gap(4.0), |b| {
        b.div(
            tw().flex()
                .items_center()
                .h_px(t.control_height())
                .w_px(112.0)
                .shrink_0(),
            |b| b.text(tw().text_color(t.muted_foreground), label),
        );
        b.div(tw().grow().min_w_0(), control);
    });
}

/// A titled group of rows.
///
/// ```html
/// <section class="flex flex-col gap-3">
///   <h2 class="pb-1 border-b border-border text-[18px]">Profile</h2>…
/// </section>
/// ```
fn section<'f>(b: &mut B<'_, 'f>, title: &str, rows: impl FnOnce(&mut B<'_, 'f>)) {
    let border = common::tokens(b.ctx()).border;
    b.div(tw().flex().flex_col().gap(3.0), |b| {
        b.div(tw().pb(1.0).border_b(1.0).border_color(border), |b| {
            b.text(tw().role(common::sized(18.0)), title)
        });
        rows(b);
    });
}

/// A select over `options`, `FIELD_WIDTH` wide where the row has room.
fn choose(
    b: &mut B<'_, '_>,
    key: impl Key,
    enablement: Enablement,
    name: &'static str,
    options: &[&'static str],
    current: usize,
    lens: fn(&mut State) -> &mut usize,
) {
    b.select(key, current, options.iter().copied().enumerate())
        .named(name)
        .enablement(enablement)
        .classes(tw().w_full().max_w_px(FIELD_WIDTH))
        .on_change(move |state: &mut State, chosen| *lens(state) = chosen);
}

fn switch(
    b: &mut B<'_, '_>,
    key: impl Key,
    enablement: Enablement,
    label: &str,
    on: bool,
    set: fn(&mut State, bool),
) {
    b.switch(key, label, on)
        .enablement(enablement)
        .on_change(set);
}

/// A toggle button of the text style group, pressed while its mark is on.
///
/// ```html
/// <button data-slot="toggle" aria-pressed="true">B</button>
/// ```
fn toggle(b: &mut B<'_, '_>, marks: &Group<State, Mark, Multiple>, mark: Mark) {
    b.toggle_item(marks, mark, Face::Empty(mark.name().to_owned()))
        .variant(variant::OUTLINE)
        .children(move |s| s.text(mark.classes(), mark.letter()))
        .add();
}

/// A swatch: a coloured square that is ringed while it is the accent.
///
/// ```html
/// <div role="radio" aria-checked="true" class="h-8 rounded-(--control-radius) border-2 border-foreground bg-[#7fa8d0]
///   focus-visible:ring-[3px] focus-visible:ring-ring/50"></div>
/// ```
fn swatch(b: &mut B<'_, '_>, state: &State, swatch: Swatch) {
    let chosen = state.accent == swatch;
    let t = common::tokens(b.ctx());
    let edge = if chosen {
        t.foreground
    } else {
        Color32::TRANSPARENT
    };
    b.div_with_key(
        Preferences::Accent(swatch.name),
        tw().h_px(32.0)
            .rounded_px(f32::from(t.radius_control().corner()))
            .bg(swatch.color)
            .border(2.0)
            .border_color(edge)
            .focus(|p| p.ring(t.ring_width.into()).ring_color(common::ring(&t))),
        |_| {},
    )
    .draw(move |state: &mut State, ui| {
        let response = ui.node_response();
        if response.clicked() {
            state.accent = swatch;
        }
        response.widget_info(|| {
            WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), chosen, swatch.name)
        });
    });
}

/// ```html
/// <section class="flex flex-col gap-3">
///   <h2>Profile</h2>
///   <div class="flex items-start gap-4"><label>Name</label><input class="w-full" placeholder="Your name"></div>
///   <div class="flex items-start gap-4"><label>Email</label><input class="w-full" placeholder="you@example.com"></div>
///   <div class="flex items-start gap-4"><label>Bio</label><textarea class="w-full" rows="3" placeholder="A few words about you"></textarea></div>
/// </section>
/// ```
fn profile(s: &mut S<'_, '_>, state: &State) {
    section(s, "Profile", |b| {
        row(b, "Name", |b| {
            let one = Field::singleline(&state.name).placeholder("Your name");
            common::text_box(
                b,
                Profile::Name,
                ("Name", Role::TextInput),
                (one, None),
                |s| &mut s.name,
            );
        });
        row(b, "Email", |b| {
            let one = Field::singleline(&state.email).placeholder("you@example.com");
            common::text_box(
                b,
                Profile::Email,
                ("Email", Role::TextInput),
                (one, None),
                |s| &mut s.email,
            );
        });
        row(b, "Bio", |b| {
            let many = Field::multiline(&state.bio, 3)
                .max_rows(6)
                .placeholder("A few words about you");
            common::text_box(
                b,
                Profile::Bio,
                ("Bio", Role::MultilineTextInput),
                (many, None),
                |s| &mut s.bio,
            );
        });
    });
}

/// ```html
/// <section class="flex flex-col gap-3">
///   <h2>Notifications</h2>
///   <div class="flex items-start gap-4"><label>Alerts</label>
///     <div class="flex flex-col gap-2">three switches, the last one disabled</div>
///   </div>
/// </section>
/// ```
fn notifications(s: &mut S<'_, '_>, state: &State) {
    section(s, "Notifications", |b| {
        row(b, "Alerts", |b| {
            b.div(tw().flex().flex_col().gap(2.0), |b| {
                switch(
                    b,
                    Notifications::EmailAlerts,
                    Enablement::Enabled,
                    "Email alerts",
                    state.email_alerts,
                    |s, on| s.email_alerts = on,
                );
                switch(
                    b,
                    Notifications::PushAlerts,
                    Enablement::Enabled,
                    "Push notifications",
                    state.push_alerts,
                    |s, on| s.push_alerts = on,
                );
                switch(
                    b,
                    Notifications::Beta,
                    Enablement::Disabled,
                    "Beta features (unavailable)",
                    state.beta,
                    |s, on| s.beta = on,
                );
            });
        });
    });
}

/// ```html
/// <section class="flex flex-col gap-3">
///   <h2>Preferences</h2>
///   <div class="flex items-start gap-4"><label>Language</label><select class="w-full max-w-[240px]">…</select></div>
///   <div class="flex items-start gap-4"><label>Region</label><select class="w-full max-w-[240px] opacity-50" disabled>…</select></div>
///   <div class="flex items-start gap-4"><label>Theme</label><div class="segmented" role="radiogroup" aria-label="Theme">Light Dark System</div></div>
///   <div class="flex items-start gap-4"><label>Text style</label><div role="group" aria-label="Text style" class="flex gap-1">B I U</div></div>
///   <div class="flex items-start gap-4"><label>Accent</label><div class="grid grid-cols-4 gap-2 w-[152px]">…8 swatches…</div></div>
/// </section>
/// ```
fn preferences(s: &mut S<'_, '_>, state: &State) {
    section(s, "Preferences", |b| {
        row(b, "Language", |b| {
            choose(
                b,
                Preferences::Language,
                Enablement::Enabled,
                "Language",
                &LANGUAGES,
                state.language,
                |s| &mut s.language,
            );
        });
        row(b, "Region", |b| {
            choose(
                b,
                Preferences::Region,
                Enablement::Disabled,
                "Region",
                &REGIONS,
                state.region,
                |s| &mut s.region,
            );
        });
        row(b, "Theme", |b| {
            b.segmented(
                "theme",
                state.theme,
                [
                    (Theme::Light, "Light"),
                    (Theme::Dark, "Dark"),
                    (Theme::System, "System"),
                ],
            )
            .named("Theme")
            .on_change(|state: &mut State, theme| state.theme = theme);
        });
        row(b, "Text style", |b| {
            let marks = Group::multiple(Preferences::Marks, state.marks.iter().copied())
                .named("Text style")
                .on_change(|state: &mut State, marks| state.marks = marks);
            b.div(tw().flex().gap(1.0), |b| {
                for mark in Mark::ALL {
                    toggle(b, &marks, mark);
                }
            });
        });
        row(b, "Accent", |b| {
            b.div(tw().grid().grid_cols(4).gap(2.0).w_px(152.0), |b| {
                for color in SWATCHES {
                    swatch(b, state, color);
                }
            });
        });
    });
}

/// ```html
/// <div class="flex items-center gap-3">
///   <button class="self-start opacity-50" disabled>Save</button>
///   <span class="text-muted-foreground">Enter a name and an email address to save.</span>
/// </div>
/// ```
fn save(s: &mut S<'_, '_>, state: &State) {
    let muted = common::tokens(s.ctx()).muted_foreground;
    s.div(tw().flex().items_center().gap(3.0), |b| {
        b.button(Footer::Save, "Save")
            .variant(variant::DEFAULT)
            .enablement(state.can_save())
            .on_click(|state: &mut State| state.saves += 1);
        let note = match (state.saves, state.can_save()) {
            (_, false) => "Enter a name and an email address to save.".to_owned(),
            (0, true) => String::new(),
            (1, true) => "Saved once.".to_owned(),
            (times, true) => format!("Saved {times} times."),
        };
        b.text(tw().text_color(muted), note);
    });
}

/// ```html
/// <main class="flex justify-center size-full p-6 bg-background text-foreground">
///   <form class="flex flex-col gap-5 w-full max-w-[560px]">…</form>
/// </main>
/// ```
pub fn view(b: &mut B<'_, '_>, state: &State) {
    let t = common::tokens(b.ctx());
    b.div(
        tw().flex()
            .justify_center()
            .size_full()
            .p(6.0)
            .bg(t.background),
        |b| {
            b.div(
                tw().flex()
                    .flex_col()
                    .gap(5.0)
                    .w_full()
                    .max_w_px(560.0)
                    .text_color(t.foreground),
                |b| {
                    b.scope(Section::Profile, |s| profile(s, state));
                    b.scope(Section::Notifications, |s| notifications(s, state));
                    b.scope(Section::Preferences, |s| preferences(s, state));
                    b.scope(Section::Footer, |s| save(s, state));
                },
            );
        },
    );
}

/// Tints the primary button and the focus with the examples' accent.
pub fn prepare(ctx: &egui::Context, _: &State) {
    common::use_accent(ctx);
}

fn main() -> eframe::Result {
    common::Run::new()
        .prepare(prepare)
        .run("form", State::default(), view)
}
