//! App commands: what the application can be asked to do, defined once.
//!
//! A [`Command`] is a title, a shortcut, whether it can run now and what it
//! runs. A [`Commands`] table names each by one of the application's own keys
//! and is declared on the builder with [`Builder::commands`], once a frame. A
//! stock menu item binds to a command with [`Menu::command`], taking its
//! label, shortcut text and enablement from the table, and one dispatcher
//! runs the commands whose shortcut the frame pressed.
//!
//! The dispatcher runs in the draw, right after the library has claimed Esc
//! and Return and before any draw closure, so a chord it takes is never seen
//! by a custom node. Modifiers are matched exactly: `Cmd+S` does not fire on
//! `Cmd+Shift+S`, as egui's `consume_shortcut` would. Which table is live
//! follows the modals: under an open modal only the modal's own table is, and
//! page commands do not fire under a dialog.
//!
//! [`Builder::commands`]: crate::Builder::commands
//! [`Menu::command`]: crate::owned::menu::Menu::command

use egui::{Context, Event, Id, Key as EguiKey, KeyboardShortcut, Modifiers};

use crate::Problem;
use crate::clipboard::{Clipboard, ClipboardError, Paste, Via};
use crate::entries::{Entries, EntryCommand, Handler};
use crate::key::{Key, child_id, child_id_ref};
use crate::origin::FocusOrigin;
use crate::overlay_input::Typing;
use crate::owned::{Enablement, Mark};
use crate::report::report;
use crate::shell::Shell;

/// What a command does when a text field has the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Exhaustive: a key either fires or yields.
pub enum InText {
    /// Fires, even for a chord that editing text also uses.
    Fire,
    /// Never fires, even for a chord that editing text leaves alone.
    Yield,
}

/// One thing the application can be asked to do.
///
/// While a text field has the keyboard a command fires only if its chord is
/// not one that editing text uses (a bare key, an arrow, `Cmd+C`, `Cmd+V`,
/// `Cmd+X`, `Cmd+A`, `Cmd+Z`, `Cmd+Y`, word deletion); [`in_text`](Self::in_text)
/// overrides that for one command.
pub struct Command<A> {
    title: &'static str,
    run: Run<A>,
    binding: Binding<A>,
    shows: Shows<A>,
}

/// TODO(prose): what a command's items show of the application data, read with [`Command::state`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommandState {
    /// TODO(prose): an action, shown with nothing before its title.
    Plain,
    /// TODO(prose): a setting that is on or off, shown with a check mark where it is on.
    Checked(Mark),
    /// TODO(prose): one choice among several, shown with a dot where it is chosen.
    Chosen(Mark),
}

/// What a command reads of the application data to say its state.
enum Shows<A> {
    Plain,
    Checked(fn(&A) -> Mark),
    Chosen(fn(&A) -> Mark),
}

impl<A> Clone for Shows<A> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<A> Copy for Shows<A> {}

/// When a command runs: shared by plain and paste commands.
struct Binding<A> {
    enabled: fn(&A) -> bool,
    enabled_by_origin: Option<fn(&A, Option<&FocusOrigin>) -> bool>,
    shortcut: Option<Chord>,
    alternates: Vec<Chord>,
    in_text: Option<InText>,
}

impl<A> Clone for Binding<A> {
    fn clone(&self) -> Self {
        Self {
            enabled: self.enabled,
            enabled_by_origin: self.enabled_by_origin,
            shortcut: self.shortcut,
            alternates: self.alternates.clone(),
            in_text: self.in_text,
        }
    }
}

impl<A> Default for Binding<A> {
    fn default() -> Self {
        Self {
            enabled: |_| true,
            enabled_by_origin: None,
            shortcut: None,
            alternates: Vec::new(),
            in_text: None,
        }
    }
}

impl<A> Binding<A> {
    fn chords(&self) -> impl Iterator<Item = KeyboardShortcut> + '_ {
        self.shortcut
            .iter()
            .chain(&self.alternates)
            .map(|&chord| KeyboardShortcut::from(chord))
    }
}

/// TODO(prose): a key and the modifiers held for it, which runs a command. A
/// bare Esc or Enter is not a chord: the library keeps them for dismissal and
/// the default button.
///
/// ```
/// use eggshell_ui::Chord;
/// use egui::{Key, Modifiers};
///
/// assert!(Chord::new(Modifiers::COMMAND, Key::S).is_some());
/// assert!(Chord::new(Modifiers::COMMAND, Key::Enter).is_some());
/// assert!(Chord::new(Modifiers::NONE, Key::Escape).is_none());
/// ```
///
/// Made in a const, a chord the library keeps is a compile error:
///
/// ```compile_fail
/// use eggshell_ui::Chord;
/// use egui::{Key, Modifiers};
///
/// const CLOSE: Chord = Chord::new(Modifiers::NONE, Key::Escape).expect("reserved");
/// ```
///
/// A command's shortcut is a `Chord`, so a bare `KeyboardShortcut` does not
/// compile:
///
/// ```compile_fail
/// use eggshell_ui::Command;
/// use egui::{Key, KeyboardShortcut, Modifiers};
///
/// Command::new("Close", |_: &mut ()| {})
///     .shortcut(KeyboardShortcut::new(Modifiers::NONE, Key::Escape));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Chord(KeyboardShortcut);

impl Chord {
    /// TODO(prose): `key` with `modifiers` held, or `None` for a bare Esc or
    /// Enter.
    ///
    /// ```
    /// use eggshell_ui::Chord;
    /// use egui::{Key, Modifiers};
    ///
    /// const SAVE: Chord = Chord::new(Modifiers::COMMAND, Key::S).expect("not reserved");
    /// assert_eq!(Some(SAVE), Chord::new(Modifiers::COMMAND, Key::S));
    /// assert!(Chord::new(Modifiers::NONE, Key::Enter).is_none());
    /// ```
    pub const fn new(modifiers: Modifiers, key: EguiKey) -> Option<Self> {
        let Modifiers {
            alt,
            ctrl,
            shift,
            mac_cmd,
            command,
        } = modifiers;
        let bare = !(alt || ctrl || shift || mac_cmd || command);
        if bare && matches!(key, EguiKey::Escape | EguiKey::Enter) {
            None
        } else {
            Some(Self(KeyboardShortcut::new(modifiers, key)))
        }
    }
}

impl From<Chord> for KeyboardShortcut {
    fn from(chord: Chord) -> Self {
        chord.0
    }
}

