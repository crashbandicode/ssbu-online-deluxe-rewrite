//! Scene-independent controller UX and bounded frame statistics.
use crate::{
    config::{Config, HiddenPages},
    menu::{Action, Menu, NativePads, YouIcon},
};

/// A: never part of a window command. The game's replay Quit is L+R+A+Plus,
/// so the Debug view does not toggle while A is held (0.10.5).
const A: u64 = 1 << 0;
pub(crate) const L: u64 = 1 << 6;
pub(crate) const R: u64 = 1 << 7;
const ZL: u64 = 1 << 8;
const ZR: u64 = 1 << 9;
/// L+R+X toggles only the highlighted row's value (0.9.0): the focused
/// You-line mode on You, Vanilla+ or the manual console LLUltra resolution on
/// NetProfile, nothing elsewhere or with the window hidden. The ZR+X, ZR+Y
/// and ZR+L3 mode chords were retired in 0.9.0 after an accidental in-match
/// ZR+L3.
const X: u64 = 1 << 2;
const PLUS_MINUS: u64 = (1 << 10) | (1 << 11);
pub(crate) const LEFT: u64 = 1 << 12;
pub(crate) const UP: u64 = 1 << 13;
const RIGHT: u64 = 1 << 14;
const DOWN: u64 = 1 << 15;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum View {
    #[default]
    Hidden,
    Settings,
    Performance,
    Debug,
    /// Appended after Debug so recorded view numbers of older builds hold.
    Plugins,
    /// One plugin's own page (`PLUGIN_FLAG_OWN_PAGE`, 0.5.0); `Overlay::page`
    /// says which. Appended after Plugins for the same reason.
    PluginPage,
    /// The window's own configuration (0.6.0): the page toggles, PerfView and
    /// Hints, which until 0.5.7 were rows of Settings. Last page of the cycle,
    /// always in it. Appended for the same reason.
    Window,
}

/// Chord + Down walks Hidden → Settings → Plugins → each own page →
/// Performance → Window → Hidden. The shared Plugins page is skipped while no
/// plugin has rows on it. The own pages are the plugins that asked for one,
/// and `own_hidden` holds one entry per own page (`page` is the current
/// index): a hidden own page is skipped (0.10.0, `hide_plugin_pages` or the
/// all-pages `own_pages`). `hidden` (the INI's `hide_pages`, 0.5.3) drops the
/// shared Plugins page and/or Performance from the walk, so a plugin's own
/// page sits right after Settings and the Window page right after it;
/// Settings and Window are always in the walk, so the toggles stay
/// reachable. Plus/Minus held with the chord opens Debug from Settings,
/// Plugins, an own page or Window and keeps Debug open while it stays held;
/// Debug then continues to Performance (or Window) on a plain chord. Returns
/// the next view and own-page index.
pub fn next_view(
    view: View,
    page: usize,
    debug_modifier: bool,
    shared_available: bool,
    own_hidden: &[bool],
    hidden: HiddenPages,
) -> (View, usize) {
    let after_pages = if hidden.performance {
        (View::Window, 0)
    } else {
        (View::Performance, 0)
    };
    let shown_from = |from: usize| (from..own_hidden.len()).find(|index| !own_hidden[*index]);
    let own = match view {
        View::Settings | View::Plugins => shown_from(0),
        View::PluginPage => shown_from(page + 1),
        _ => None,
    };
    match (view, debug_modifier, own) {
        (View::Hidden, _, _) => (View::Settings, 0),
        (View::Settings | View::Plugins | View::PluginPage | View::Window, true, _) => {
            (View::Debug, page)
        }
        (View::Debug, true, _) => (View::Debug, page),
        (View::Settings, false, _) if shared_available && !hidden.plugins => (View::Plugins, 0),
        (View::Settings | View::Plugins | View::PluginPage, false, Some(next)) => {
            (View::PluginPage, next)
        }
        (View::Settings | View::Plugins | View::PluginPage | View::Debug, _, _) => after_pages,
        (View::Performance, _, _) => (View::Window, 0),
        (View::Window, _, _) => (View::Hidden, 0),
    }
}

/// The own pages' plugin ids in cycle order (0.10.0): what the Window
/// page's own-page rows edit and [`own_pages_hidden`] reads.
pub fn own_page_ids<P: crate::plugin_api::PluginRef>(plugins: &[P]) -> OwnPages<&str> {
    crate::plugin_api::page_plugins(plugins)
        .iter()
        .map(|&index| plugins[index].id.as_str())
        .collect()
}

/// One entry per own page (at most one per plugin).
pub type OwnPages<T> = crate::fixed::FixedVec<T, { deluxe_plugin_abi::MAX_PLUGINS }>;

/// Whether each own page is out of the cycle, in cycle order (0.10.0).
pub fn own_pages_hidden(config: &Config, ids: &[&str]) -> OwnPages<bool> {
    ids.iter().map(|id| config.own_page_hidden(id)).collect()
}

/// Which window command a sample completes, if any. A command fires once
/// when its whole combination is held, in any press order, and cannot fire
/// again until at least one of its buttons is released. Hardware logs showed
/// D-pad Down registering a frame before both bumpers, which the old
/// "Down edge while the chord is held" rule silently ignored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Chord + Down: cycle views (Plus/Minus also held selects Debug).
    Cycle { debug_modifier: bool },
    /// Chord + Plus/Minus without Down: open Debug, or hide it when open.
    Debug,
}

/// Latched combination state between samples.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CommandLatch {
    cycle_held: bool,
    debug_held: bool,
}

impl CommandLatch {
    pub fn sample(&mut self, buttons: u64) -> Option<Command> {
        // L+R only (0.5.3): ZL+ZR no longer opens the window, so a trigger
        // chord during play cannot bring it up and ZR stays the edit hold.
        let chord = buttons & (L | R) == L | R;
        let cycle = chord && buttons & DOWN != 0;
        let debug = chord && buttons & PLUS_MINUS != 0 && buttons & DOWN == 0;
        let fire_cycle = cycle && !self.cycle_held;
        let fire_debug = debug && !self.debug_held;
        self.cycle_held = cycle;
        // A Debug toggle that was already consumed must not re-fire when Down
        // is added and removed while Plus/Minus stays held.
        self.debug_held = chord && buttons & PLUS_MINUS != 0;
        if fire_cycle {
            Some(Command::Cycle {
                debug_modifier: buttons & PLUS_MINUS != 0,
            })
        } else if fire_debug {
            Some(Command::Debug)
        } else {
            None
        }
    }
}

#[derive(Default)]
pub struct Overlay {
    pub view: View,
    pub menu: Menu,
    /// Selected row on the Plugins page or the current own page (an index
    /// into `plugin_api::rows_for`, which on the shared page counts the group
    /// rows); reset when the view changes.
    pub plugin_row: usize,
    /// Which own page is shown while `view == View::PluginPage`
    /// (index into `plugin_api::page_plugins`).
    pub page: usize,
    /// A Left/Right edit in the open window needs ZR held: the D-pad also
    /// taunts, moves menus and the character-select hand, and a plain press
    /// must not change a setting. The runtime sets this in every scene since
    /// 0.5.6 (operator rule; until 0.5.5 only while a fight was live). ZR,
    /// not ZL, because ZL + D-pad Left/Right in Training swaps which fighter
    /// the player controls. Up/Down still move the selection.
    pub edit_hold: bool,
    /// The You line shows the Horizon-OC clock, that is the game-aware fork
    /// answered (0.8.1); the runtime sets it every draw. OC is a focus stop
    /// and L+R+X changes `hoc_oc` only then, so stock Horizon-OC cannot be
    /// given a setting it would ignore.
    pub oc_available: bool,
    /// The You-line mode icon L+R+X toggles (0.9.0); ZR+Left/Right on the You
    /// row moves it. Drawn light blue; not saved.
    pub you_focus: YouIcon,
    previous_buttons: u64,
    latch: CommandLatch,
    /// The plugin page's rows while a press is handled (0.10.7): kept here,
    /// with the window's state, rather than on the present hook's stack.
    page_rows: crate::plugin_api::PageRows,
}

/// The hold that unlocks a native pane edit (character select, window
/// closed): ZL alone (ZR is the in-window edit hold; ZL+ZR together is
/// neither, and since 0.5.3 it is not the window chord either).
const fn native_modifier(buttons: u64) -> bool {
    buttons & ZL != 0 && buttons & ZR == 0
}

/// The hold that unlocks a value edit in the open window while `edit_hold`
/// is on: ZR alone. The window also reads it to mark the selected value as
/// editable (0.6.0).
pub(crate) const fn edit_modifier(buttons: u64) -> bool {
    buttons & ZR != 0 && buttons & ZL == 0
}

/// D-pad Up/Down move no row selection while ZL, ZR, R or L is held (0.10.5).
/// With those held, Up/Down belong to another plugin's chord (TrainingRooms'
/// save and load state, record and play, input display and game speed) or to
/// a trigger hold, and no Deluxe row needs them: a moved selection was what
/// the next ZR + Left/Right then edited. L is in the set for GameCube pads:
/// `nn::hid` reports their triggers as L and R, and TrainingRooms maps the
/// left trigger as its ZL. L + R + Down, the window cycle, is handled before
/// any row move.
const fn selection_held(buttons: u64) -> bool {
    buttons & (ZL | ZR | R | L) != 0
}

/// Whether a window command may open, close or keep the Debug view (0.10.5):
/// only with `debug_view=on` in the INI, and never while A is held (the
/// game's replay Quit, L+R+A+Plus).
pub const fn debug_allowed(debug_view: bool, buttons: u64) -> bool {
    debug_view && buttons & A == 0
}

/// The exported overlay state's `DELUXE_*` flags for `view` (0.10.5): every
/// page but Hidden is a drawn window; Settings, Window Options, the Plugins
/// page and an own page have rows that D-pad Up/Down and ZR + Left/Right act
/// on; Debug is the Debug view.
pub const fn overlay_flags(view: View) -> u32 {
    use deluxe_plugin_abi::{DELUXE_DEBUG_VIEW, DELUXE_ROWS_PAGE, DELUXE_WINDOW_VISIBLE};
    match view {
        View::Hidden => 0,
        View::Settings | View::Window | View::Plugins | View::PluginPage => {
            DELUXE_WINDOW_VISIBLE | DELUXE_ROWS_PAGE
        }
        View::Debug => DELUXE_WINDOW_VISIBLE | DELUXE_DEBUG_VIEW,
        View::Performance => DELUXE_WINDOW_VISIBLE,
    }
}

/// A published state older than this is reported as no window: half a
/// second of system ticks without a draw.
pub const OVERLAY_STALE_TICKS: u64 = crate::capture::TICK_HZ / 2;

/// One draw's state in one word: the flags in the low byte, the system tick
/// of the draw above it (19.2 MHz: 2^56 ticks is more than a century), so a
/// reader never sees one draw's flags with another draw's time.
pub const fn pack_overlay_state(flags: u32, tick: u64) -> u64 {
    (tick << 8) | (flags & 0xff) as u64
}

/// The flags a reader at system tick `now` reports for a published word:
/// none before the first draw, or when the last draw is older than
/// [`OVERLAY_STALE_TICKS`]. A draw published just after `now` was read counts
/// as fresh.
pub const fn exported_overlay_flags(word: u64, now: u64) -> u32 {
    let drawn = word >> 8;
    if drawn == 0 || now.saturating_sub(drawn) > OVERLAY_STALE_TICKS {
        0
    } else {
        (word & 0xff) as u32
    }
}