/// TODO(prose): a command that pastes, made with [`Command::paste`]; only it
/// has [`on_error`](Self::on_error). [`Commands::add`] takes it as a
/// [`Command`].
///
/// ```
/// use eggshell_ui::{Chord, Command, Commands, Paste};
/// use egui::{Key, Modifiers};
///
/// #[derive(Hash, Debug)]
/// enum Cmd { Paste }
/// #[derive(Default)]
/// struct App { text: String, failed: bool }
///
/// let table: Commands<App> = Commands::new().add(
///     Cmd::Paste,
///     Command::paste("Paste", |app: &mut App, paste, _| {
///         if let Paste::Text(text) = paste {
///             app.text.push_str(&text);
///         }
///     })
///     .shortcut(const { Chord::new(Modifiers::COMMAND, Key::V).expect("not reserved") })
///     .on_error(|app, _| app.failed = true),
/// );
/// ```
///
/// A plain command reads nothing, so it has no `on_error`:
///
/// ```compile_fail
/// use eggshell_ui::Command;
///
/// Command::new("Save", |_: &mut ()| {}).on_error(|_, _| {});
/// ```
pub struct PasteCommand<A> {
    title: &'static str,
    run: fn(&mut A, Paste, Via),
    on_error: Option<fn(&mut A, ClipboardError)>,
    binding: Binding<A>,
}

impl<A> PasteCommand<A> {
    /// What happens when a click's read of the clipboard fails.
    pub fn on_error(mut self, hear: fn(&mut A, ClipboardError)) -> Self {
        self.on_error = Some(hear);
        self
    }

    /// The chord that runs the command, as [`Command::shortcut`].
    pub fn shortcut(mut self, shortcut: Chord) -> Self {
        self.binding.shortcut = Some(shortcut);
        self
    }

    /// Another chord that runs the command, as [`Command::alternate_shortcut`].
    pub fn alternate_shortcut(mut self, shortcut: Chord) -> Self {
        self.binding.alternates.push(shortcut);
        self
    }

    /// Whether the command can run now, as [`Command::enabled`].
    pub fn enabled(mut self, enabled: fn(&A) -> bool) -> Self {
        self.binding.enabled = enabled;
        self
    }

    /// Whether the command can run now, reading the focus origin, as
    /// [`Command::enabled_by_origin`].
    pub fn enabled_by_origin(mut self, enabled: fn(&A, Option<&FocusOrigin>) -> bool) -> Self {
        self.binding.enabled_by_origin = Some(enabled);
        self
    }

    /// What the command does while a text field has the keyboard, as
    /// [`Command::in_text`].
    pub fn in_text(mut self, in_text: InText) -> Self {
        self.binding.in_text = Some(in_text);
        self
    }
}

impl<A> From<PasteCommand<A>> for Command<A> {
    fn from(paste: PasteCommand<A>) -> Self {
        let PasteCommand {
            title,
            run,
            on_error,
            binding,
        } = paste;
        Self {
            title,
            run: Run::Paste { run, on_error },
            binding,
            shows: Shows::Plain,
        }
    }
}

/// What a command does.
enum Run<A> {
    Plain(fn(&mut A)),
    Shell(fn(&mut A, &Shell)),
    /// Takes what the clipboard holds, from the chord's event or, for a
    /// click, a read; `on_error` hears a read that failed.
    Paste {
        run: fn(&mut A, Paste, Via),
        on_error: Option<fn(&mut A, ClipboardError)>,
    },
    /// The text field's own edit, sent to the focus origin's text field.
    Text(TextEdit),
}

impl<A> Clone for Run<A> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<A> Copy for Run<A> {}

impl<A> Clone for Command<A> {
    fn clone(&self) -> Self {
        Self {
            title: self.title,
            run: self.run,
            binding: self.binding.clone(),
            shows: self.shows,
        }
    }
}

impl<A> Command<A> {
    /// A command that is always enabled and has no shortcut. `title` is what a
    /// menu item says.
    pub fn new(title: &'static str, run: fn(&mut A)) -> Self {
        Self::running(title, Run::Plain(run))
    }

    /// TODO(prose): a command whose `run` also gets the [`Shell`] of the layout it runs in.
    pub fn with_shell(title: &'static str, run: fn(&mut A, &Shell)) -> Self {
        Self::running(title, Run::Shell(run))
    }

    fn running(title: &'static str, run: Run<A>) -> Self {
        Self {
            title,
            run,
            binding: Binding::default(),
            shows: Shows::Plain,
        }
    }

    /// A command that pastes: `run` gets what the clipboard holds. From the
    /// chord that is what the paste event carried; from a menu item or a
    /// button it is a read of the clipboard. Both are collapsed the same way,
    /// to one [`Paste`]: the text if there is any, else the image; the [`Via`]
    /// says which it was. A read that
    /// fails does not run the command: [`on_error`](PasteCommand::on_error) hears it.
    pub fn paste(title: &'static str, run: fn(&mut A, Paste, Via)) -> PasteCommand<A> {
        PasteCommand {
            title,
            run,
            on_error: None,
            binding: Binding::default(),
        }
    }

    /// A command that makes a text field do one of its own edits: Undo, Redo,
    /// Cut, Copy, Paste or Select All, with the edit's title and chord
    /// ([`TextEdit::title`], [`TextEdit::chord`]). Put it in the table to list
    /// the edit in a menu.
    ///
    /// Activating its menu item gives the focus back to the text field that
    /// is the [focus origin](Shell::focus_origin) (it had the focus before
    /// the menu took it) and sends the field the edit's key, so the field
    /// does the edit as if the key had been pressed; with no such field, the
    /// key goes to the page, where a Copy copies the page's selected text.
    /// With no such field the item is disabled, but for a Copy while the page
    /// has text selected. The command never takes its chord: pressed on the
    /// keyboard, the chord reaches the field as it always does.
    ///
    /// ```
    /// use eggshell_ui::{Command, Commands, TextEdit};
    ///
    /// #[derive(Hash, Debug)]
    /// enum Cmd { Copy, Paste }
    ///
    /// let table: Commands<()> = Commands::new()
    ///     .add(Cmd::Copy, Command::text_edit(TextEdit::Copy))
    ///     .add(Cmd::Paste, Command::text_edit(TextEdit::Paste));
    /// assert_eq!(table.get(Cmd::Copy).map(Command::title), Some("Copy"));
    /// ```
    pub fn text_edit(edit: TextEdit) -> Self {
        Self::running(edit.title(), Run::Text(edit)).shortcut(edit.chord())
    }

    /// The chord that runs the command. Use [`egui::Modifiers::COMMAND`] for
    /// the platform's command key: it is shown as `Cmd` on macOS and `Ctrl`
    /// elsewhere. `Cmd+X`, `Cmd+C` and `Cmd+V` are matched as the cut, copy and
    /// paste events egui's backends send for them.
    pub fn shortcut(mut self, shortcut: Chord) -> Self {
        self.binding.shortcut = Some(shortcut);
        self
    }

    /// Another chord that runs the command, for a habit the
    /// [`shortcut`](Self::shortcut) does not cover (`Cmd+F` beside `Cmd+K`
    /// for search). Menus and palettes show only the shortcut. Each call adds
    /// one.
    pub fn alternate_shortcut(mut self, shortcut: Chord) -> Self {
        self.binding.alternates.push(shortcut);
        self
    }

    /// Whether the command can run now. A disabled command's menu item is
    /// disabled and its chord is left alone, so whatever is underneath it
    /// still gets the key.
    ///
    /// While the [focus origin](Shell::focus_origin) is a text field, the
    /// field decides instead for a command whose chord would go to the
    /// field (see [`is_enabled`](Self::is_enabled)).
    pub fn enabled(mut self, enabled: fn(&A) -> bool) -> Self {
        self.binding.enabled = enabled;
        self
    }

    /// Whether the command can run now, from the application data and the
    /// [focus origin](Shell::focus_origin), `None` when nothing is: so that
    /// a Delete is enabled only while a row of a list is the origin, say.
    /// Each call replaces the last; with [`enabled`](Self::enabled) too, the
    /// command is enabled only while both say so.
    ///
    /// ```
    /// use eggshell_ui::{Command, FocusOrigin};
    ///
    /// #[derive(Default)]
    /// struct App { rows: Vec<String> }
    ///
    /// let delete = Command::new("Delete", |app: &mut App| { app.rows.pop(); })
    ///     .enabled(|app| !app.rows.is_empty())
    ///     .enabled_by_origin(|_, origin: Option<&FocusOrigin>| {
    ///         origin.is_some_and(|origin| !origin.is_text())
    ///     });
    /// ```
    pub fn enabled_by_origin(mut self, enabled: fn(&A, Option<&FocusOrigin>) -> bool) -> Self {
        self.binding.enabled_by_origin = Some(enabled);
        self
    }

    /// Overrides what the command does while a text field has the keyboard.
    pub fn in_text(mut self, in_text: InText) -> Self {
        self.binding.in_text = Some(in_text);
        self
    }

    /// TODO(prose): makes the command a setting that is on or off: its menu items show a check mark where `checked` is on.
    pub fn checked(mut self, checked: fn(&A) -> Mark) -> Self {
        self.shows = Shows::Checked(checked);
        self
    }

    /// TODO(prose): makes the command one choice among several: its menu items show a dot where `chosen` is on.
    pub fn chosen(mut self, chosen: fn(&A) -> Mark) -> Self {
        self.shows = Shows::Chosen(chosen);
        self
    }

    /// TODO(prose): whether the command is a plain action, or a setting or a choice and how `app` has it.
    pub fn state(&self, app: &A) -> CommandState {
        match self.shows {
            Shows::Plain => CommandState::Plain,
            Shows::Checked(checked) => CommandState::Checked(checked(app)),
            Shows::Chosen(chosen) => CommandState::Chosen(chosen(app)),
        }
    }

    /// What a menu item for the command says.
    pub fn title(&self) -> &'static str {
        self.title
    }

    /// The chord that runs the command and that its menu items show: the one
    /// given to [`shortcut`](Self::shortcut). The `get_` keeps it apart from
    /// that setter, as `std::process::Command` has `arg` and `get_args`.
    pub fn get_shortcut(&self) -> Option<KeyboardShortcut> {
        self.binding.shortcut.map(KeyboardShortcut::from)
    }

    /// Every chord that runs the command: its [`shortcut`](Self::shortcut),
    /// then its [alternates](Self::alternate_shortcut).
    pub fn get_shortcuts(&self) -> impl Iterator<Item = KeyboardShortcut> + '_ {
        self.binding.chords()
    }

    /// TODO(prose): the chord as the platform writes it, as a menu item for the command shows it.
    pub fn shortcut_text(&self, ctx: &Context) -> Option<String> {
        self.get_shortcut().map(|chord| ctx.format_shortcut(&chord))
    }

    /// TODO(prose): whether the command can run now; what a palette asks before it offers it.
    ///
    /// While the [focus origin](Shell::focus_origin) is a text field, the
    /// field decides for a [`text_edit`](Self::text_edit) command and for a
    /// command whose chord activating it would send to the field: Cut and
    /// Copy while the field has a selection, Paste while the clipboard holds
    /// text (always on the web, where reading the clipboard can ask the
    /// user), Undo and Redo while the field has an edit to take back or make
    /// again, Select All while the field holds text, any other chord always.
    /// With no text field as the origin, a `text_edit` command has nothing to
    /// act on and is disabled, but for Copy while the page has text selected,
    /// which it copies. Otherwise [`enabled`](Self::enabled) and
    /// [`enabled_by_origin`](Self::enabled_by_origin) decide.
    pub fn is_enabled(&self, app: &A, shell: &Shell) -> bool {
        let origin = shell.focus_origin();
        if let Some((target, chord)) = self.field_target(origin.as_ref()) {
            return target.allows(chord, shell);
        }
        let page = match self.run {
            Run::Text(TextEdit::Copy) => crate::text_select::has_selection(shell.ctx()),
            Run::Text(_) => false,
            _ => true,
        };
        page && (self.binding.enabled)(app)
            && self
                .binding
                .enabled_by_origin
                .is_none_or(|enabled| enabled(app, origin.as_ref()))
    }

    /// The application's own say, without a shell, for a test of a model
    /// that has none.
    #[cfg(test)]
    pub(crate) fn enabled_by_app(&self, app: &A) -> bool {
        (self.binding.enabled)(app)
    }

    /// The origin's text field and the chord the command would send it, if
    /// activating the command now would send one.
    fn field_target(&self, origin: Option<&FocusOrigin>) -> Option<(EditTarget, KeyboardShortcut)> {
        let target = origin?.edit_target()?;
        let chord = match self.run {
            Run::Text(edit) => edit.chord().into(),
            _ => self
                .get_shortcut()
                .filter(|&chord| !self.fires_while_typing(chord))?,
        };
        Some((target, chord))
    }

    /// TODO(prose): runs the command from the application's own code (a paste reads the clipboard), whether or not it [`is_enabled`](Self::is_enabled). Unlike a click on its menu item, it never sends its chord to a text field.
    pub fn run(&self, app: &mut A, shell: &Shell) {
        self.fire(app, Contents::Read(Answer::Now), shell);
    }

    fn fire(&self, app: &mut A, contents: Contents, shell: &Shell) {
        match self.run {
            Run::Plain(run) => run(app),
            Run::Shell(run) => run(app, shell),
            Run::Paste { run, .. } => {
                let read = match contents {
                    Contents::Event(paste) => return run(app, paste, Via::Event),
                    Contents::Read(Answer::Now) => shell.read_clipboard(),
                    Contents::Read(Answer::Later(id)) => {
                        let later = arrival(shell, |edits| &mut edits.commands, id);
                        match shell.read_clipboard_then(later) {
                            Some(read) => read,
                            None => return,
                        }
                    }
                };
                self.answer(app, read);
            }
            Run::Text(edit) => send_to_text(shell, edit.chord().into()),
        }
    }

    /// Runs a paste command on what a read of the clipboard found, or tells
    /// its `on_error` why the read failed.
    fn answer(&self, app: &mut A, read: Result<Clipboard, ClipboardError>) {
        let Run::Paste { run, on_error } = self.run else {
            return;
        };
        match read {
            Ok(held) => run(app, Paste::from(held), Via::Read),
            Err(error) => {
                if let Some(hear) = on_error {
                    hear(app, error);
                }
            }
        }
    }

    /// Runs the command as a click on an item or a button for it does, in a
    /// menu, the system menu bar or the window. While the
    /// [focus origin](Shell::focus_origin) is a text field, a command that
    /// would leave its chord to the field sends the chord to the field
    /// instead of running.
    pub(crate) fn activate(&self, id: Id, app: &mut A, shell: &Shell) {
        let typing = shell.focus_origin().is_some_and(|origin| origin.is_text());
        match self.get_shortcut() {
            Some(chord)
                if typing
                    && !matches!(self.run, Run::Text(_))
                    && !self.fires_while_typing(chord) =>
            {
                send_to_text(shell, chord);
            }
            _ => self.fire(app, Contents::Read(Answer::Later(id)), shell),
        }
    }

    /// Whether the command is one of a text field's own edits.
    pub(crate) fn is_text_edit(&self) -> bool {
        matches!(self.run, Run::Text(_))
    }

    /// The command's chords a press of which would run the command now.
    fn armed(&self, typing: Typing, app: &A, shell: &Shell) -> Vec<KeyboardShortcut> {
        if self.is_text_edit() || !self.is_enabled(app, shell) {
            return Vec::new();
        }
        self.get_shortcuts()
            .filter(|&chord| typing == Typing::No || self.fires_while_typing(chord))
            .collect()
    }

    fn fires_while_typing(&self, shortcut: KeyboardShortcut) -> bool {
        match self.binding.in_text {
            Some(InText::Fire) => true,
            Some(InText::Yield) => false,
            None => !edits_text(shortcut),
        }
    }
}