impl Overlay {
    /// Diagnostic edge for a view-command attempt, sampled before `poll_native`.
    /// Held chords and ordinary gameplay do not emit per-frame records. Bit 0
    /// means a new Down press; bit 1 means a new Plus/Minus press. Zero records
    /// a relevant release/chord completion, not an input action.
    #[cfg(any(target_os = "switch", test))]
    pub(crate) fn command_edge(&self, buttons: u64) -> Option<u8> {
        const COMMAND: u64 = L | R | PLUS_MINUS | DOWN;
        let previous = self.previous_buttons;
        let chord = |value: u64| value & (L | R) == L | R;
        if (buttons ^ previous) & COMMAND == 0
            || !(chord(buttons) || chord(previous))
            || (buttons | previous) & (PLUS_MINUS | DOWN) == 0
        {
            return None;
        }
        let pressed = buttons & !previous;
        Some(u8::from(pressed & DOWN != 0) | (u8::from(pressed & PLUS_MINUS != 0) << 1))
    }

    /// Match the fork: chord cycles views; unmodified D-pad navigates the table.
    /// Edges prevent a held direction from changing a setting every draw call.
    pub fn poll(&mut self, buttons: u64, config: &mut Config) -> bool {
        self.poll_native(buttons, config, NativePads::off())
    }

    /// Same edge as [`Self::poll`]. Native panes do not sample this again.
    /// A Settings view, or a held shoulder/trigger chord, consumes the event first.
    pub fn poll_native(&mut self, buttons: u64, config: &mut Config, native: NativePads) -> bool {
        self.poll_with(buttons, config, native, &crate::plugin_api::REGISTRY)
    }

    /// [`Self::poll_native`] against an explicit plugin registry.
    pub fn poll_with(
        &mut self,
        buttons: u64,
        config: &mut Config,
        native: NativePads,
        plugins: &crate::plugin_api::Registry,
    ) -> bool {
        let pressed = buttons & !self.previous_buttons;
        self.previous_buttons = buttons;
        let shoulders = buttons & (L | R) == L | R;
        // L+R+X with neither trigger held toggles only what is highlighted
        // (0.9.0): the framed mode on You, the profile's Vanilla+ or LLUltra
        // resolution on NetProfile, a plugin option row's second action
        // (0.10.1, `Registry::activate`), and nothing on any other row, page
        // or with the window hidden. A held chord, or X pressed before the
        // shoulders, is not a new edge; neither is a selection that moves onto
        // a row while it is held. Every Settings result is saved; plugin rows
        // never touch `Config`.
        if shoulders && buttons & (ZL | ZR) == 0 && pressed & X != 0 {
            if matches!(self.view, View::Plugins | View::PluginPage) {
                let page = (self.view == View::PluginPage).then_some(self.page);
                let snapshot = plugins.snapshot_ref();
                crate::plugin_api::rows_into(&snapshot, page, &mut self.page_rows);
                let rows = &self.page_rows;
                self.plugin_row =
                    crate::plugin_api::move_selection(&snapshot, rows, self.plugin_row, 0);
                if let Some((plugin, option)) = rows.get(self.plugin_row).and_then(|row| row.option_of()) {
                    plugins.activate(plugin, option);
                }
                return false;
            }
            let row = (self.view == View::Settings && self.menu.open).then_some(self.menu.selected);
            match row {
                // An OC focus without the clock is shown, and acts, as Stealth.
                Some(crate::menu::ROW_YOU) => match self.you_focus.shown(self.oc_available) {
                    YouIcon::Stealth => config.stealth = !config.stealth,
                    YouIcon::Streamer => config.streamer = !config.streamer,
                    YouIcon::Oc => config.hoc_oc = config.hoc_oc.toggled(),
                },
                // A manual console LLUltra selection cycles its saved
                // resolution forward in place (576 → 720 → 1080 → 576) and
                // leaves the mode, Auto and Vanilla+ unchanged. Every other
                // selection, including Auto and emulator LLUltra, flips
                // Vanilla+.
                Some(crate::menu::ROW_NET_PROFILE) => {
                    let cycle_ultra = !config.auto_profile
                        && config.render_mode == crate::config::RenderMode::LessLagUltra
                        && config.platform == crate::config::Platform::Console;
                    if cycle_ultra {
                        config.ultra_resolution = config.ultra_resolution.cycle(1);
                    } else {
                        config.vanilla_plus = !config.vanilla_plus;
                    }
                }
                _ => return false,
            }
            return true;
        }
        // Settings and Window (0.6.0) are the two pages with a row selection.
        let in_menu = matches!(self.view, View::Settings | View::Window);
        if !in_menu && shoulders {
            if pressed & LEFT != 0 {
                crate::peer_transport::cycle_peer(-1);
                return false;
            }
            if pressed & RIGHT != 0 {
                crate::peer_transport::cycle_peer(1);
                return false;
            }
        }
        let chord = shoulders;
        // `debug_view=off` (the default since 0.10.5) keeps the Debug view
        // closed; one left open by a setting that changed since is closed.
        if self.view == View::Debug && !config.debug_view {
            (self.view, self.page) = (View::Hidden, 0);
            self.plugin_row = 0;
            self.menu.open = false;
        }
        let command = self.latch.sample(buttons);
        if let Some(command) = command {
            let previous = (self.view, self.page);
            let snapshot = plugins.snapshot_ref();
            let own = own_page_ids(&snapshot);
            // L+R+Minus is also TrainingRooms' menu shortcut and L+R+Plus the
            // game's pause; L+R+A+Plus is the game's replay Quit (0.10.5).
            let debug = debug_allowed(config.debug_view, buttons);
            (self.view, self.page) = match command {
                Command::Cycle { debug_modifier } => next_view(
                    self.view,
                    self.page,
                    debug_modifier && debug,
                    crate::plugin_api::has_shared_rows(&snapshot),
                    &own_pages_hidden(config, &own),
                    config.hide_pages,
                ),
                Command::Debug if !debug => return false,
                Command::Debug if self.view == View::Debug => (View::Hidden, 0),
                Command::Debug => (View::Debug, self.page),
            };
            if (self.view, self.page) != previous {
                self.plugin_row = 0;
            }
            self.menu.open = matches!(self.view, View::Settings | View::Window);
            if self.menu.open {
                let gate = self.row_gate(own.len());
                if !crate::menu::row_visible(self.menu.selected, gate) {
                    self.menu.step(1, gate);
                }
            }
            return false;
        }
        if matches!(self.view, View::Plugins | View::PluginPage) {
            // Plugin rows never touch `Config`; the plugin owns the change.
            // Group and header rows never hold the selection.
            let page = (self.view == View::PluginPage).then_some(self.page);
            let snapshot = plugins.snapshot_ref();
            crate::plugin_api::rows_into(&snapshot, page, &mut self.page_rows);
            let rows = &self.page_rows;
            let direction: i8 = if selection_held(buttons) {
                0
            } else if pressed & UP != 0 {
                -1
            } else if pressed & DOWN != 0 {
                1
            } else {
                0
            };
            self.plugin_row =
                crate::plugin_api::move_selection(&snapshot, rows, self.plugin_row, direction);
            if direction == 0
                && pressed & (UP | DOWN) == 0
                && !chord
                && pressed & (LEFT | RIGHT) != 0
                && (!self.edit_hold || edit_modifier(buttons))
            {
                if let Some((plugin, option)) = rows.get(self.plugin_row).and_then(|row| row.option_of()) {
                    plugins.step(plugin, option, if pressed & LEFT != 0 { -1 } else { 1 });
                }
            }
            return false;
        }
        if !in_menu {
            // Native pane edits need ZL held: the D-pad also moves the
            // character-select hand, and plain presses rewrote the profile and
            // the buffer on the console (23 unintended saves on 2026-10-14).
            let native_modifier = native_modifier(buttons);
            if native.allow && !chord && !config.streamer && native_modifier {
                let latency_dir = if pressed & LEFT != 0 {
                    -1
                } else if pressed & RIGHT != 0 {
                    1
                } else {
                    0
                };
                let profile_dir = if pressed & DOWN != 0 {
                    -1
                } else if pressed & UP != 0 {
                    1
                } else {
                    0
                };
                // A live pane that has not run since the last draw must not eat
                // the edge. A press with no pane at all is consumed.
                if !native.fresh
                    && native.surface != crate::menu::NativeSurface::None
                    && (latency_dir != 0 || profile_dir != 0)
                {
                    self.previous_buttons &= !(LEFT | RIGHT | DOWN | UP);
                    return false;
                }
                if !native.fresh {
                    return false;
                }
                return crate::menu::apply_native_edges(
                    config,
                    native.surface,
                    latency_dir,
                    profile_dir,
                );
            }
            return false;
        }
        let action = if pressed & (UP | DOWN) != 0 {
            if selection_held(buttons) {
                return false;
            }
            if pressed & UP != 0 {
                Action::Up
            } else {
                Action::Down
            }
        } else if pressed & (LEFT | RIGHT) != 0 {
            // Mid-game a value edit needs ZR held (see `edit_hold`).
            if self.edit_hold && !edit_modifier(buttons) {
                return false;
            }
            // The You row has no value: Left/Right move the mode focus (0.9.0).
            if self.view == View::Settings && self.menu.selected == crate::menu::ROW_YOU {
                let direction = if pressed & LEFT != 0 { -1 } else { 1 };
                self.you_focus = self
                    .you_focus
                    .shown(self.oc_available)
                    .step(direction, self.oc_available);
                return false;
            }
            if pressed & LEFT != 0 {
                Action::Left
            } else {
                Action::Right
            }
        } else {
            return false;
        };
        let snapshot = plugins.snapshot_ref();
        let own = if self.view == View::Window {
            own_page_ids(&snapshot)
        } else {
            OwnPages::new()
        };
        let gate = self.row_gate(own.len());
        self.menu.handle_rows(action, config, gate, &own)
    }

    /// The row gate of the page with the selection: the Settings rows (the
    /// `Opp` line while a station is mapped) or the Window page's rows, with
    /// one row per own page.
    fn row_gate(&self, own_pages: usize) -> crate::menu::RowGate {
        let window = self.view == View::Window;
        crate::menu::row_gate(
            crate::peer_transport::opponent_connected(),
            window,
            if window { own_pages } else { 0 },
        )
    }
}

pub const FRAME_HISTORY: usize = 180;
pub struct FrameTimes {
    pub values: [f32; FRAME_HISTORY],
    pub count: usize,
    pub next: usize,
}