/// One of the edits every text field makes itself, which a
/// [`Command::text_edit`] puts in a menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// Exhaustive: these are the edits egui's text fields answer.
pub enum TextEdit {
    /// Takes back the last edit: `Cmd+Z`.
    Undo,
    /// Makes the edit taken back again: `Cmd+Shift+Z`.
    Redo,
    /// Moves the selected text to the clipboard: `Cmd+X`.
    Cut,
    /// Puts the selected text on the clipboard: `Cmd+C`.
    Copy,
    /// Puts the clipboard's text in place of the selection: `Cmd+V`.
    Paste,
    /// Selects the whole text: `Cmd+A`.
    SelectAll,
}

impl TextEdit {
    const ALL: [Self; 6] = [
        Self::Undo,
        Self::Redo,
        Self::Cut,
        Self::Copy,
        Self::Paste,
        Self::SelectAll,
    ];

    /// The edit a press of `chord` makes in a text field, matched exactly.
    fn of(chord: KeyboardShortcut) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|edit| same_chord(edit.chord().into(), chord))
    }

    /// What its menu item says.
    pub fn title(self) -> &'static str {
        match self {
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::Cut => "Cut",
            Self::Copy => "Copy",
            Self::Paste => "Paste",
            Self::SelectAll => "Select All",
        }
    }

    /// The chord a text field does the edit on.
    pub const fn chord(self) -> Chord {
        let (modifiers, key) = match self {
            Self::Undo => (Modifiers::COMMAND, EguiKey::Z),
            Self::Redo => (
                Modifiers {
                    shift: true,
                    ..Modifiers::COMMAND
                },
                EguiKey::Z,
            ),
            Self::Cut => (Modifiers::COMMAND, EguiKey::X),
            Self::Copy => (Modifiers::COMMAND, EguiKey::C),
            Self::Paste => (Modifiers::COMMAND, EguiKey::V),
            Self::SelectAll => (Modifiers::COMMAND, EguiKey::A),
        };
        Chord(KeyboardShortcut::new(modifiers, key))
    }
}

/// The text field a menu's edit goes to, and its selection as it was when
/// it last had focus: egui drops a field's selection once it loses focus.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EditTarget {
    field: Id,
    selection: Option<egui::text::CCursorRange>,
    /// What the field could do, if the library drew it.
    can: Option<FieldCan>,
}

/// What a text field the library draws could do as it was last drawn with
/// focus, beyond its selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FieldCan {
    copy: bool,
    undo: bool,
    redo: bool,
    select_all: bool,
}

/// Whether a field lets its text be copied: a password field does not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Copies {
    Yes,
    No,
}

impl FieldCan {
    fn key(field: Id) -> Id {
        field.with("eggshell-field-can")
    }

    /// Notes what the focused field `field` holding `text` could do.
    pub(crate) fn note(ctx: &Context, field: Id, text: &str, copies: Copies) {
        let Some(state) = egui::text_edit::TextEditState::load(ctx, field) else {
            return;
        };
        let undoer = state.undoer();
        let now = state
            .cursor
            .char_range()
            .map(|range| (range, text.to_owned()));
        let can = Self {
            copy: copies == Copies::Yes,
            undo: now.as_ref().is_some_and(|now| undoer.has_undo(now)),
            redo: now.as_ref().is_some_and(|now| undoer.has_redo(now)),
            select_all: !text.is_empty(),
        };
        ctx.data_mut(|data| data.insert_temp(Self::key(field), can));
    }
}

impl EditTarget {
    /// The focused field `field`, as it is now.
    pub(crate) fn of(ctx: &Context, field: Id) -> Self {
        let selection = egui::text_edit::TextEditState::load(ctx, field)
            .and_then(|state| state.cursor.char_range());
        let can = ctx.data(|data| data.get_temp::<FieldCan>(FieldCan::key(field)));
        Self {
            field,
            selection,
            can,
        }
    }

    /// Whether the field would act on `chord` now: an edit that has
    /// something to act on, or any other chord. What a field the library
    /// did not draw could do beyond its selection is not known, so it is
    /// taken to be able to.
    fn allows(self, chord: KeyboardShortcut, shell: &Shell) -> bool {
        let selected = self
            .selection
            .is_some_and(|range| range.primary.index != range.secondary.index);
        let can = |says: fn(FieldCan) -> bool| self.can.is_none_or(says);
        match TextEdit::of(chord) {
            Some(TextEdit::Cut | TextEdit::Copy) => selected && can(|can| can.copy),
            Some(TextEdit::Paste) => shell.holds_text(),
            Some(TextEdit::Undo) => can(|can| can.undo),
            Some(TextEdit::Redo) => can(|can| can.redo),
            Some(TextEdit::SelectAll) => can(|can| can.select_all),
            None => true,
        }
    }

    /// Gives the field its focus and its selection back, if it is still on
    /// screen.
    fn restore(self, ctx: &Context) {
        if ctx.read_response(self.field).is_none() {
            return;
        }
        if let Some(mut state) = egui::text_edit::TextEditState::load(ctx, self.field) {
            state.cursor.set_char_range(self.selection);
            state.store(ctx, self.field);
        }
        ctx.memory_mut(|memory| memory.request_focus(self.field));
    }
}

/// An edit waiting for the next dispatch, and the field it is for.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PendingEdit {
    chord: KeyboardShortcut,
    target: Option<EditTarget>,
}

/// What a layout keeps of the text field edits a menu sends, and of the
/// clipboard reads that answer after the pass that asked.
#[derive(Default)]
pub(crate) struct TextEdits {
    pending: Vec<PendingEdit>,
    pastes: Answers<Option<EditTarget>>,
    commands: Answers<Id>,
}

/// Clipboard reads that resolved, each with what it was for.
pub(crate) type Answers<T> = Vec<(T, Result<Clipboard, ClipboardError>)>;

/// Where a paste command's contents come from.
enum Contents {
    /// The chord's paste event, with what the backend read.
    Event(Paste),
    /// A read of the clipboard.
    Read(Answer),
}

/// When a paste command hears a read that resolves after the pass that
/// asked: at a later dispatch, as the command `Id` names it in the live
/// tables, or never, for a command the application runs itself, which
/// reads at once.
#[derive(Clone, Copy)]
enum Answer {
    Later(Id),
    Now,
}

/// What a read that resolves later does: keeps it, for `list` of the
/// layout's edits, with `key`, and asks for a pass to deliver it.
fn arrival<T: Send + 'static>(
    shell: &Shell,
    list: fn(&mut TextEdits) -> &mut Answers<T>,
    key: T,
) -> impl FnOnce(Result<Clipboard, ClipboardError>) + Send + 'static {
    let (ctx, kept) = (shell.ctx().clone(), shell.kept.clone());
    let viewport = ctx.viewport_id();
    move |read| {
        kept.viewport(viewport, |here| list(&mut here.edits).push((key, read)));
        ctx.request_repaint_of(viewport);
    }
}

/// Takes the paste commands' reads that resolved since the last dispatch.
pub(crate) fn take_answers(shell: &Shell) -> Answers<Id> {
    shell.kept.viewport(shell.ctx().viewport_id(), |here| {
        std::mem::take(&mut here.edits.commands)
    })
}

/// Queues `chord` for the text field that is the focus origin, at the next
/// dispatch.
/// A paste reads the clipboard now, in the pass of the click: Safari lets
/// a page read it only while it handles the user's gesture.
fn send_to_text(shell: &Shell, chord: KeyboardShortcut) {
    let ctx = shell.ctx();
    let target = shell.focus_origin().and_then(|origin| origin.edit_target());
    if is_paste_chord(chord) {
        let later = arrival(shell, |edits| &mut edits.pastes, target);
        if let Some(read) = shell.read_clipboard_then(later) {
            shell.kept.viewport(ctx.viewport_id(), |here| {
                here.edits.pastes.push((target, read));
            });
        }
    } else {
        shell.kept.viewport(ctx.viewport_id(), |here| {
            here.edits.pending.push(PendingEdit { chord, target });
        });
    }
    ctx.request_repaint();
}

/// Sends the queued edits: focus and the selection go back to each one's
/// field, if it is still on screen, and egui receives the chord as its
/// backends send it. Run after the dispatcher, so the edits reach the
/// fields, never a command.
pub(crate) fn send_edits(shell: &Shell) {
    let ctx = shell.ctx();
    let (pending, pastes) = shell.kept.viewport(ctx.viewport_id(), |here| {
        (
            std::mem::take(&mut here.edits.pending),
            std::mem::take(&mut here.edits.pastes),
        )
    });
    for (target, read) in pastes {
        if let Some(target) = target {
            target.restore(ctx);
        }
        paste(ctx, read);
    }
    for PendingEdit { chord, target } in pending {
        match target {
            Some(target) => target.restore(ctx),
            None if TextEdit::of(chord) == Some(TextEdit::Copy) => {
                crate::text_select::copy(ctx);
                continue;
            }
            None => {}
        }
        ctx.input_mut(|input| input.events.push(chord_event(chord)));
    }
}

/// Gives egui the paste event of the text a read found. A failed read
/// pastes nothing, as a refused paste chord does.
fn paste(ctx: &Context, read: Result<Clipboard, ClipboardError>) {
    if let Some(text) = read.ok().and_then(|held| held.text) {
        ctx.input_mut(|input| input.events.push(Event::Paste(text)));
    }
}

/// The event egui's backends send for a press of `chord`, but for the
/// paste chord, whose event carries a read: a cut or copy event for `Cmd+X`
/// and `Cmd+C`, a key press otherwise.
fn chord_event(chord: KeyboardShortcut) -> Event {
    if is_clipboard_chord(chord) {
        match chord.logical_key {
            EguiKey::X => return Event::Cut,
            EguiKey::C => return Event::Copy,
            _ => {}
        }
    }
    Event::Key {
        key: chord.logical_key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: chord.modifiers,
    }
}

/// Whether a text field would act on the chord: egui's own list of chords that
/// conflict with editing, and the commands every text field answers.
fn edits_text(shortcut: KeyboardShortcut) -> bool {
    shortcut.conflicts_with_text_editing()
        || matches!(
            shortcut.logical_key,
            EguiKey::A
                | EguiKey::C
                | EguiKey::V
                | EguiKey::X
                | EguiKey::Y
                | EguiKey::Z
                | EguiKey::Backspace
                | EguiKey::Delete
        )
}

struct Entry<A> {
    id: Id,
    readable: String,
    command: Command<A>,
}

impl<A> Clone for Entry<A> {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            readable: self.readable.clone(),
            command: self.command.clone(),
        }
    }
}

/// The commands of a root, in the order they are tried. Each is named by a key
/// of the application's own, usually one enum.
pub struct Commands<A> {
    entries: Vec<Entry<A>>,
    handlers: Vec<EntryHandler<A>>,
}

/// The handler of an [`Entries`], under its command's id.
struct EntryHandler<A> {
    id: Id,
    readable: String,
    handler: Handler<A>,
}