impl Default for FrameTimes {
    fn default() -> Self {
        Self {
            values: [0.0; FRAME_HISTORY],
            count: 0,
            next: 0,
        }
    }
}
impl FrameTimes {
    pub fn push(&mut self, milliseconds: f32) {
        if !milliseconds.is_finite() || milliseconds <= 0.0 {
            return;
        }
        self.values[self.next] = milliseconds;
        self.next = (self.next + 1) % FRAME_HISTORY;
        self.count = (self.count + 1).min(FRAME_HISTORY);
    }
    pub fn average(&self) -> Option<f32> {
        (self.count > 0).then(|| self.values[..self.count].iter().sum::<f32>() / self.count as f32)
    }
    pub fn plot_offset(&self) -> usize {
        if self.count == FRAME_HISTORY {
            self.next
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn view_cycle_consumes_toggle_down_and_edits_only_in_settings() {
        let _gate = crate::peer_transport::global_gate();
        crate::peer_transport::clear_session();
        let mut ui = Overlay::default();
        let mut config = Config::default();
        ui.poll(RIGHT, &mut config);
        assert_eq!(config, Config::default());
        ui.poll(L | R | DOWN, &mut config);
        assert_eq!(
            (ui.view, ui.menu.selected),
            (View::Settings, crate::menu::ROW_YOU)
        );
        ui.poll(0, &mut config);
        // You has no value: Right moves the mode focus and saves nothing.
        assert!(!ui.poll(RIGHT, &mut config));
        assert_eq!(ui.you_focus, YouIcon::Streamer);
        assert_eq!(config, Config::default());
        ui.poll(DOWN, &mut config);
        assert_eq!(ui.menu.selected, crate::menu::ROW_NET_LATENCY);
        ui.poll(0, &mut config);
        assert!(ui.poll(RIGHT, &mut config));
        assert_eq!(config.input_buffer, 0);
        assert!(!ui.poll(RIGHT, &mut config));
        ui.poll(0, &mut config);
        ui.poll(DOWN, &mut config);
        ui.poll(0, &mut config);
        ui.poll(DOWN, &mut config);
        ui.poll(0, &mut config);
        assert_eq!(ui.menu.selected, crate::menu::ROW_YOU);
        // L+R+X toggles the focused mode (Streamer) once per press.
        assert!(ui.poll(L | R | X, &mut config));
        assert!(config.streamer);
        assert!(!ui.poll(L | R | X, &mut config));
        ui.poll(L | R | DOWN, &mut config);
        assert_eq!(ui.view, View::Performance);
        assert!(!ui.poll(RIGHT, &mut config));
        // 0.6.0: the Window page follows Performance; its rows edit the
        // window's own configuration, and the selection starts on PluginsPage.
        ui.poll(L | R | DOWN, &mut config);
        assert_eq!(
            (ui.view, ui.menu.selected),
            (View::Window, crate::menu::ROW_PAGE_PLUGINS)
        );
        ui.poll(0, &mut config);
        assert!(ui.poll(RIGHT, &mut config));
        assert!(config.hide_pages.plugins);
        assert!(!ui.poll(RIGHT, &mut config));
        ui.poll(0, &mut config);
        assert!(ui.poll(LEFT, &mut config));
        assert_eq!(config.hide_pages, HiddenPages::NONE);
        ui.poll(0, &mut config);
        // No own page is registered: PerfPage, PerfView, then Hints.
        for _ in 0..3 {
            ui.poll(DOWN, &mut config);
            ui.poll(0, &mut config);
        }
        assert_eq!(ui.menu.selected, crate::menu::ROW_HINTS);
        assert!(ui.poll(RIGHT, &mut config));
        assert!(!config.hints);
        ui.poll(0, &mut config);
        assert!(ui.poll(RIGHT, &mut config));
        assert!(config.hints);
        // Settings rows are never reached from the Window page.
        ui.poll(0, &mut config);
        ui.poll(DOWN, &mut config);
        assert_eq!(ui.menu.selected, crate::menu::ROW_LOGGING);
        ui.poll(0, &mut config);
        assert!(ui.poll(RIGHT, &mut config));
        assert!(!config.logging);
        ui.poll(0, &mut config);
        ui.poll(DOWN, &mut config);
        assert_eq!(ui.menu.selected, crate::menu::ROW_PAGE_PLUGINS);
        ui.poll(0, &mut config);
        ui.poll(L | R | DOWN, &mut config);
        assert_eq!(ui.view, View::Hidden);
        assert!(!ui.menu.open);
        assert_eq!(config.input_buffer, 0);
        // The You-row L+R+X toggled the focused Streamer, not Stealth.
        assert!(config.streamer);
        assert_eq!(config.stealth, Config::default().stealth);
    }
    #[test]
    fn both_shortcuts_and_debug_modifier_preserve_settings() {
        let _gate = crate::peer_transport::global_gate();
        let mut ui = Overlay::default();
        // The Debug view needs `debug_view=on` (0.10.5).
        let on = Config {
            debug_view: true,
            ..Config::default()
        };
        let mut config = on;
        // ZL+ZR is not a window chord any more (0.5.3).
        ui.poll(ZL | ZR | DOWN, &mut config);
        assert_eq!(ui.view, View::Hidden);
        ui.poll(0, &mut config);
        ui.poll(ZL | ZR | DOWN | PLUS_MINUS, &mut config);
        assert_eq!(ui.view, View::Hidden);
        ui.poll(0, &mut config);
        ui.poll(L | R | DOWN, &mut config);
        ui.poll(0, &mut config);
        ui.poll(L | R | DOWN | PLUS_MINUS, &mut config);
        assert_eq!(ui.view, View::Debug);
        assert_eq!(config, on);
    }

    #[test]
    fn individual_debug_modifiers_work_with_down_release_and_held_shoulders() {
        let _gate = crate::peer_transport::global_gate();
        crate::peer_transport::clear_session();
        // The Debug view needs `debug_view=on` (0.10.5).
        let on = Config {
            debug_view: true,
            ..Config::default()
        };
        for modifier in [1 << 10, 1 << 11] {
            let mut ui = Overlay::default();
            let mut config = on;
            ui.poll(ZL | ZR | modifier, &mut config);
            assert_eq!(ui.view, View::Hidden, "triggers never open Debug");
            ui.poll(0, &mut config);
        }
        for chord in [L | R] {
            for modifier in [1 << 10, 1 << 11] {
                let mut ui = Overlay::default();
                let mut config = on;
                ui.poll(chord | DOWN, &mut config);
                assert_eq!(ui.view, View::Settings);
                ui.poll(chord, &mut config);
                // Chord + Plus/Minus is itself the Debug command now; adding
                // Down while the modifier stays held keeps Debug open.
                ui.poll(chord | modifier, &mut config);
                assert_eq!(ui.view, View::Debug);
                assert_eq!(ui.command_edge(chord | modifier | DOWN), Some(1));
                ui.poll(chord | modifier | DOWN, &mut config);
                assert_eq!(ui.view, View::Debug);
                for _ in 0..10 {
                    assert_eq!(ui.command_edge(chord | modifier | DOWN), None);
                    ui.poll(chord | modifier | DOWN, &mut config);
                    assert_eq!(ui.view, View::Debug);
                }
                // Releasing Down, then the modifier, then pressing it again hides Debug.
                ui.poll(chord | modifier, &mut config);
                assert_eq!(ui.view, View::Debug);
                ui.poll(chord, &mut config);
                ui.poll(chord | modifier, &mut config);
                assert_eq!(ui.view, View::Hidden);
                assert_eq!(config, on);
            }
        }
    }

    #[test]
    fn command_trace_distinguishes_late_modifier_without_changing_input() {
        let _gate = crate::peer_transport::global_gate();
        crate::peer_transport::clear_session();
        let mut ui = Overlay::default();
        let mut config = Config::default();
        assert_eq!(ui.command_edge(UP), None);
        assert_eq!(ui.command_edge(L | R), None);
        ui.poll(L | R | DOWN, &mut config);
        ui.poll(L | R, &mut config);
        assert_eq!(ui.view, View::Settings);
        assert_eq!(ui.command_edge(L | R | DOWN), Some(1));
        ui.poll(L | R | DOWN, &mut config);
        assert_eq!(ui.view, View::Performance);
        let late_minus = L | R | DOWN | (1 << 11);
        assert_eq!(ui.command_edge(late_minus), Some(2));
        ui.poll(late_minus, &mut config);
        assert_eq!(ui.view, View::Performance);
        assert_eq!(ui.command_edge(late_minus), None);
        assert_eq!(ui.command_edge(0), Some(0));
        ui.poll(0, &mut config);
        assert_eq!(ui.command_edge(UP), None);
        assert_eq!(config, Config::default());
    }
    #[test]
    fn window_commands_fire_on_completion_in_any_press_order_and_once_per_hold() {
        let _gate = crate::peer_transport::global_gate();
        crate::peer_transport::clear_session();
        let mut ui = Overlay::default();
        // The direct Debug toggle below needs `debug_view=on` (0.10.5).
        let on = Config {
            debug_view: true,
            ..Config::default()
        };
        let mut config = on;
        // Hardware order: Down lands first, the bumpers a frame later.
        ui.poll(DOWN, &mut config);
        assert_eq!(ui.view, View::Hidden);
        ui.poll(L | DOWN, &mut config);
        assert_eq!(ui.view, View::Hidden);
        ui.poll(L | R | DOWN, &mut config);
        assert_eq!(ui.view, View::Settings);
        // Holding everything does not repeat.
        for _ in 0..5 {
            ui.poll(L | R | DOWN, &mut config);
            assert_eq!(ui.view, View::Settings);
        }
        // Releasing only Down re-arms the command; the bumpers may stay held.
        ui.poll(L | R, &mut config);
        ui.poll(L | R | DOWN, &mut config);
        assert_eq!(ui.view, View::Performance);
        // Releasing a bumper re-arms it too.
        ui.poll(R | DOWN, &mut config);
        ui.poll(L | R | DOWN, &mut config);
        assert_eq!(ui.view, View::Window);
        ui.poll(L | DOWN, &mut config);
        ui.poll(L | R | DOWN, &mut config);
        assert_eq!(ui.view, View::Hidden);
        ui.poll(0, &mut config);
        // Direct Debug toggle: chord + Minus, no Down, from any view.
        ui.poll(L | R | (1 << 11), &mut config);
        assert_eq!(ui.view, View::Debug);
        ui.poll(L | R | (1 << 11), &mut config);
        assert_eq!(ui.view, View::Debug);
        ui.poll(L | R, &mut config);
        ui.poll(L | R | (1 << 11), &mut config);
        assert_eq!(ui.view, View::Hidden);
        ui.poll(0, &mut config);
        // Triggers do nothing, in either order.
        ui.poll(ZL | ZR, &mut config);
        ui.poll(ZL | ZR | DOWN, &mut config);
        assert_eq!(ui.view, View::Hidden);
        ui.poll(0, &mut config);
        ui.poll(DOWN, &mut config);
        ui.poll(ZL | ZR | DOWN, &mut config);
        assert_eq!(ui.view, View::Hidden);
        assert_eq!(config, on);
        let mut latch = CommandLatch::default();
        assert_eq!(latch.sample(L | R), None);
        assert_eq!(
            latch.sample(L | R | DOWN | (1 << 10)),
            Some(Command::Cycle {
                debug_modifier: true
            })
        );
        assert_eq!(latch.sample(L | R | DOWN | (1 << 10)), None);
        assert_eq!(latch.sample(L | R | (1 << 10)), None);
        assert_eq!(latch.sample(L | R), None);
        assert_eq!(latch.sample(L | R | (1 << 10)), Some(Command::Debug));
    }

    #[test]
    fn plugins_view_enters_the_cycle_only_after_a_registration() {
        let none = HiddenPages::NONE;
        for debug in [false, true] {
            assert_eq!(
                next_view(View::Hidden, 0, debug, false, &[], none),
                (View::Settings, 0)
            );
            assert_eq!(
                next_view(View::Hidden, 0, debug, true, &[false, false], none),
                (View::Settings, 0)
            );
            // 0.6.0: Performance → Window → Hidden, modifier or not.
            assert_eq!(
                next_view(View::Performance, 0, debug, true, &[false, false], none),
                (View::Window, 0)
            );
            assert_eq!(
                next_view(View::Window, 0, debug, true, &[false, false], none),
                if debug {
                    (View::Debug, 0)
                } else {
                    (View::Hidden, 0)
                }
            );
        }
        assert_eq!(
            next_view(View::Debug, 1, false, true, &[false, false], none),
            (View::Performance, 0)
        );
        assert_eq!(
            next_view(View::Debug, 1, true, true, &[false, false], none),
            (View::Debug, 1)
        );
        assert_eq!(
            next_view(View::Settings, 0, false, false, &[], none),
            (View::Performance, 0)
        );
        assert_eq!(
            next_view(View::Settings, 0, false, true, &[], none),
            (View::Plugins, 0)
        );
        assert_eq!(
            next_view(View::Settings, 0, true, true, &[], none),
            (View::Debug, 0)
        );
        // Own pages follow the shared page, or Settings when nothing is shared.
        assert_eq!(
            next_view(View::Settings, 0, false, false, &[false, false], none),
            (View::PluginPage, 0)
        );
        assert_eq!(
            next_view(View::Plugins, 0, false, true, &[false, false], none),
            (View::PluginPage, 0)
        );
        assert_eq!(
            next_view(View::PluginPage, 0, false, true, &[false, false], none),
            (View::PluginPage, 1)
        );
        assert_eq!(
            next_view(View::PluginPage, 1, false, true, &[false, false], none),
            (View::Performance, 0)
        );
        assert_eq!(
            next_view(View::Plugins, 0, false, true, &[], none),
            (View::Performance, 0)
        );
        assert_eq!(
            next_view(View::PluginPage, 1, true, true, &[false, false], none),
            (View::Debug, 1)
        );
        assert_eq!(
            next_view(View::Plugins, 0, true, true, &[], none),
            (View::Debug, 0)
        );
        assert_eq!(View::Plugins as u8, 4);
        assert_eq!(View::PluginPage as u8, 5);
        assert_eq!(View::Window as u8, 6);
        assert_eq!(View::Debug as u8, 3);
    }

    #[test]
    fn hide_pages_drops_the_shared_page_and_performance_from_the_walk() {
        let both = HiddenPages {
            plugins: true,
            own_pages: false,
            performance: true,
        };
        // Settings → own page → Window → Hidden, even with shared rows
        // registered (0.6.0: the Window page stays so the toggles are
        // reachable).
        assert_eq!(
            next_view(View::Hidden, 0, false, true, &[false], both),
            (View::Settings, 0)
        );
        assert_eq!(
            next_view(View::Settings, 0, false, true, &[false], both),
            (View::PluginPage, 0)
        );
        assert_eq!(
            next_view(View::PluginPage, 0, false, true, &[false], both),
            (View::Window, 0)
        );
        assert_eq!(
            next_view(View::Window, 0, false, true, &[false], both),
            (View::Hidden, 0)
        );
        // Without an own page Settings goes to Window at once; Debug too.
        assert_eq!(
            next_view(View::Settings, 0, false, true, &[], both),
            (View::Window, 0)
        );
        assert_eq!(
            next_view(View::Debug, 0, false, true, &[], both),
            (View::Window, 0)
        );
        // Debug stays reachable from Settings and an own page.
        assert_eq!(
            next_view(View::Settings, 0, true, true, &[false], both),
            (View::Debug, 0)
        );
        assert_eq!(
            next_view(View::PluginPage, 0, true, true, &[false], both),
            (View::Debug, 0)
        );
        // Each flag alone.
        let plugins = HiddenPages {
            plugins: true,
            ..HiddenPages::NONE
        };
        assert_eq!(
            next_view(View::Settings, 0, false, true, &[], plugins),
            (View::Performance, 0)
        );
        assert_eq!(
            next_view(View::Settings, 0, false, true, &[false, false], plugins),
            (View::PluginPage, 0)
        );
        let own = HiddenPages {
            own_pages: true,
            ..HiddenPages::NONE
        };
        assert_eq!(
            next_view(View::Settings, 0, false, false, &[true, true], own),
            (View::Performance, 0)
        );
        assert_eq!(
            next_view(View::Plugins, 0, false, true, &[true, true], own),
            (View::Performance, 0)
        );
        let everything = HiddenPages {
            plugins: true,
            own_pages: true,
            performance: true,
        };
        assert_eq!(
            next_view(View::Settings, 0, false, true, &[true, true], everything),
            (View::Window, 0),
            "Settings and Window stay; everything else is skipped"
        );
        let performance = HiddenPages {
            performance: true,
            ..HiddenPages::NONE
        };
        assert_eq!(
            next_view(View::Settings, 0, false, true, &[], performance),
            (View::Plugins, 0)
        );
        assert_eq!(
            next_view(View::Plugins, 0, false, true, &[], performance),
            (View::Window, 0)
        );
        // A stale Performance view still moves on to Window.
        assert_eq!(
            next_view(View::Performance, 0, false, true, &[], both),
            (View::Window, 0)
        );

        // Through the overlay: the INI value drives the walk.
        let _gate = crate::peer_transport::global_gate();
        crate::peer_transport::clear_session();
        let registry = crate::plugin_api::Registry::new();
        let mut ui = Overlay::default();
        let mut config = Config {
            hide_pages: both,
            ..Config::default()
        };
        let none = crate::menu::NativePads::off();
        ui.poll_with(L | R | DOWN, &mut config, none, &registry);
        assert_eq!(ui.view, View::Settings);
        ui.poll_with(L | R, &mut config, none, &registry);
        ui.poll_with(L | R | DOWN, &mut config, none, &registry);
        assert_eq!(ui.view, View::Window, "no Performance page");
        ui.poll_with(L | R, &mut config, none, &registry);
        ui.poll_with(L | R | DOWN, &mut config, none, &registry);
        assert_eq!(ui.view, View::Hidden);
        assert_eq!(config.hide_pages, both, "the chord never edits the key");
    }

    #[test]
    fn each_own_page_leaves_the_walk_on_its_own() {
        let none = HiddenPages::NONE;
        // The first own page hidden: Settings goes to the second.
        assert_eq!(
            next_view(View::Settings, 0, false, false, &[true, false], none),
            (View::PluginPage, 1)
        );
        assert_eq!(
            next_view(View::Plugins, 0, false, true, &[true, false], none),
            (View::PluginPage, 1)
        );
        // A hidden page between two shown ones is stepped over.
        assert_eq!(
            next_view(
                View::PluginPage,
                0,
                false,
                false,
                &[false, true, false],
                none
            ),
            (View::PluginPage, 2)
        );
        assert_eq!(
            next_view(
                View::PluginPage,
                0,
                false,
                false,
                &[false, true, true],
                none
            ),
            (View::Performance, 0)
        );
        assert_eq!(
            next_view(View::Settings, 0, false, false, &[true, true], none),
            (View::Performance, 0)
        );
        // Debug keeps the page it came from.
        assert_eq!(
            next_view(
                View::PluginPage,
                2,
                true,
                false,
                &[false, true, false],
                none
            ),
            (View::Debug, 2)
        );
    }

    #[test]
    fn a_window_row_shows_one_own_page_and_the_walk_then_visits_only_it() {
        use crate::plugin_api::testing::{descriptor, fake_current, fake_request};
        let _gate = crate::peer_transport::global_gate();
        crate::peer_transport::clear_session();
        let registry = crate::plugin_api::Registry::new();
        for (id, label, fake) in [
            ("fx_control", "FX Control", &OWN_FX),
            ("ssbu_cpu_pilot", "CPU Pilot", &OWN_PILOT),
        ] {
            let mut holder = descriptor(
                id,
                label,
                &[("p1", "P1", &["Player", "CPU"])],
                fake as *const crate::plugin_api::testing::FakePlugin as *mut core::ffi::c_void,
                Some(fake_current),
                Some(fake_request),
            );
            holder.desc.flags = deluxe_plugin_abi::PLUGIN_FLAG_OWN_PAGE;
            assert!(unsafe { registry.register_raw(&holder.desc) } >= 0, "{id}");
        }
        // The card's file before 0.10.0: everything but Settings and Window hidden.
        let mut config =
            crate::config::parse("version=1\nhide_pages=plugins,own_pages,performance\n").unwrap();
        let pads = crate::menu::NativePads::off();
        let poll = |ui: &mut Overlay, buttons: u64, config: &mut Config| {
            let changed = ui.poll_with(buttons, config, pads, &registry);
            ui.poll_with(0, config, pads, &registry);
            changed
        };
        let mut ui = Overlay::default();
        poll(&mut ui, L | R | DOWN, &mut config);
        poll(&mut ui, L | R | DOWN, &mut config);
        assert_eq!(ui.view, View::Window, "every own page hidden");
        // PluginsPage, then FX Control, then CPU Pilot.
        poll(&mut ui, DOWN, &mut config);
        assert_eq!(
            (ui.menu.selected, ui.menu.own_row),
            (crate::menu::ROW_PAGE_OWN, 0)
        );
        poll(&mut ui, DOWN, &mut config);
        assert_eq!(
            (ui.menu.selected, ui.menu.own_row),
            (crate::menu::ROW_PAGE_OWN, 1)
        );
        assert!(poll(&mut ui, RIGHT, &mut config));
        assert!(!config.own_page_hidden("ssbu_cpu_pilot"));
        assert!(config.own_page_hidden("fx_control"));
        assert_eq!(config.hide_pages.key(), "plugins,performance");
        // Hidden → Settings → CPU Pilot → Window → Hidden.
        poll(&mut ui, L | R | DOWN, &mut config);
        assert_eq!(ui.view, View::Hidden);
        poll(&mut ui, L | R | DOWN, &mut config);
        poll(&mut ui, L | R | DOWN, &mut config);
        assert_eq!((ui.view, ui.page), (View::PluginPage, 1));
        poll(&mut ui, L | R | DOWN, &mut config);
        assert_eq!(ui.view, View::Window);
        // Settings has no own-page rows: its walk is unchanged.
        poll(&mut ui, L | R | DOWN, &mut config);
        poll(&mut ui, L | R | DOWN, &mut config);
        assert_eq!(ui.view, View::Settings);
        assert!(!crate::menu::row_visible(
            crate::menu::ROW_PAGE_OWN,
            ui.row_gate(2)
        ));
    }

    static OWN_FX: crate::plugin_api::testing::FakePlugin =
        crate::plugin_api::testing::FakePlugin::new(
            [0, 0, 0, 0],
            deluxe_plugin_abi::REQUEST_APPLIED,
        );
    static OWN_PILOT: crate::plugin_api::testing::FakePlugin =
        crate::plugin_api::testing::FakePlugin::new(
            [0, 0, 0, 0],
            deluxe_plugin_abi::REQUEST_APPLIED,
        );

    static PLUGIN_STATE: crate::plugin_api::testing::FakePlugin =
        crate::plugin_api::testing::FakePlugin::new(
            [0, 1, 0, 0],
            deluxe_plugin_abi::REQUEST_APPLIED,
        );

    #[test]
    fn edit_hold_needs_zr_for_value_changes_but_not_for_navigation() {
        let _gate = crate::peer_transport::global_gate();
        crate::peer_transport::clear_session();
        let registry = crate::plugin_api::Registry::new();
        let mut ui = Overlay::default();
        let mut config = Config::default();
        let none = crate::menu::NativePads::off();
        ui.edit_hold = true;
        // Settings: a plain Right is ignored, ZR+Right edits, Down still moves.
        ui.poll_with(L | R | DOWN, &mut config, none, &registry);
        ui.poll_with(0, &mut config, none, &registry);
        assert_eq!(ui.view, View::Settings);
        assert_eq!(ui.menu.selected, crate::menu::ROW_YOU);
        ui.poll_with(DOWN, &mut config, none, &registry);
        ui.poll_with(0, &mut config, none, &registry);
        assert_eq!(ui.menu.selected, crate::menu::ROW_NET_LATENCY);
        assert!(!ui.poll_with(RIGHT, &mut config, none, &registry));
        assert_eq!(config, Config::default());
        ui.poll_with(0, &mut config, none, &registry);
        // ZL is the Training fighter-swap modifier, never the edit hold.
        assert!(!ui.poll_with(ZL | RIGHT, &mut config, none, &registry));
        assert_eq!(config, Config::default());
        ui.poll_with(0, &mut config, none, &registry);
        assert!(ui.poll_with(ZR | RIGHT, &mut config, none, &registry));
        assert_eq!(config.input_buffer, 0);
        ui.poll_with(ZR, &mut config, none, &registry);
        // ZL+ZR is not the edit hold (and no longer a window chord).
        assert!(!ui.poll_with(ZL | ZR | RIGHT, &mut config, none, &registry));
        ui.poll_with(0, &mut config, none, &registry);
        let before = ui.menu.selected;
        ui.poll_with(DOWN, &mut config, none, &registry);
        assert_ne!(ui.menu.selected, before, "navigation never needs the hold");
        ui.poll_with(0, &mut config, none, &registry);
        // Without the hold flag (menus) a plain Right edits as before.
        ui.edit_hold = false;
        ui.poll_with(UP, &mut config, none, &registry);
        ui.poll_with(0, &mut config, none, &registry);
        assert!(ui.poll_with(RIGHT, &mut config, none, &registry));
        ui.poll_with(0, &mut config, none, &registry);

        // Plugin page: the same rule.
        ui.edit_hold = true;
        let buffer = config.input_buffer;
        assert_eq!(
            crate::plugin_api::testing::register_fake(
                &registry,
                "held",
                "Held",
                &[("enabled", "Enabled", &["Off", "On"])],
                &HOLD_STATE,
            ),
            0
        );
        ui.poll_with(L | R | DOWN, &mut config, none, &registry);
        ui.poll_with(0, &mut config, none, &registry);
        assert_eq!(ui.view, View::Plugins);
        ui.poll_with(RIGHT, &mut config, none, &registry);
        assert_eq!(registry.take_last_step(), None, "plain Right ignored");
        ui.poll_with(0, &mut config, none, &registry);
        ui.poll_with(ZL | RIGHT, &mut config, none, &registry);
        assert_eq!(registry.take_last_step(), None, "ZL is not the hold");
        ui.poll_with(0, &mut config, none, &registry);
        ui.poll_with(ZR | RIGHT, &mut config, none, &registry);
        let step = registry.take_last_step().unwrap();
        assert_eq!((step.option, step.requested), (0, 1));
        assert_eq!(
            config.input_buffer, buffer,
            "plugin edits never touch Config"
        );
    }

    static HOLD_STATE: crate::plugin_api::testing::FakePlugin =
        crate::plugin_api::testing::FakePlugin::new(
            [0, 0, 0, 0],
            deluxe_plugin_abi::REQUEST_APPLIED,
        );

    static LRX_STATE: crate::plugin_api::testing::FakePlugin =
        crate::plugin_api::testing::FakePlugin::new(
            [2, 1, 0, 0],
            deluxe_plugin_abi::REQUEST_APPLIED,
        );

    #[test]
    fn lrx_on_a_plugin_row_asks_once_per_press_for_its_current_choice() {
        let _gate = crate::peer_transport::global_gate();
        crate::peer_transport::clear_session();
        let registry = crate::plugin_api::Registry::new();
        let mut ui = Overlay::default();
        let mut config = Config::default();
        let none = crate::menu::NativePads::off();
        assert_eq!(
            crate::plugin_api::testing::register_fake(
                &registry,
                "pilot",
                "Pilot",
                &[
                    ("p1", "P1", &["Player", "CPU (L1)", "CPU (L2)"]),
                    ("auto", "Auto", &["Off", "On"]),
                ],
                &LRX_STATE,
            ),
            0
        );
        let requests = || LRX_STATE.requests.lock().unwrap().clone();
        // Window hidden: nothing.
        assert!(!ui.poll_with(L | R | X, &mut config, none, &registry));
        ui.poll_with(0, &mut config, none, &registry);
        assert!(requests().is_empty());
        for _ in 0..2 {
            ui.poll_with(L | R | DOWN, &mut config, none, &registry);
            ui.poll_with(0, &mut config, none, &registry);
        }
        assert_eq!(ui.view, View::Plugins);
        // The selected P1 row: its current choice, once while held.
        assert!(!ui.poll_with(L | R | X, &mut config, none, &registry));
        ui.poll_with(L | R | X, &mut config, none, &registry);
        assert_eq!(requests(), [(0, 2)]);
        ui.poll_with(0, &mut config, none, &registry);
        // A trigger held is not the chord.
        ui.poll_with(ZL | L | R | X, &mut config, none, &registry);
        ui.poll_with(0, &mut config, none, &registry);
        ui.poll_with(ZR | L | R | X, &mut config, none, &registry);
        ui.poll_with(0, &mut config, none, &registry);
        assert_eq!(requests().len(), 1);
        // The next row: its own current choice.
        ui.poll_with(DOWN, &mut config, none, &registry);
        ui.poll_with(0, &mut config, none, &registry);
        ui.poll_with(L | R | X, &mut config, none, &registry);
        assert_eq!(requests(), [(0, 2), (1, 1)]);
        assert_eq!(config, Config::default(), "plugin rows never touch Config");
    }

    #[test]
    fn plugins_page_navigates_rows_and_requests_without_touching_config() {
        let _gate = crate::peer_transport::global_gate();
        crate::peer_transport::clear_session();
        let registry = crate::plugin_api::Registry::new();
        let mut ui = Overlay::default();
        let mut config = Config::default();
        let css = crate::menu::NativePads {
            allow: true,
            surface: crate::menu::NativeSurface::Css,
            fresh: true,
        };
        // No plugin: the chord skips straight to Performance, then Window.
        ui.poll_with(L | R | DOWN, &mut config, css, &registry);
        ui.poll_with(L | R, &mut config, css, &registry);
        ui.poll_with(L | R | DOWN, &mut config, css, &registry);
        assert_eq!(ui.view, View::Performance);
        ui.poll_with(L | R, &mut config, css, &registry);
        ui.poll_with(L | R | DOWN, &mut config, css, &registry);
        assert_eq!(ui.view, View::Window);
        ui.poll_with(L | R, &mut config, css, &registry);
        ui.poll_with(L | R | DOWN, &mut config, css, &registry);
        assert_eq!(ui.view, View::Hidden);
        ui.poll_with(0, &mut config, css, &registry);

        assert_eq!(
            crate::plugin_api::testing::register_fake(
                &registry,
                "demo",
                "Demo",
                &[
                    ("enabled", "Enabled", &["Off", "On"]),
                    ("mode", "Mode", &["A", "B", "C"]),
                    ("status", "Status", &["Ready"]),
                ],
                &PLUGIN_STATE,
            ),
            0
        );
        ui.poll_with(L | R | DOWN, &mut config, css, &registry);
        assert_eq!(ui.view, View::Settings);
        ui.poll_with(L | R, &mut config, css, &registry);
        ui.poll_with(L | R | DOWN, &mut config, css, &registry);
        assert_eq!(ui.view, View::Plugins);
        assert!(!ui.menu.open);
        ui.poll_with(0, &mut config, css, &registry);
        // Row 0 of the shared page is the "Demo" group row: the selection
        // settles on the first option. Unmodified D-pad edits the plugin row,
        // not NetLatency or a native pane.
        assert_eq!(ui.plugin_row, 1);
        assert!(!ui.poll_with(RIGHT, &mut config, css, &registry));
        assert_eq!(config, Config::default());
        let step = registry.take_last_step().unwrap();
        assert_eq!((step.plugin, step.option, step.requested), (0, 0, 1));
        assert_eq!(
            PLUGIN_STATE.values[0].load(std::sync::atomic::Ordering::Relaxed),
            1
        );
        // A held Right does not repeat.
        assert!(!ui.poll_with(RIGHT, &mut config, css, &registry));
        assert_eq!(registry.take_last_step(), None);
        ui.poll_with(0, &mut config, css, &registry);
        ui.poll_with(DOWN, &mut config, css, &registry);
        assert_eq!(ui.plugin_row, 2);
        ui.poll_with(0, &mut config, css, &registry);
        ui.poll_with(LEFT, &mut config, css, &registry);
        let step = registry.take_last_step().unwrap();
        assert_eq!((step.option, step.requested), (1, 0));
        ui.poll_with(0, &mut config, css, &registry);
        ui.poll_with(DOWN, &mut config, css, &registry);
        // The single-choice status row never holds the cursor: Down wraps past
        // it and the group row to the first option.
        assert_eq!(ui.plugin_row, 1);
        ui.poll_with(0, &mut config, css, &registry);
        // It stays unrequestable even when asked for directly.
        assert_eq!(registry.step(0, 2, 1), None);
        assert_eq!(registry.take_last_step(), None);
        // Wrapping skips the group row and the status row in both directions.
        ui.poll_with(UP, &mut config, css, &registry);
        assert_eq!(ui.plugin_row, 2);
        ui.poll_with(0, &mut config, css, &registry);
        // Chord + Left/Right still cycles the peer rather than a plugin.
        ui.poll_with(L | R | RIGHT, &mut config, css, &registry);
        assert_eq!(registry.take_last_step(), None);
        ui.poll_with(L | R, &mut config, css, &registry);
        ui.poll_with(L | R | DOWN, &mut config, css, &registry);
        assert_eq!(ui.view, View::Performance);
        ui.poll_with(0, &mut config, css, &registry);
        ui.poll_with(L | R | DOWN, &mut config, css, &registry);
        assert_eq!(ui.view, View::Window);
        ui.poll_with(0, &mut config, css, &registry);
        // On the Window page the D-pad edits the window rows (PluginsPage
        // first), not the allowed native pane and not a plugin row.
        assert!(ui.poll_with(RIGHT, &mut config, css, &registry));
        assert!(config.hide_pages.plugins);
        assert_eq!(registry.take_last_step(), None);
        ui.poll_with(0, &mut config, css, &registry);
        assert!(ui.poll_with(LEFT, &mut config, css, &registry));
        assert_eq!(config, Config::default());
        ui.poll_with(0, &mut config, css, &registry);
        ui.poll_with(L | R | DOWN, &mut config, css, &registry);
        assert_eq!(ui.view, View::Hidden);
        ui.poll_with(0, &mut config, css, &registry);
        // The Debug view needs `debug_view=on` (0.10.5).
        config.debug_view = true;
        ui.poll_with(L | R | DOWN, &mut config, css, &registry);
        ui.poll_with(L | R, &mut config, css, &registry);
        ui.poll_with(L | R | DOWN | PLUS_MINUS, &mut config, css, &registry);
        assert_eq!(ui.view, View::Debug);
        assert_eq!(
            config,
            Config {
                debug_view: true,
                ..Config::default()
            }
        );
        PLUGIN_STATE.values[0].store(0, std::sync::atomic::Ordering::Relaxed);
        PLUGIN_STATE.values[1].store(1, std::sync::atomic::Ordering::Relaxed);
    }

    #[test]
    fn graph_is_bounded_and_wraps_in_time_order() {
        let mut f = FrameTimes::default();
        assert_eq!(f.average(), None);
        f.push(f32::NAN);
        f.push(0.0);
        assert_eq!(f.count, 0);
        for n in 1..=200 {
            f.push(n as f32);
        }
        assert_eq!((f.count, f.plot_offset()), (180, 20));
        assert_eq!(f.values[f.plot_offset()], 21.0);
        assert_eq!(f.average(), Some(110.5));
    }

    /// Face Y and the left-stick press: buttons of the retired 0.8.1 chords.
    const Y: u64 = 1 << 3;
    const STICK_L: u64 = 1 << 4;

    #[test]
    fn player_modes_change_only_by_lrx_on_the_you_row() {
        let _gate = crate::peer_transport::global_gate();
        let base = Config::default();
        for view in [
            View::Hidden,
            View::Settings,
            View::Window,
            View::Performance,
            View::Debug,
            View::Plugins,
            View::PluginPage,
        ] {
            for selected in 0..crate::menu::ROW_COUNT {
                let mut ui = Overlay {
                    view,
                    menu: Menu {
                        open: matches!(view, View::Settings | View::Window),
                        selected,
                        own_row: 0,
                    },
                    oc_available: true,
                    ..Overlay::default()
                };
                let mut config = base;
                // 0.9.0: ZR+X, ZR+Y and ZR+L3 are retired everywhere.
                for buttons in [X, Y, ZR | X, ZR | Y, ZR | STICK_L, ZL | X, ZL | ZR | X] {
                    assert!(!ui.poll(buttons, &mut config));
                    ui.poll(0, &mut config);
                    assert_eq!(config, base);
                }
                // L+R+X toggles only the highlighted row: the framed mode on
                // You, Vanilla+ on NetProfile, nothing anywhere else.
                let on_you = view == View::Settings && selected == crate::menu::ROW_YOU;
                let on_profile = view == View::Settings && selected == crate::menu::ROW_NET_PROFILE;
                assert_eq!(ui.poll(L | R | X, &mut config), on_you || on_profile);
                assert_eq!(config.stealth, base.stealth != on_you);
                assert_eq!(config.vanilla_plus, base.vanilla_plus != on_profile);
                assert_eq!(config.hoc_oc, base.hoc_oc);
                // A held chord is one edge.
                assert!(!ui.poll(L | R | X, &mut config));
            }
        }
    }

    /// The Settings page with NetProfile highlighted, where L+R+X acts on the
    /// profile (0.9.0).
    fn on_profile() -> Overlay {
        Overlay {
            view: View::Settings,
            menu: Menu {
                open: true,
                selected: crate::menu::ROW_NET_PROFILE,
                own_row: 0,
            },
            ..Overlay::default()
        }
    }

    #[test]
    fn a_held_lrx_is_not_replayed_when_the_selection_reaches_you() {
        let _gate = crate::peer_transport::global_gate();
        crate::peer_transport::clear_session();
        let mut ui = on_profile();
        let mut config = Config::default();
        // On NetProfile the chord flips Vanilla+.
        assert!(ui.poll(L | R | X, &mut config));
        let flipped = config;
        assert_eq!(flipped.vanilla_plus, !Config::default().vanilla_plus);
        // With R held, Up moves nothing (0.10.5).
        assert!(!ui.poll(L | R | X | UP, &mut config));
        assert_eq!(ui.menu.selected, crate::menu::ROW_NET_PROFILE);
        // Moving up to NetLatency, then You, with X still held (L and R let
        // go, so Up moves the selection) and the chord completed again is not
        // a new press on either row.
        assert!(!ui.poll(X, &mut config));
        assert!(!ui.poll(X | UP, &mut config));
        assert_eq!(ui.menu.selected, crate::menu::ROW_NET_LATENCY);
        assert!(!ui.poll(L | R | X, &mut config));
        ui.poll(X, &mut config);
        assert!(!ui.poll(X | UP, &mut config));
        assert_eq!(ui.menu.selected, crate::menu::ROW_YOU);
        assert!(!ui.poll(L | R | X, &mut config));
        assert_eq!(config, flipped);
        // A fresh X toggles the focused mode (Stealth) and nothing else.
        ui.poll(L | R, &mut config);
        assert!(ui.poll(L | R | X, &mut config));
        assert_eq!(config.stealth, !flipped.stealth);
        assert_eq!(config.vanilla_plus, flipped.vanilla_plus);
    }

    #[test]
    fn zr_left_right_walks_the_you_focus_without_saving() {
        let _gate = crate::peer_transport::global_gate();
        let mut ui = Overlay {
            view: View::Settings,
            menu: Menu {
                open: true,
                selected: crate::menu::ROW_YOU,
                own_row: 0,
            },
            edit_hold: true,
            ..Overlay::default()
        };
        let mut config = Config::default();
        // In a scene with the edit hold a plain Right does nothing.
        assert!(!ui.poll(RIGHT, &mut config));
        assert_eq!(ui.you_focus, YouIcon::Stealth);
        ui.poll(0, &mut config);
        assert!(!ui.poll(ZR | RIGHT, &mut config));
        assert_eq!(ui.you_focus, YouIcon::Streamer);
        ui.poll(ZR, &mut config);
        // Without the clock OC is skipped.
        assert!(!ui.poll(ZR | RIGHT, &mut config));
        assert_eq!(ui.you_focus, YouIcon::Stealth);
        ui.oc_available = true;
        ui.poll(ZR, &mut config);
        assert!(!ui.poll(ZR | LEFT, &mut config));
        assert_eq!(ui.you_focus, YouIcon::Oc);
        assert_eq!(config, Config::default());
        ui.poll(0, &mut config);
        assert!(ui.poll(L | R | X, &mut config));
        assert_eq!(config.hoc_oc, crate::config::OcMode::Online);
    }

    #[test]
    fn shoulder_x_toggles_vanilla_plus_once_per_press_without_a_trigger() {
        let _gate = crate::peer_transport::global_gate();
        // With the window hidden the chord does nothing (0.9.0).
        let mut hidden = Overlay::default();
        let mut config = Config::default();
        assert!(!hidden.poll(L | R | X, &mut config));
        assert_eq!(config, Config::default());
        let mut ui = on_profile();
        assert!(config.vanilla_plus);
        // One edge per press: holding the chord does not flip it again.
        assert!(ui.poll(L | R | X, &mut config));
        assert!(!config.vanilla_plus);
        assert!(!ui.poll(L | R | X, &mut config));
        assert!(!config.vanilla_plus);
        ui.poll(0, &mut config);
        assert!(ui.poll(L | R | X, &mut config));
        assert!(config.vanilla_plus);
        ui.poll(0, &mut config);
        // X alone, or with one bumper, is the game's button.
        let before = config;
        assert!(!ui.poll(X, &mut config));
        assert!(!ui.poll(L | X, &mut config));
        assert_eq!(config, before);
        assert_eq!(ui.view, View::Settings);
    }

    #[test]
    fn manual_console_llultra_chord_cycles_forward_and_wraps() {
        let _gate = crate::peer_transport::global_gate();
        let order = [
            crate::config::UltraResolution::P576,
            crate::config::UltraResolution::P720,
            crate::config::UltraResolution::P1080,
        ];
        let labels = ["LLUltra", "LLUltra+", "LLUltra++"];
        for start in 0..3 {
            let mut ui = on_profile();
            let mut config = Config {
                platform: crate::config::Platform::Console,
                auto_profile: false,
                render_mode: crate::config::RenderMode::LessLagUltra,
                ultra_resolution: order[start],
                vanilla_plus: start != 1,
                input_buffer: 7,
                ..Config::default()
            };
            for step in 1..=3 {
                let before = config;
                assert!(ui.poll(L | R | X, &mut config));
                let next = order[(start + step) % 3];
                assert_eq!(config.ultra_resolution, next);
                assert_eq!(
                    crate::menu::profile_label(&config, true, config.render_mode),
                    labels[(start + step) % 3]
                );
                assert_eq!(config.render_mode, before.render_mode);
                assert_eq!(config.auto_profile, before.auto_profile);
                assert_eq!(config.vanilla_plus, before.vanilla_plus);
                assert_eq!(config.input_buffer, before.input_buffer);
                assert_eq!(config.platform, before.platform);
                assert_eq!(
                    crate::menu::profile_action(&before, &config),
                    crate::menu::ProfileAction::Unchanged
                );
                let advanced = config;
                assert!(!ui.poll(L | R | X, &mut config));
                assert_eq!(config, advanced);
                assert!(!ui.poll(L | R, &mut config));
                assert_eq!(config, advanced);
            }
            assert_eq!(config.ultra_resolution, order[start]);
            assert_eq!(crate::config::parse(&config.serialize()).unwrap(), config);
        }
    }

    #[test]
    fn shared_chord_toggles_vanilla_plus_outside_manual_console_ultra() {
        let _gate = crate::peer_transport::global_gate();
        let cases = [
            (
                true,
                crate::config::Platform::Console,
                crate::config::RenderMode::LessLagUltra,
            ),
            (
                false,
                crate::config::Platform::Emulator,
                crate::config::RenderMode::LessLagUltra,
            ),
            (
                false,
                crate::config::Platform::Console,
                crate::config::RenderMode::LessLag,
            ),
            (
                false,
                crate::config::Platform::Console,
                crate::config::RenderMode::Vanilla,
            ),
            (
                true,
                crate::config::Platform::Emulator,
                crate::config::RenderMode::Vanilla,
            ),
        ];
        for (auto, platform, mode) in cases {
            for resolution in [
                crate::config::UltraResolution::P576,
                crate::config::UltraResolution::P720,
                crate::config::UltraResolution::P1080,
            ] {
                let mut ui = on_profile();
                let mut config = Config {
                    platform,
                    auto_profile: auto,
                    render_mode: mode,
                    ultra_resolution: resolution,
                    vanilla_plus: true,
                    ..Config::default()
                };
                assert!(ui.poll(L | R | X, &mut config));
                assert!(!config.vanilla_plus);
                assert_eq!(config.ultra_resolution, resolution);
                assert_eq!(config.render_mode, mode);
                assert_eq!(config.auto_profile, auto);
                let toggled = config;
                assert!(!ui.poll(L | R | X, &mut config));
                assert_eq!(config, toggled);
                ui.poll(0, &mut config);
                assert!(ui.poll(L | R | X, &mut config));
                assert!(config.vanilla_plus);
                assert_eq!(config.ultra_resolution, resolution);
                assert_eq!(crate::config::parse(&config.serialize()).unwrap(), config);
            }
        }
    }

    #[test]
    fn ultra_chord_keeps_trigger_privacy_and_prior_face_edges() {
        let _gate = crate::peer_transport::global_gate();
        let base = Config {
            platform: crate::config::Platform::Console,
            auto_profile: false,
            render_mode: crate::config::RenderMode::LessLagUltra,
            ultra_resolution: crate::config::UltraResolution::P720,
            vanilla_plus: true,
            stealth: true,
            streamer: false,
            ..Config::default()
        };
        let mut ui = on_profile();
        let mut config = base;
        assert!(!ui.poll(L | R | ZL | X, &mut config));
        ui.poll(0, &mut config);
        assert!(!ui.poll(L | R | ZR | X, &mut config));
        assert_eq!(config, base);
        ui.poll(0, &mut config);
        assert!(!ui.poll(X, &mut config));
        assert!(!ui.poll(L | R | X, &mut config));
        assert_eq!(config, base);
        ui.poll(0, &mut config);
        assert!(ui.poll(L | R | X, &mut config));
        assert_eq!(
            config.ultra_resolution,
            crate::config::UltraResolution::P1080
        );
        assert!(config.vanilla_plus);
        assert!(config.stealth);

        let mut ui = on_profile();
        let mut emulator = Config {
            platform: crate::config::Platform::Emulator,
            auto_profile: false,
            render_mode: crate::config::RenderMode::LessLagUltra,
            ultra_resolution: crate::config::UltraResolution::P1080,
            ..Config::default()
        };
        assert!(!ui.poll(X, &mut emulator));
        assert!(!ui.poll(L | R | X, &mut emulator));
        assert!(emulator.vanilla_plus);
        assert_eq!(
            emulator.ultra_resolution,
            crate::config::UltraResolution::P1080
        );
        ui.poll(0, &mut emulator);
        assert!(ui.poll(L | R | X, &mut emulator));
        assert!(!emulator.vanilla_plus);
        assert_eq!(
            emulator.ultra_resolution,
            crate::config::UltraResolution::P1080
        );

        let mut ui = Overlay {
            view: View::Settings,
            menu: Menu {
                open: true,
                selected: crate::menu::ROW_YOU,
                own_row: 0,
            },
            ..Overlay::default()
        };
        let mut config = base;
        // On You (0.9.0) the chord toggles the focused mode, not the LLUltra
        // resolution; X pressed before the shoulders is not an edge.
        assert!(!ui.poll(X, &mut config));
        assert!(!ui.poll(L | R | X, &mut config));
        assert_eq!(config, base);
        ui.poll(0, &mut config);
        assert!(ui.poll(L | R | X, &mut config));
        assert!(!config.stealth);
        assert!(!config.streamer);
        assert_eq!(
            config.ultra_resolution,
            crate::config::UltraResolution::P720
        );
        assert!(config.vanilla_plus);
        ui.poll(0, &mut config);
        assert!(!ui.poll(ZR | RIGHT, &mut config));
        assert_eq!(ui.you_focus, YouIcon::Streamer);
        ui.poll(0, &mut config);
        assert!(ui.poll(L | R | X, &mut config));
        assert!(config.streamer);
        assert!(!config.stealth);
        // A held trigger makes it neither.
        ui.poll(0, &mut config);
        assert!(!ui.poll(L | R | ZR | X, &mut config));
        assert!(config.streamer);
        assert_eq!(
            config.ultra_resolution,
            crate::config::UltraResolution::P720
        );
        // Another row: the LLUltra resolution cycles again.
        ui.menu.selected = crate::menu::ROW_NET_PROFILE;
        ui.poll(0, &mut config);
        assert!(ui.poll(L | R | X, &mut config));
        assert_eq!(
            config.ultra_resolution,
            crate::config::UltraResolution::P1080
        );
        assert!(!config.stealth);
        assert!(config.streamer);
        assert!(config.vanilla_plus);
        assert!(!config.auto_profile);
    }

    #[test]
    fn the_retired_fps_chord_changes_nothing() {
        let _gate = crate::peer_transport::global_gate();
        let mut ui = Overlay::default();
        for platform in [
            crate::config::Platform::Console,
            crate::config::Platform::Emulator,
        ] {
            let mut config = Config {
                platform,
                ..Config::default()
            };
            let before = config;
            assert!(!ui.poll(L | R | ZL | X, &mut config));
            ui.poll(0, &mut config);
            assert!(!ui.poll(L | R | ZR | X, &mut config));
            ui.poll(0, &mut config);
            assert_eq!(config, before);
            assert_eq!(ui.view, View::Hidden);
        }
    }

    fn native(surface: crate::menu::NativeSurface, allow: bool) -> crate::menu::NativePads {
        crate::menu::NativePads {
            allow,
            surface,
            fresh: true,
        }
    }

    #[test]
    fn hidden_native_dpad_edits_once_and_settings_keeps_the_same_edge() {
        let _gate = crate::peer_transport::global_gate();
        let mut ui = Overlay::default();
        let mut config = Config::default();
        let css = native(crate::menu::NativeSurface::Css, true);
        // A plain D-pad press moves the character-select hand; it edits nothing.
        assert!(!ui.poll_native(RIGHT, &mut config, css));
        assert_eq!(config.input_buffer, -1);
        assert!(!ui.poll_native(UP, &mut config, css));
        assert!(config.auto_profile);
        ui.poll_native(0, &mut config, css);
        // ZL held with the press edits, once per press.
        assert!(ui.poll_native(ZL | RIGHT, &mut config, css));
        assert_eq!(config.input_buffer, 0);
        assert!(!ui.poll_native(ZL | RIGHT, &mut config, css));
        assert_eq!(config.input_buffer, 0);
        ui.poll_native(ZL, &mut config, css);
        assert!(ui.poll_native(ZL | RIGHT, &mut config, css));
        assert_eq!(config.input_buffer, 1);
        ui.poll_native(0, &mut config, css);
        assert!(!ui.poll_native(
            ZL | RIGHT,
            &mut config,
            native(crate::menu::NativeSurface::Css, false)
        ));
        assert_eq!(config.input_buffer, 1);
        ui.poll_native(0, &mut config, css);
        let before = config;
        assert!(!ui.poll_native(L | R | RIGHT, &mut config, css));
        assert_eq!(config, before);
        assert!(!ui.poll_native(L | R | UP, &mut config, css));
        assert!(config.auto_profile);
        ui.poll_native(0, &mut config, css);
        // Both triggers are the view chord, not the edit modifier.
        assert!(!ui.poll_native(ZL | ZR | RIGHT, &mut config, css));
        assert_eq!(config, before);
        ui.poll_native(0, &mut config, css);
        ui.poll_native(L | R | DOWN, &mut config, css);
        assert_eq!(ui.view, View::Settings);
        ui.menu.selected = crate::menu::ROW_NET_LATENCY;
        ui.poll_native(0, &mut config, css);
        assert!(ui.poll_native(RIGHT, &mut config, css));
        assert_eq!(config.input_buffer, 2);
        assert!(!ui.poll_native(RIGHT, &mut config, css));
        assert_eq!(config.input_buffer, 2);
    }

    #[test]
    fn lobby_native_dpad_changes_latency_only() {
        let _gate = crate::peer_transport::global_gate();
        let mut ui = Overlay::default();
        let mut config = Config::default();
        let lobby = native(crate::menu::NativeSurface::LocalLobby, true);
        assert!(!ui.poll_native(ZL | UP, &mut config, lobby));
        assert!(config.auto_profile);
        assert_eq!(config.render_mode, crate::config::RenderMode::Vanilla);
        ui.poll_native(0, &mut config, lobby);
        assert!(ui.poll_native(ZL | RIGHT, &mut config, lobby));
        assert_eq!(config.input_buffer, 0);
        assert!(config.auto_profile);
    }

    #[test]
    fn a_stale_live_pane_keeps_one_edge_and_no_pane_consumes_it() {
        let _gate = crate::peer_transport::global_gate();
        let mut ui = Overlay::default();
        let mut config = Config::default();
        let css = native(crate::menu::NativeSurface::Css, true);
        let waiting = crate::menu::NativePads {
            allow: true,
            surface: crate::menu::NativeSurface::Css,
            fresh: false,
        };
        let absent = crate::menu::NativePads {
            allow: true,
            surface: crate::menu::NativeSurface::None,
            fresh: false,
        };
        assert!(!ui.poll_native(ZL | RIGHT, &mut config, waiting));
        assert_eq!(config.input_buffer, -1);
        assert!(ui.poll_native(ZL | RIGHT, &mut config, css));
        assert_eq!(config.input_buffer, 0);
        assert!(!ui.poll_native(ZL | RIGHT, &mut config, css));
        assert_eq!(config.input_buffer, 0);
        ui.poll_native(0, &mut config, css);
        assert!(!ui.poll_native(ZL | RIGHT, &mut config, absent));
        assert!(!ui.poll_native(ZL | RIGHT, &mut config, css));
        assert_eq!(config.input_buffer, 0);
    }

    #[test]
    fn streamer_hides_native_edits_and_a_chord_does_not_edit_twice() {
        let _gate = crate::peer_transport::global_gate();
        let mut ui = Overlay::default();
        let mut config = Config::default();
        let css = native(crate::menu::NativeSurface::Css, true);
        config.streamer = true;
        assert!(!ui.poll_native(ZL | RIGHT, &mut config, css));
        assert_eq!(config.input_buffer, -1);
        config.streamer = false;
        assert!(!ui.poll_native(ZL | RIGHT, &mut config, css));
        assert_eq!(config.input_buffer, -1);
        ui.poll_native(0, &mut config, css);
        config.streamer = true;
        assert!(!ui.poll_native(ZL | UP, &mut config, css));
        assert!(config.auto_profile);
        ui.poll_native(0, &mut config, css);
        config.streamer = false;
        let before = config.input_buffer;
        assert!(!ui.poll_native(L | R | RIGHT, &mut config, css));
        assert_eq!(config.input_buffer, before);
        ui.poll_native(0, &mut config, css);
        assert!(ui.poll_native(ZL | RIGHT, &mut config, css));
        assert_eq!(config.input_buffer, before + 1);
        assert!(!ui.poll_native(ZL | RIGHT, &mut config, css));
        assert_eq!(config.input_buffer, before + 1);
        ui.view = View::Settings;
        ui.menu.open = true;
        ui.menu.selected = crate::menu::ROW_NET_LATENCY;
        config.streamer = true;
        ui.poll_native(0, &mut config, css);
        assert!(ui.poll_native(RIGHT, &mut config, css));
        assert_eq!(config.input_buffer, before + 2);
    }

    #[test]
    fn the_oc_icon_toggles_hoc_oc_only_while_its_clock_shows() {
        use crate::config::OcMode;
        let mut ui = Overlay {
            view: View::Settings,
            menu: Menu {
                open: true,
                selected: crate::menu::ROW_YOU,
                own_row: 0,
            },
            you_focus: YouIcon::Oc,
            ..Overlay::default()
        };
        let mut config = Config::default();
        // Stock Horizon-OC shows no clock: an OC focus acts as Stealth.
        assert!(ui.poll(L | R | X, &mut config));
        assert_eq!(config.hoc_oc, OcMode::Always);
        assert_eq!(config.stealth, !Config::default().stealth);
        ui.poll(0, &mut config);
        ui.oc_available = true;
        assert!(ui.poll(L | R | X, &mut config));
        assert_eq!(config.hoc_oc, OcMode::Online);
        // A held press does not repeat; a fresh one flips back.
        assert!(!ui.poll(L | R | X, &mut config));
        ui.poll(L | R, &mut config);
        assert!(ui.poll(L | R | X, &mut config));
        assert_eq!(config.hoc_oc, OcMode::Always);
        // The retired ZR+L3 does nothing on any view (the 2026-10-28
        // accidental in-match toggles).
        for view in [View::Settings, View::Performance, View::Hidden] {
            ui.view = view;
            ui.poll(0, &mut config);
            assert!(!ui.poll(ZR | STICK_L, &mut config));
        }
        assert_eq!(config.hoc_oc, OcMode::Always);
    }

    // 0.10.5: the plugin shortcut conflicts of rc.9 (C4 to C7, C11).

    const PLUS: u64 = 1 << 10;
    const MINUS: u64 = 1 << 11;

    #[test]
    fn exported_overlay_flags_follow_the_view_and_go_stale_without_a_draw() {
        use deluxe_plugin_abi::{
            DELUXE_DEBUG_VIEW as DEBUG, DELUXE_ROWS_PAGE as ROWS, DELUXE_WINDOW_VISIBLE as SHOWN,
        };
        let _gate = crate::peer_transport::global_gate();
        crate::peer_transport::clear_session();
        // A draw publishes the view its own poll left, hidden too: the press
        // that closes the window publishes 0 in that same draw, with no wait
        // for the stale limit.
        let mut ui = Overlay::default();
        let mut config = Config::default();
        ui.poll(L | R | DOWN, &mut config);
        assert_eq!(overlay_flags(ui.view), SHOWN | ROWS);
        for view in [View::Performance, View::Window, View::Hidden] {
            ui.poll(L | R, &mut config);
            ui.poll(L | R | DOWN, &mut config);
            assert_eq!(ui.view, view);
        }
        assert_eq!(overlay_flags(ui.view), 0);
        assert_eq!(overlay_flags(View::Hidden), 0);
        for view in [
            View::Settings,
            View::Window,
            View::Plugins,
            View::PluginPage,
        ] {
            assert_eq!(overlay_flags(view), SHOWN | ROWS, "{view:?}");
        }
        assert_eq!(overlay_flags(View::Performance), SHOWN);
        assert_eq!(overlay_flags(View::Debug), SHOWN | DEBUG);
        // Nothing before the first draw.
        assert_eq!(exported_overlay_flags(0, 123), 0);
        let drawn = 1_000_000u64;
        let word = pack_overlay_state(SHOWN | ROWS, drawn);
        assert_eq!(exported_overlay_flags(word, drawn), SHOWN | ROWS);
        assert_eq!(
            exported_overlay_flags(word, drawn + OVERLAY_STALE_TICKS),
            SHOWN | ROWS
        );
        // Half a second without a draw: no window, so a stopped window never
        // keeps another plugin's shortcuts off.
        assert_eq!(exported_overlay_flags(word, drawn + OVERLAY_STALE_TICKS + 1), 0);
        assert_eq!(OVERLAY_STALE_TICKS, 9_600_000);
        // A draw published just after the reader read the clock is fresh.
        assert_eq!(exported_overlay_flags(word, drawn - 5), SHOWN | ROWS);
        // A hidden window's draw reports nothing.
        assert_eq!(exported_overlay_flags(pack_overlay_state(0, drawn), drawn), 0);
        // The tick never reaches the flags byte, a century of uptime on.
        let late = (1u64 << 55) + 7;
        assert_eq!(
            exported_overlay_flags(pack_overlay_state(SHOWN | DEBUG, late), late),
            SHOWN | DEBUG
        );
    }

    static C5_STATE: crate::plugin_api::testing::FakePlugin =
        crate::plugin_api::testing::FakePlugin::new(
            [0, 0, 0, 0],
            deluxe_plugin_abi::REQUEST_APPLIED,
        );

    #[test]
    fn dpad_up_down_move_no_row_while_zl_zr_or_r_is_held() {
        let _gate = crate::peer_transport::global_gate();
        crate::peer_transport::clear_session();
        // L + R is not in the list: L+R+Down is the window cycle itself.
        let holds = [ZL, ZR, R, L, ZL | ZR, R | ZR];
        // Settings: the selection stays put under every hold, and the press
        // edits nothing.
        let mut ui = Overlay::default();
        let mut config = Config::default();
        ui.poll(L | R | DOWN, &mut config);
        ui.poll(0, &mut config);
        assert_eq!(
            (ui.view, ui.menu.selected),
            (View::Settings, crate::menu::ROW_YOU)
        );
        for hold in holds {
            for press in [UP, DOWN] {
                ui.poll(hold, &mut config);
                assert!(!ui.poll(hold | press, &mut config));
                assert_eq!(
                    (ui.view, ui.menu.selected),
                    (View::Settings, crate::menu::ROW_YOU),
                    "hold {hold:#x} press {press:#x}"
                );
                ui.poll(0, &mut config);
            }
        }
        assert_eq!(config, Config::default());
        // A plain press still moves it, and ZR + Left/Right still edits the
        // selected value.
        ui.poll(DOWN, &mut config);
        assert_eq!(ui.menu.selected, crate::menu::ROW_NET_LATENCY);
        ui.poll(0, &mut config);
        ui.poll(UP, &mut config);
        assert_eq!(ui.menu.selected, crate::menu::ROW_YOU);
        ui.poll(0, &mut config);
        ui.poll(DOWN, &mut config);
        ui.poll(ZR, &mut config);
        assert!(ui.poll(ZR | RIGHT, &mut config));
        assert_eq!(config.input_buffer, 0);
        // The Window page: the same.
        let mut ui = Overlay {
            view: View::Window,
            menu: Menu {
                open: true,
                selected: crate::menu::ROW_PAGE_PLUGINS,
                own_row: 0,
            },
            ..Overlay::default()
        };
        for hold in holds {
            ui.poll(hold, &mut config);
            assert!(!ui.poll(hold | DOWN, &mut config));
            assert_eq!(ui.menu.selected, crate::menu::ROW_PAGE_PLUGINS);
            ui.poll(0, &mut config);
        }
        // A plugin page: the row stays, and no request is sent.
        let registry = crate::plugin_api::Registry::new();
        let none = crate::menu::NativePads::off();
        assert_eq!(
            crate::plugin_api::testing::register_fake(
                &registry,
                "pilot",
                "Pilot",
                &[
                    ("p1", "P1", &["Player", "CPU"]),
                    ("auto", "Auto", &["Off", "On"]),
                ],
                &C5_STATE,
            ),
            0
        );
        let mut ui = Overlay::default();
        let mut config = Config::default();
        ui.poll_with(L | R | DOWN, &mut config, none, &registry);
        ui.poll_with(0, &mut config, none, &registry);
        ui.poll_with(L | R | DOWN, &mut config, none, &registry);
        ui.poll_with(0, &mut config, none, &registry);
        assert_eq!(ui.view, View::Plugins);
        let first = ui.plugin_row;
        for hold in holds {
            for press in [UP, DOWN] {
                ui.poll_with(hold, &mut config, none, &registry);
                ui.poll_with(hold | press, &mut config, none, &registry);
                assert_eq!(ui.plugin_row, first, "hold {hold:#x} press {press:#x}");
                ui.poll_with(0, &mut config, none, &registry);
            }
        }
        assert_eq!(registry.take_last_step(), None);
        ui.poll_with(DOWN, &mut config, none, &registry);
        assert_ne!(ui.plugin_row, first, "a plain Down still moves the row");
        assert_eq!(config, Config::default());
    }

    #[test]
    fn gamecube_left_trigger_up_down_move_no_row() {
        let _gate = crate::peer_transport::global_gate();
        crate::peer_transport::clear_session();
        // On a GameCube pad `nn::hid` reports the triggers as L and R, and
        // TrainingRooms maps the left trigger as its ZL: its save and load
        // state there are L + Down and L + Up to Deluxe.
        let mut ui = Overlay::default();
        let mut config = Config::default();
        ui.poll(L | R | DOWN, &mut config);
        ui.poll(0, &mut config);
        assert_eq!(ui.view, View::Settings);
        let start = ui.menu.selected;
        for tap in [DOWN, UP, DOWN, UP] {
            ui.poll(L, &mut config);
            assert!(!ui.poll(L | tap, &mut config));
            assert_eq!(ui.menu.selected, start, "L + {tap:#x}");
            ui.poll(0, &mut config);
        }
        // Both triggers with Down are still Deluxe's page cycle.
        ui.poll(L | R | DOWN, &mut config);
        assert_eq!(ui.view, View::Performance);
        assert_eq!(config, Config::default());
    }

    #[test]
    fn the_debug_view_is_off_by_default_and_never_toggles_while_a_is_held() {
        let _gate = crate::peer_transport::global_gate();
        crate::peer_transport::clear_session();
        // Default: L+R+Plus and L+R+Minus do nothing in Deluxe, and the cycle
        // with either held is a plain cycle.
        let mut ui = Overlay::default();
        let mut config = Config::default();
        for modifier in [PLUS, MINUS] {
            assert!(!ui.poll(L | R | modifier, &mut config));
            assert_eq!(ui.view, View::Hidden);
            ui.poll(0, &mut config);
        }
        ui.poll(L | R | DOWN | PLUS, &mut config);
        assert_eq!(ui.view, View::Settings);
        ui.poll(0, &mut config);
        ui.poll(L | R | DOWN | MINUS, &mut config);
        assert_eq!(ui.view, View::Performance);
        ui.poll(0, &mut config);
        ui.poll(L | R | MINUS, &mut config);
        assert_eq!(ui.view, View::Performance);
        ui.poll(0, &mut config);
        assert_eq!(config, Config::default());
        // `debug_view=on`: it opens and closes, but never while A is held
        // (the game's replay Quit, L+R+A+Plus).
        let on = Config {
            debug_view: true,
            ..Config::default()
        };
        let mut ui = Overlay::default();
        let mut config = on;
        assert!(!ui.poll(L | R | A | PLUS, &mut config));
        assert_eq!(ui.view, View::Hidden);
        // Releasing A with Plus still held is not a new command.
        ui.poll(L | R | PLUS, &mut config);
        assert_eq!(ui.view, View::Hidden);
        ui.poll(0, &mut config);
        ui.poll(A, &mut config);
        ui.poll(A | L | R, &mut config);
        ui.poll(A | L | R | PLUS, &mut config);
        assert_eq!(ui.view, View::Hidden);
        ui.poll(0, &mut config);
        ui.poll(L | R | DOWN | PLUS | A, &mut config);
        assert_eq!(ui.view, View::Settings, "with A held the cycle is plain");
        ui.poll(0, &mut config);
        ui.poll(L | R | PLUS, &mut config);
        assert_eq!(ui.view, View::Debug);
        ui.poll(0, &mut config);
        ui.poll(L | R | A | PLUS, &mut config);
        assert_eq!(ui.view, View::Debug, "A held: no close either");
        ui.poll(0, &mut config);
        ui.poll(L | R | MINUS, &mut config);
        assert_eq!(ui.view, View::Hidden);
        ui.poll(0, &mut config);
        // A Debug view left open when the setting goes off closes at once.
        ui.poll(L | R | PLUS, &mut config);
        assert_eq!(ui.view, View::Debug);
        config.debug_view = false;
        ui.poll(0, &mut config);
        assert_eq!(ui.view, View::Hidden);
        assert!(debug_allowed(true, L | R | PLUS));
        assert!(!debug_allowed(true, L | R | A | PLUS));
        assert!(!debug_allowed(false, L | R | PLUS));
    }

    #[test]
    fn the_waiting_practice_never_edits_through_a_native_pane() {
        let _gate = crate::peer_transport::global_gate();
        crate::peer_transport::clear_session();
        use crate::menu::{NativePads, NativeSurface};
        // The practice is a ready online Training scene, which the fork's
        // allow rule admits ...
        assert!(crate::menu::native_banner_allowed(
            true,
            crate::auto_policy::Connection::Quickplay,
            crate::auto_policy::SceneStatus::Training
        ));
        // ... but its stage load drops every pane (generation 0), so a draw
        // there sees no pane at all; a pane that ran before the stage load and
        // not since is stale; only a pane hook running again is fresh.
        let practice = NativePads::sample(true, 0, NativeSurface::Css as u8, 41);
        assert_eq!(
            practice,
            NativePads {
                allow: true,
                surface: NativeSurface::None,
                fresh: false
            }
        );
        let stale = NativePads::sample(true, 41, NativeSurface::Css as u8, 41);
        assert_eq!((stale.surface, stale.fresh), (NativeSurface::Css, false));
        assert!(NativePads::sample(true, 42, NativeSurface::Css as u8, 41).fresh);
        // TrainingRooms' ZL chords (save and load state, the fighter swap)
        // and every other ZL + D-pad press edit nothing there.
        let mut ui = Overlay::default();
        let mut config = Config::default();
        for pads in [practice, stale] {
            for press in [UP, DOWN, LEFT, RIGHT] {
                ui.poll_native(ZL, &mut config, pads);
                assert!(!ui.poll_native(ZL | press, &mut config, pads));
                ui.poll_native(0, &mut config, pads);
            }
        }
        assert_eq!(config, Config::default());
    }
}