impl<A> Clone for EntryHandler<A> {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            readable: self.readable.clone(),
            handler: self.handler.clone(),
        }
    }
}

impl<A> Default for Commands<A> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            handlers: Vec::new(),
        }
    }
}

impl<A> Clone for Commands<A> {
    fn clone(&self) -> Self {
        Self {
            entries: self.entries.clone(),
            handlers: self.handlers.clone(),
        }
    }
}

impl<A> Commands<A> {
    /// An empty table.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `command` under `id`.
    pub fn add<K: Key>(mut self, id: K, command: impl Into<Command<A>>) -> Self {
        self.entries.push(Entry {
            id: child_id_ref(Id::NULL, &id),
            readable: format!("{id:?}"),
            command: command.into(),
        });
        self
    }

    /// Adds `command` as what the items of `entries` run, each with its own
    /// argument. It is not a [`Command`]: no chord runs it, and an item for
    /// its id made with [`Menu::command`] finds nothing.
    ///
    /// [`Menu::command`]: crate::owned::menu::Menu::command
    pub fn add_entries<C: Key, T: Key + Clone + Send + Sync>(
        mut self,
        entries: Entries<C, T>,
        command: EntryCommand<A, T>,
    ) -> Self
    where
        A: 'static,
    {
        self.handlers.push(EntryHandler {
            id: entries.family(),
            readable: entries.readable(),
            handler: Handler::new(command),
        });
        self
    }

    /// The commands, in the order they are tried, for a reader of the table
    /// other than the menus and the dispatcher, such as a native menu bar.
    pub fn iter(&self) -> impl Iterator<Item = &Command<A>> {
        self.entries.iter().map(|entry| &entry.command)
    }

    /// Each command with the id it was added under, in order.
    #[cfg(feature = "command")]
    pub(crate) fn with_ids(&self) -> impl Iterator<Item = (Id, &Command<A>)> {
        self.entries.iter().map(|entry| (entry.id, &entry.command))
    }

    /// TODO(prose): the command added under `id`, or `None` if there is none.
    pub fn get<K: Key>(&self, id: K) -> Option<&Command<A>> {
        self.find(child_id(Id::NULL, id))
    }

    /// Each command with its id and its key's `Debug` text.
    #[cfg_attr(not(feature = "native-menubar"), expect(dead_code))]
    pub(crate) fn entries(&self) -> impl Iterator<Item = (Id, &str, &Command<A>)> {
        self.entries
            .iter()
            .map(|entry| (entry.id, entry.readable.as_str(), &entry.command))
    }

    pub(crate) fn find(&self, id: Id) -> Option<&Command<A>> {
        self.entries
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| &entry.command)
    }

    /// The handler of the entries of the command `id`.
    pub(crate) fn find_entries(&self, id: Id) -> Option<&Handler<A>> {
        self.handlers
            .iter()
            .find(|handler| handler.id == id)
            .map(|handler| &handler.handler)
    }

    /// Reports what makes a table ambiguous to dispatch: the same key
    /// twice, or the same chord twice. The first entry of a key or chord is
    /// the one that runs.
    #[track_caller]
    pub(crate) fn validate(&self, ctx: &Context) {
        self.validate_on(ctx, Host::CURRENT);
    }

    #[track_caller]
    fn validate_on(&self, ctx: &Context, host: Host) {
        let ids = self
            .entries
            .iter()
            .map(|entry| (entry.id, entry.readable.as_str()));
        let handlers = self
            .handlers
            .iter()
            .map(|handler| (handler.id, handler.readable.as_str()));
        let all: Vec<(Id, &str)> = ids.chain(handlers).collect();
        for (at, &(id, readable)) in all.iter().enumerate().skip(self.entries.len()) {
            let earlier = all.get(..at).unwrap_or_default();
            if let Some((_, first)) = earlier.iter().find(|(other, _)| *other == id) {
                report(ctx, Problem::DuplicateCommand, Some(id), || {
                    format!("command {readable} is added twice (first as {first})")
                });
            }
        }
        for (at, entry) in self.entries.iter().enumerate() {
            let Entry {
                readable, command, ..
            } = entry;
            let earlier = self.entries.get(..at).unwrap_or_default();
            if let Some(first) = earlier.iter().find(|other| other.id == entry.id) {
                report(ctx, Problem::DuplicateCommand, Some(entry.id), || {
                    format!(
                        "command {readable} is added twice (first as {}); the first runs",
                        first.readable
                    )
                });
            }
            for shortcut in command.get_shortcuts() {
                if host == Host::Web && cfg!(debug_assertions) && browser_keeps(shortcut) {
                    report(ctx, Problem::BrowserChord, Some(entry.id), || {
                        format!(
                            "command {readable} is bound to {}, which the browser keeps: on the web the chord never reaches the app",
                            ctx.format_shortcut(&shortcut)
                        )
                    });
                }
                if let Some(other) = earlier.iter().find(|other| {
                    other
                        .command
                        .get_shortcuts()
                        .any(|other| same_chord(other, shortcut))
                }) {
                    report(ctx, Problem::DuplicateChord, Some(entry.id), || {
                        format!(
                            "commands {} and {readable} are bound to the same chord; the first runs",
                            other.readable
                        )
                    });
                }
            }
        }
    }
}

fn same_chord(a: KeyboardShortcut, b: KeyboardShortcut) -> bool {
    presses(b, a.logical_key, a.modifiers)
}

/// Whether pressing `key` with `held` is a press of `chord`, its modifiers
/// matched exactly.
pub(crate) fn presses(chord: KeyboardShortcut, key: EguiKey, held: Modifiers) -> bool {
    key == chord.logical_key && held.matches_exact(chord.modifiers)
}

/// Whether `chord` arrives as a cut, copy or paste event rather than a key
/// press: `Cmd+X`, `Cmd+C` or `Cmd+V`.
fn is_paste_chord(chord: KeyboardShortcut) -> bool {
    is_clipboard_chord(chord) && chord.logical_key == EguiKey::V
}

pub(crate) fn is_clipboard_chord(chord: KeyboardShortcut) -> bool {
    matches!(chord.logical_key, EguiKey::X | EguiKey::C | EguiKey::V)
        && Modifiers::COMMAND.matches_exact(chord.modifiers)
}

/// Where the application runs, for what reaches it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Host {
    Web,
    Native,
}

impl Host {
    const CURRENT: Self = if cfg!(target_arch = "wasm32") {
        Self::Web
    } else {
        Self::Native
    };
}

/// Whether a browser acts on `chord` before the page sees it, so a page
/// cannot take it: closing, opening and switching tabs and windows, and
/// quitting.
fn browser_keeps(chord: KeyboardShortcut) -> bool {
    let KeyboardShortcut {
        modifiers,
        logical_key,
    } = chord;
    let command = modifiers.command || modifiers.ctrl || modifiers.mac_cmd;
    if !command || modifiers.alt {
        return false;
    }
    match logical_key {
        EguiKey::W | EguiKey::T | EguiKey::N | EguiKey::Q | EguiKey::Tab => true,
        EguiKey::OpenBracket | EguiKey::CloseBracket => modifiers.shift,
        _ => false,
    }
}

/// What a walk of the live tables does with each command a chord would run
/// now.
pub(crate) enum Visit<'v> {
    /// Runs the command if the frame pressed its chord.
    Fire,
    /// Collects the chord.
    Claim(&'v mut Vec<KeyboardShortcut>),
    /// Hands each paste command the reads that resolved for it.
    Answer(&'v mut Answers<Id>),
}

/// What runs a table's chords on the application data.
pub(crate) type Dispatch<A> = Box<dyn Fn(&Context, &Shell, Typing, &mut A, &mut Visit<'_>)>;

/// A command table as the draw runs it: the root it was declared in and, for
/// a mount's, the mount that focus must be within.
pub(crate) struct Declared<A> {
    pub(crate) root: usize,
    pub(crate) within: Option<Within>,
    pub(crate) table: Table<A>,
}

/// A table of the application data's own type, or a mount's, which reaches
/// its data through the mount's lens.
pub(crate) enum Table<A> {
    Own(Commands<A>),
    Lifted(Dispatch<A>),
}

/// The mount a table was declared in, and how many mounts deep it is.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Within {
    pub(crate) mount: Id,
    pub(crate) depth: usize,
}

impl<A> Table<A> {
    fn visit(
        &self,
        ctx: &Context,
        shell: &Shell,
        typing: Typing,
        app: &mut A,
        visit: &mut Visit<'_>,
    ) {
        match self {
            Self::Own(table) => table.visit(ctx, shell, typing, app, visit),
            Self::Lifted(dispatch) => dispatch(ctx, shell, typing, app, visit),
        }
    }
}

/// Walks the tables of the live roots, topmost first, each root's mounts that
/// hold focus before the root's own table, the innermost mount first: a
/// chord goes to the innermost table that has it.
pub(crate) fn visit_all<A>(
    ctx: &Context,
    shell: &Shell,
    typing: Typing,
    (declared, live): (&[Declared<A>], &[usize]),
    app: &mut A,
    visit: &mut Visit<'_>,
) {
    for &root in live {
        let mut here: Vec<&Declared<A>> = declared
            .iter()
            .filter(|table| table.root == root)
            .filter(|table| {
                table
                    .within
                    .is_none_or(|within| shell.mount_selected(within.mount))
            })
            .collect();
        here.sort_by_key(|table| {
            std::cmp::Reverse(table.within.map_or(0, |within| within.depth + 1))
        });
        for table in here {
            table.table.visit(ctx, shell, typing, app, visit);
        }
    }
}

/// The command `id` names in the live tables, the nearest first, as
/// [`visit_all`] walks them. A mount's table is reached only through its
/// lens, so its commands are not found here.
#[cfg_attr(not(feature = "native-menubar"), expect(dead_code))]
pub(crate) fn find_live<'t, A>(
    shell: &Shell,
    tables: (&'t [Declared<A>], &[usize]),
    id: Id,
) -> Option<&'t Command<A>> {
    live_own(shell, tables).find_map(|table| table.find(id))
}

/// The handler of the entries of the command `id` in the live tables, as
/// [`find_live`] finds a command.
#[cfg_attr(not(feature = "native-menubar"), expect(dead_code))]
pub(crate) fn find_live_entries<'t, A>(
    shell: &Shell,
    tables: (&'t [Declared<A>], &[usize]),
    id: Id,
) -> Option<&'t Handler<A>> {
    live_own(shell, tables).find_map(|table| table.find_entries(id))
}

/// The live tables of the application data's own type, the nearest first.
#[cfg_attr(not(feature = "native-menubar"), expect(dead_code))]
fn live_own<'t, A>(
    shell: &Shell,
    (declared, live): (&'t [Declared<A>], &[usize]),
) -> impl Iterator<Item = &'t Commands<A>> {
    live.iter().flat_map(move |&root| {
        declared
            .iter()
            .filter(move |table| table.root == root)
            .filter(|table| {
                table
                    .within
                    .is_none_or(|within| shell.mount_selected(within.mount))
            })
            .filter_map(|table| match &table.table {
                Table::Own(table) => Some(table),
                Table::Lifted(_) => None,
            })
    })
}

/// A command as `app` has it now, for an item or a button that runs it.
pub(crate) struct Bound<A> {
    pub(crate) id: Id,
    pub(crate) command: Command<A>,
    pub(crate) enablement: Enablement,
    pub(crate) state: CommandState,
}

/// The command `id` names in `tables`, from the tables whose chords are live
/// in the root being built, as `app` has it.
pub(crate) fn look_up<A>(
    core: &crate::pipeline::FrameCore<'_>,
    tables: &[(usize, Commands<A>)],
    (app, shell): (&A, &Shell),
    id: Id,
) -> Option<Bound<A>> {
    let command = live_here(core, tables)
        .find_map(|table| table.find(id))
        .cloned()?;
    Some(Bound {
        id,
        enablement: command.is_enabled(app, shell).into(),
        state: command.state(app),
        command,
    })
}

/// The handler of the entries of the command `id` in `tables`, as
/// [`look_up`] finds a command.
pub(crate) fn look_up_entries<A>(
    core: &crate::pipeline::FrameCore<'_>,
    tables: &[(usize, Commands<A>)],
    id: Id,
) -> Option<Handler<A>> {
    live_here(core, tables)
        .find_map(|table| table.find_entries(id))
        .cloned()
}

/// The tables whose chords are live in the root being built, the nearest
/// first.
fn live_here<'t, A>(
    core: &crate::pipeline::FrameCore<'_>,
    tables: &'t [(usize, Commands<A>)],
) -> impl Iterator<Item = &'t Commands<A>> {
    let roots = &core.roots;
    let live = live_roots(
        core.current,
        |root| roots.get(root).and_then(crate::roots::RootDecl::parent),
        |root| roots.get(root).is_some_and(|root| root.is_modal()),
    );
    live.into_iter()
        .filter_map(|root| tables.iter().find(|(at, _)| *at == root))
        .map(|(_, table)| table)
}

/// The roots whose commands are live from `start`: `start`, then the root
/// that opened it, and so on up to the page, ending at the first modal, whose
/// own table is the last that runs. The dispatcher and a menu item's lookup
/// both go by this, so an item offers exactly the commands whose chords run.
pub(crate) fn live_roots(
    start: usize,
    parent_of: impl Fn(usize) -> Option<usize>,
    is_modal: impl Fn(usize) -> bool,
) -> Vec<usize> {
    let mut live = vec![start];
    let mut at = start;
    while !is_modal(at) {
        let Some(parent) = parent_of(at) else { break };
        live.push(parent);
        at = parent;
    }
    live
}

impl<A> Commands<A> {
    /// Visits the commands of the table a chord would run now, in table
    /// order: firing runs each whose chord this frame pressed, once, taking
    /// the key from the frame's input. A chord is left alone for a command
    /// that is disabled, or that yields to a text field that has the
    /// keyboard.
    pub(crate) fn visit(
        &self,
        ctx: &Context,
        shell: &Shell,
        typing: Typing,
        app: &mut A,
        visit: &mut Visit<'_>,
    ) {
        for &Entry {
            id, ref command, ..
        } in &self.entries
        {
            match visit {
                Visit::Fire => {
                    let pressed = command
                        .armed(typing, app, shell)
                        .into_iter()
                        .filter_map(|chord| consume(ctx, chord))
                        .reduce(|first, _| first);
                    if let Some(press) = pressed {
                        command.fire(app, press.contents(id), shell);
                        ctx.request_repaint();
                    }
                }
                Visit::Claim(chords) => chords.extend(command.armed(typing, app, shell)),
                Visit::Answer(answers) => {
                    while let Some(at) = answers.iter().position(|(to, _)| *to == id) {
                        let (_, read) = answers.remove(at);
                        command.answer(app, read);
                    }
                }
            }
        }
    }
}

/// How a chord arrived.
enum Press {
    /// As a key press, or a cut or copy event: nothing came with it.
    Key,
    /// As a paste event, with what the backend read from the clipboard.
    Paste(Paste),
}

impl Press {
    fn contents(self, id: Id) -> Contents {
        match self {
            Self::Key => Contents::Read(Answer::Later(id)),
            Self::Paste(paste) => Contents::Event(paste),
        }
    }
}

/// Takes the presses of `chord` from the frame, matching its modifiers
/// exactly, and says whether there were any.
pub(crate) fn take(ctx: &Context, chord: KeyboardShortcut) -> bool {
    consume(ctx, chord).is_some()
}

/// Takes the presses of `shortcut` from the frame, matching its modifiers
/// exactly. Cut, copy and paste are presses of `Cmd+X`, `Cmd+C` and `Cmd+V`
/// here, since egui's backends send those chords as events of their own and
/// no key press. A paste carries what the backend read: the first of them, if
/// there are several.
fn consume(ctx: &Context, shortcut: KeyboardShortcut) -> Option<Press> {
    let logical_key = shortcut.logical_key;
    let clipboard = |key| logical_key == key && is_clipboard_chord(shortcut);
    ctx.input_mut(|input| {
        let mut pressed = None;
        input.events.retain(|event| {
            let press = match event {
                Event::Key {
                    key,
                    modifiers: held,
                    pressed: true,
                    ..
                } => presses(shortcut, *key, *held).then_some(Press::Key),
                Event::Cut => clipboard(EguiKey::X).then_some(Press::Key),
                Event::Copy => clipboard(EguiKey::C).then_some(Press::Key),
                Event::Paste(_) | Event::PasteImage(_) => clipboard(EguiKey::V)
                    .then(|| Paste::from_event(event).map(Press::Paste))
                    .flatten(),
                _ => None,
            };
            let taken = press.is_some();
            if pressed.is_none() {
                pressed = press;
            }
            !taken
        });
        pressed
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Hash, Debug)]
    enum Cmd {
        Close,
        Grid,
    }

    fn chord(modifiers: Modifiers, key: EguiKey) -> Chord {
        Chord::new(modifiers, key).expect("not a chord the library keeps")
    }

    fn table(close: Chord) -> Commands<()> {
        Commands::new()
            .add(Cmd::Close, Command::new("Close", |_| {}).shortcut(close))
            .add(
                Cmd::Grid,
                Command::new("Grid", |_| {})
                    .shortcut(chord(Modifiers::COMMAND | Modifiers::ALT, EguiKey::G)),
            )
    }

    fn browser_chord_reports(ctx: &Context) -> Vec<crate::Report> {
        crate::report::reports(ctx)
            .into_iter()
            .filter(|report| report.problem == Problem::BrowserChord)
            .collect()
    }

    #[test]
    fn a_command_on_a_chord_the_browser_keeps_reports_on_the_web() {
        let ctx = Context::default();
        table(chord(Modifiers::COMMAND, EguiKey::W)).validate_on(&ctx, Host::Web);
        let reports = browser_chord_reports(&ctx);
        assert_eq!(reports.len(), 1, "{reports:?}");
        assert!(
            reports[0].message.contains("Close") && reports[0].message.contains("browser keeps"),
            "{}",
            reports[0].message
        );
    }

    #[test]
    fn a_chord_the_browser_keeps_does_not_report_natively() {
        let ctx = Context::default();
        table(chord(Modifiers::COMMAND, EguiKey::W)).validate_on(&ctx, Host::Native);
        assert!(browser_chord_reports(&ctx).is_empty());
    }

    #[test]
    fn the_browser_keeps_tab_and_window_chords_only() {
        let kept = [
            (Modifiers::COMMAND, EguiKey::W),
            (Modifiers::COMMAND, EguiKey::T),
            (Modifiers::COMMAND, EguiKey::N),
            (Modifiers::COMMAND, EguiKey::Q),
            (Modifiers::COMMAND | Modifiers::SHIFT, EguiKey::T),
            (Modifiers::CTRL, EguiKey::Tab),
            (Modifiers::CTRL | Modifiers::SHIFT, EguiKey::Tab),
            (Modifiers::COMMAND | Modifiers::SHIFT, EguiKey::OpenBracket),
            (Modifiers::COMMAND | Modifiers::SHIFT, EguiKey::CloseBracket),
        ];
        for (modifiers, key) in kept {
            assert!(
                browser_keeps(KeyboardShortcut::new(modifiers, key)),
                "{modifiers:?} {key:?}"
            );
        }
        let free = [
            (Modifiers::COMMAND | Modifiers::ALT, EguiKey::G),
            (Modifiers::COMMAND | Modifiers::ALT, EguiKey::W),
            (Modifiers::NONE, EguiKey::W),
            (Modifiers::COMMAND, EguiKey::OpenBracket),
            (Modifiers::NONE, EguiKey::Tab),
        ];
        for (modifiers, key) in free {
            assert!(
                !browser_keeps(KeyboardShortcut::new(modifiers, key)),
                "{modifiers:?} {key:?}"
            );
        }
    }
}
