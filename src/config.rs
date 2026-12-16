//! Versioned, human-readable settings. `version=1` is required; omitted settings
//! use defaults. Blank lines and `#` comments (including trailing comments) are
//! allowed. Each remaining line is exactly one `key=value` assignment.
//! `effects` and `effects_scope` are accepted and ignored since 0.5.0.

use crate::drs_triggers::{
    format_threshold, parse_threshold, AdaptiveSettings, MoveSet, RELEASE_FRAMES_MAX,
    TRIGGER_FRAMES_MAX,
};
pub use crate::hoc_game_aware::OcMode;

/// Live profiles plus the startup-only core experiments.
/// `LessLagDoubles` is the 3-texture OneBehind profile. `DoublesCore` is not.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u8)]
pub enum RenderMode {
    #[default]
    Vanilla = 0,
    LessLagCore = 1,
    DoublesCore = 2,
    LessLag = 3,
    LessLagUltra = 4,
    LessLagDoubles = 5,
}
impl RenderMode {
    pub const fn from_byte(value: u8) -> Self {
        match value {
            1 => Self::LessLagCore,
            2 => Self::DoublesCore,
            3 => Self::LessLag,
            4 => Self::LessLagUltra,
            5 => Self::LessLagDoubles,
            _ => Self::Vanilla,
        }
    }
    pub const fn key(self) -> &'static str {
        match self {
            Self::Vanilla => "vanilla",
            Self::LessLagCore => "lesslag_core",
            Self::DoublesCore => "doubles_core",
            Self::LessLag => "lesslag",
            Self::LessLagUltra => "llultra",
            Self::LessLagDoubles => "lldoubles",
        }
    }
    pub const fn label(self) -> &'static str {
        match self {
            Self::Vanilla => "Vanilla",
            Self::LessLagCore => "LessLag core",
            Self::DoublesCore => "Doubles core",
            Self::LessLag => "LessLag",
            Self::LessLagUltra => "LLUltra",
            Self::LessLagDoubles => "LLDoubles",
        }
    }
    pub const fn immediate(self) -> bool {
        matches!(self, Self::LessLagUltra)
    }
    pub const fn render_opts(self) -> bool {
        matches!(
            self,
            Self::LessLag | Self::LessLagUltra | Self::LessLagDoubles
        )
    }
    pub const fn textures(self) -> i32 {
        match self {
            Self::LessLagCore | Self::LessLag | Self::LessLagUltra => 2,
            Self::Vanilla | Self::DoublesCore | Self::LessLagDoubles => 3,
        }
    }
}

/// Explicit platform override. This is not emulator detection.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u8)]
pub enum Platform {
    #[default]
    Console = 0,
    Emulator = 1,
}

impl Platform {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Console => "console",
            Self::Emulator => "emulator",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Config {
    /// -1 means Auto; explicit values must be in 0..=25.
    pub input_buffer: i8,
    /// Saved manual profile. Auto does not overwrite this when the scene changes.
    /// Vanilla, LessLag, LLUltra, and LLDoubles may change live after the window
    /// count is known. Legacy core modes still apply on the next start.
    pub render_mode: RenderMode,
    /// Fork Auto. Absent from an older file that already saved `render_mode`,
    /// so that explicit choice stays manual. A file with neither key defaults on.
    pub auto_profile: bool,
    /// Honest console/emulator override. Default console. No text-base heuristic.
    pub platform: Platform,
    /// Saved next-connection preference. The default and a missing key are on.
    /// An explicit true or false is kept. A live session latches the value at
    /// its first inverse request until session cleanup.
    pub stealth: bool,
    /// Enable Deluxe diagnostic files. Settings persistence is independent.
    pub logging: bool,
    /// Display privacy. Default and a missing key are off. It does not change packets.
    pub streamer: bool,
    /// 0.5.2 experiment: moves that lower the internal resolution while their
    /// status is active (`none`, `all`, or catalog names). Default none.
    pub drs_moves: MoveSet,
    /// 0.5.2 experiment: lower the resolution one level after
    /// `drs_adaptive_trigger_frames` consecutive presents slower than
    /// `drs_adaptive_threshold_ms`, restore after `drs_adaptive_release_frames`
    /// presents within budget. Default off, 17.5 ms, 6 and 90.
    pub drs_adaptive: AdaptiveSettings,
    /// 0.5.3 experiment: the internal resolution console LLUltra renders at
    /// (`576`, the fork's choice and the default, `720`, or since 0.5.6 the
    /// native `1080`). Dynamic resolution still steps down from it. Emulator
    /// profiles ignore it. Manual console LLUltra cycles it forward with the
    /// same L+R+X chord Vanilla+ uses elsewhere; profile navigation does not.
    pub ultra_resolution: UltraResolution,
    /// 0.5.3: window pages the chord cycle skips (`hide_pages`), so a
    /// measurement session reaches a plugin's own page in one tap. Default
    /// none. The Window Options rows toggle them live; Settings itself is
    /// always in the cycle.
    pub hide_pages: HiddenPages,
    /// 0.10.0: own pages hidden one by one (`hide_plugin_pages`), by plugin
    /// id. Each own page has its own Window Options row; see
    /// [`Config::own_page_hidden`]. The runtime keeps it out of the settings
    /// game hooks read, so it is the empty set there.
    pub plugin_pages: PluginPages,
    /// 0.5.3: how the window shows frame time (`perf_view`): the plot, or a
    /// number only (less draw work while measuring). Default graph.
    pub perf_view: PerfView,
    /// 0.5.3: present the acquired image at the flush that submitted it
    /// (`early_present`, the 0.4.0 character-select fix for the two-image
    /// profiles). `false` keeps the game's own present order everywhere, as
    /// upstream does. Default true. Read at start.
    pub early_present: bool,
    /// 0.5.3: the dispatcher idle-backoff hook (`dispatcher_backoff`). `false`
    /// leaves the hook installed but asleep: the game spins as upstream does.
    /// Default true. Read at start; the `DISABLE_BACKOFF` flag still skips
    /// the install entirely.
    pub dispatcher_backoff: bool,
    /// 0.5.6: Vanilla+ (`vanilla_plus`). Vanilla keeps the game's three-image
    /// ring but presents the acquired image at the flush that carried its last
    /// submission, one CPU update earlier than the game does, like the
    /// render-opts profiles have since 0.4.0. Default true, so the shipped
    /// default mode is Vanilla+. Live: the L+R+X chord toggles it, except while
    /// manual console LLUltra is selected, where that chord cycles
    /// `ultra_resolution` instead. The NetProfile row, the strip and the native
    /// banner show `Vanilla+`. The peer exchange still announces Vanilla; the
    /// ring shape is unchanged.
    /// `early_present=false` still turns every early present off.
    pub vanilla_plus: bool,
    /// 0.6.0: the dim chord hint line under the Settings and Window tables
    /// (`hints`). Default true; the Window page's Hints row toggles it.
    pub hints: bool,
    /// 0.8.1: when Horizon-OC may apply Smash's saved profile (`hoc_oc`).
    /// `always` (default, and a missing key) is Horizon-OC's own behavior;
    /// `online` holds the profile back outside an online session through the
    /// game-aware hoc-clk fork. Written only when `online`, so a file that
    /// never chose it still loads in a build without the key. L+R+X on the
    /// You line's OC clock toggles it while the fork answers (0.9.0; ZR+L3
    /// in 0.8.1).
    pub hoc_oc: OcMode,
    /// 0.10.5: the developer Debug view (`debug_view`, `on` or `off`). Default
    /// off: L+R+Plus and L+R+Minus then do nothing in Deluxe, so they leave
    /// TrainingRooms' Minus menu shortcut, the game's Plus pause and the
    /// replay Quit (L+R+A+Plus) alone. Written only when `on`, so a file that
    /// never chose it still loads in a build without the key.
    pub debug_view: bool,
}

/// Pages left out of the window cycle (`hide_pages=none` or a comma list of
/// `plugins`, `own_pages`, `performance`). Settings is always in the cycle;
/// Debug keeps its own chord.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HiddenPages {
    /// The shared Plugins page.
    pub plugins: bool,
    /// Every plugin's own page at once. Since 0.10.0 no row sets it: a file
    /// that has it keeps every own page hidden until one own page's row is
    /// edited, which replaces it with one `hide_plugin_pages` id per page.
    pub own_pages: bool,
    pub performance: bool,
}

/// Own pages left out of the window cycle one by one (`hide_plugin_pages`,
/// 0.10.0): a comma list of plugin ids, sorted and without duplicates. An id
/// whose plugin is not installed is kept, so the page stays hidden when the
/// plugin returns. Fixed capacity (0.10.7: the window edits it inside the
/// present hook): [`PAGE_IDS_MAX`] ids of at most the ABI's id length; a file
/// that lists more fails to parse, and an edit past it is dropped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PluginPages(crate::fixed::FixedVec<PageId, PAGE_IDS_MAX>);

/// Own pages `hide_plugin_pages` can name: every registered plugin's, and as
/// many again for plugins not installed now.
pub const PAGE_IDS_MAX: usize = 2 * deluxe_plugin_abi::MAX_PLUGINS;
pub type PageId = crate::fixed::FixedStr<{ deluxe_plugin_abi::MAX_ID_LEN }>;

impl PluginPages {
    pub const EMPTY: Self = Self(crate::fixed::FixedVec::new());

    pub fn contains(&self, id: &str) -> bool {
        self.0.binary_search_by(|entry| entry.as_str().cmp(id)).is_ok()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// A plugin whose id is `none` cannot be listed: the key would read as
    /// the empty list. `false` when the id is too long or the list is full.
    fn insert(&mut self, id: &str) -> bool {
        if id == "none" {
            return true;
        }
        if id.len() > deluxe_plugin_abi::MAX_ID_LEN || self.0.len() == PAGE_IDS_MAX {
            return self.contains(id);
        }
        if let Err(at) = self.0.binary_search_by(|entry| entry.as_str().cmp(id)) {
            self.0.push(PageId::from(id));
            self.0[at..].rotate_right(1);
        }
        true
    }

    fn remove(&mut self, id: &str) {
        if let Ok(at) = self.0.binary_search_by(|entry| entry.as_str().cmp(id)) {
            self.0[at..].rotate_left(1);
            self.0.pop();
        }
    }

    /// `none` or a comma list of plugin ids (the plugin API's id rule), each
    /// at most once.
    fn parse(value: &str) -> Option<Self> {
        let mut pages = Self::EMPTY;
        if value == "none" {
            return Some(pages);
        }
        for id in value.split(',').map(str::trim) {
            if id == "none" || !deluxe_plugin_abi::valid_id(id.as_bytes()) || pages.contains(id) {
                return None;
            }
            if !pages.insert(id) {
                return None;
            }
        }
        Some(pages)
    }

    pub fn key(&self) -> String {
        if self.0.is_empty() {
            "none".to_owned()
        } else {
            self.0.iter().map(PageId::as_str).collect::<Vec<_>>().join(",")
        }
    }
}

impl HiddenPages {
    pub const NONE: Self = Self {
        plugins: false,
        own_pages: false,
        performance: false,
    };

    fn parse(value: &str) -> Option<Self> {
        if value == "none" {
            return Some(Self::NONE);
        }
        let mut pages = Self::NONE;
        for name in value.split(',') {
            match name.trim() {
                "plugins" if !pages.plugins => pages.plugins = true,
                "own_pages" if !pages.own_pages => pages.own_pages = true,
                "performance" if !pages.performance => pages.performance = true,
                _ => return None,
            }
        }
        Some(pages)
    }

    pub fn key(self) -> String {
        let names: Vec<&str> = [
            (self.plugins, "plugins"),
            (self.own_pages, "own_pages"),
            (self.performance, "performance"),
        ]
        .into_iter()
        .filter_map(|(hidden, name)| hidden.then_some(name))
        .collect();
        if names.is_empty() {
            "none".to_owned()
        } else {
            names.join(",")
        }
    }
}

/// Frame-time presentation in the window (`perf_view`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PerfView {
    #[default]
    Graph,
    Number,
}

impl PerfView {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Graph => "graph",
            Self::Number => "number",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "graph" => Self::Graph,
            "number" => Self::Number,
            _ => return None,
        })
    }

    /// Settings-row label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Graph => "Graph",
            Self::Number => "Number",
        }
    }

    /// Left or Right swaps the two.
    pub const fn cycle(self) -> Self {
        match self {
            Self::Graph => Self::Number,
            Self::Number => Self::Graph,
        }
    }
}

/// Settings-row value of a page toggle.
pub const fn page_label(hidden: bool) -> &'static str {
    if hidden {
        "Hidden"
    } else {
        "Shown"
    }
}

/// Label for a boolean setting.
pub const fn on_off(on: bool) -> &'static str {
    if on {
        "On"
    } else {
        "Off"
    }
}

/// Console LLUltra base resolution (`ultra_resolution`). `1080` (0.5.6) is
/// the game's native level: LLUltra then renders full size and only the
/// dynamic-resolution triggers step it down. The operator's console with
/// Horizon OC held 60 at 720p (2026-10-18), hence the native option.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UltraResolution {
    P1080,
    P720,
    #[default]
    P576,
}

impl UltraResolution {
    pub const fn key(self) -> &'static str {
        match self {
            Self::P1080 => "1080",
            Self::P720 => "720",
            Self::P576 => "576",
        }
    }

    pub const fn level(self) -> crate::resolution::Level {
        match self {
            Self::P1080 => crate::resolution::Level::P1080,
            Self::P720 => crate::resolution::Level::P720,
            Self::P576 => crate::resolution::Level::P576,
        }
    }

    fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "1080" => Self::P1080,
            "720" => Self::P720,
            "576" => Self::P576,
            _ => return None,
        })
    }

    /// Explicit resolution label for diagnostics.
    pub const fn label(self) -> &'static str {
        match self {
            Self::P1080 => "1080p",
            Self::P720 => "720p",
            Self::P576 => "576p",
        }
    }

    /// Local console NetProfile label; the stored mode and wire bits stay Ultra.
    pub const fn profile_label(self) -> &'static str {
        match self {
            Self::P576 => "LLUltra",
            Self::P720 => "LLUltra+",
            Self::P1080 => "LLUltra++",
        }
    }

    /// Right walks 576p → 720p → 1080p → 576p; Left walks it backwards.
    pub const fn cycle(self, direction: i8) -> Self {
        if direction < 0 {
            match self {
                Self::P576 => Self::P1080,
                Self::P720 => Self::P576,
                Self::P1080 => Self::P720,
            }
        } else {
            match self {
                Self::P576 => Self::P720,
                Self::P720 => Self::P1080,
                Self::P1080 => Self::P576,
            }
        }
    }

    /// Stable byte for the runtime's atomic (0 = 576, 1 = 720, 2 = 1080).
    pub const fn to_byte(self) -> u8 {
        match self {
            Self::P576 => 0,
            Self::P720 => 1,
            Self::P1080 => 2,
        }
    }

    pub const fn from_byte(value: u8) -> Self {
        match value {
            1 => Self::P720,
            2 => Self::P1080,
            _ => Self::P576,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            input_buffer: -1,
            render_mode: RenderMode::Vanilla,
            auto_profile: true,
            platform: Platform::Console,
            stealth: true,
            logging: true,
            streamer: false,
            drs_moves: MoveSet::NONE,
            drs_adaptive: AdaptiveSettings::default(),
            ultra_resolution: UltraResolution::P576,
            hide_pages: HiddenPages::NONE,
            plugin_pages: PluginPages::EMPTY,
            perf_view: PerfView::Graph,
            early_present: true,
            dispatcher_backoff: true,
            vanilla_plus: true,
            hints: true,
            hoc_oc: OcMode::Always,
            debug_view: false,
        }
    }
}

fn parse_count<T: TryFrom<u32>>(value: &str, max: u32, message: &str) -> Result<T, String> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(message.to_owned());
    }
    value
        .parse::<u32>()
        .ok()
        .filter(|count| (1..=max).contains(count))
        .and_then(|count| T::try_from(count).ok())
        .ok_or_else(|| message.to_owned())
}

/// The fixed slot of each current key: duplicate detection in [`parse`] and
/// the bit in [`changed_keys`].
fn key_slot(key: &str) -> Option<usize> {
    Some(match key {
        "version" => 0,
        "input_buffer" => 1,
        "render_mode" => 2,
        "auto_profile" => 3,
        "platform" => 4,
        "stealth" => 5,
        "streamer" => 6,
        "drs_moves" => 7,
        "drs_adaptive" => 8,
        "drs_adaptive_threshold_ms" => 9,
        "drs_adaptive_trigger_frames" => 10,
        "drs_adaptive_release_frames" => 11,
        "ultra_resolution" => 12,
        "hide_pages" => 13,
        "perf_view" => 14,
        "early_present" => 15,
        "dispatcher_backoff" => 16,
        "vanilla_plus" => 17,
        "hints" => 18,
        "hoc_oc" => 19,
        "hide_plugin_pages" => 20,
        "debug_view" => 21,
        "logging" => 22,
        _ => return None,
    })
}

/// Bit `slot` for every key whose `key=value` line differs between two
/// serialized configs, including a line only one of them has (0.9.0). Code 24
/// carries it, so a log says which setting a save changed.
pub fn changed_keys(previous: &str, next: &str) -> u64 {
    fn lines(text: &str) -> Vec<(&str, &str)> {
        text.lines()
            .filter_map(|line| line.split_once('='))
            .collect()
    }
    let (before, after) = (lines(previous), lines(next));
    before
        .iter()
        .filter(|line| !after.contains(line))
        .chain(after.iter().filter(|line| !before.contains(line)))
        .filter_map(|(key, _)| key_slot(key))
        .fold(0, |mask, slot| mask | 1 << slot)
}

pub fn parse(text: &str) -> Result<Config, String> {
    let mut config = Config::default();
    let mut seen = [false; 23];
    for (index, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        let error = |message: &str| format!("line {}: {message}", index + 1);
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| error("expected key=value"))?;
        let key = key.trim();
        let value = value.trim();
        // Legacy keys: an unknown key would reset this file. FX moved to
        // ssbu_fx_control/config.ini in 0.5.0; `peer_observer` and `fps_boost`
        // were removed on 2026-10-17 and existing cards still carry the lines.
        if matches!(
            key,
            "effects" | "effects_scope" | "peer_observer" | "fps_boost"
        ) {
            continue;
        }
        let Some(slot) = key_slot(key) else {
            return Err(error(&format!("unknown key '{key}'")));
        };
        if seen[slot] {
            return Err(error(&format!("duplicate key '{key}'")));
        }
        seen[slot] = true;
        match key {
            "version" if value != "1" => return Err(error("unsupported version; expected 1")),
            "version" => {}
            "render_mode" => {
                config.render_mode = match value {
                    "vanilla" => RenderMode::Vanilla,
                    "lesslag_core" => RenderMode::LessLagCore,
                    "lesslag" => RenderMode::LessLag,
                    "llultra" => RenderMode::LessLagUltra,
                    "lldoubles" => RenderMode::LessLagDoubles,
                    "doubles_core" => RenderMode::DoublesCore,
                    _ => {
                        return Err(error(
                            "render_mode must be vanilla, lesslag, llultra, lldoubles, lesslag_core or doubles_core",
                        ))
                    }
                };
            }
            "auto_profile" => {
                config.auto_profile = match value {
                    "true" => true,
                    "false" => false,
                    _ => return Err(error("auto_profile must be true or false")),
                };
            }
            "platform" => {
                config.platform = match value {
                    "console" => Platform::Console,
                    "emulator" => Platform::Emulator,
                    _ => return Err(error("platform must be console or emulator")),
                };
            }
            "stealth" => {
                config.stealth = match value {
                    "true" => true,
                    "false" => false,
                    _ => return Err(error("stealth must be true or false")),
                };
            }
            "logging" => {
                config.logging = match value {
                    "on" => true,
                    "off" => false,
                    _ => return Err(error("logging must be on or off")),
                };
            }
            "streamer" => {
                config.streamer = match value {
                    "true" => true,
                    "false" => false,
                    _ => return Err(error("streamer must be true or false")),
                };
            }
            "drs_moves" => {
                config.drs_moves = MoveSet::parse(value).map_err(|message| error(&message))?;
            }
            "drs_adaptive" => {
                config.drs_adaptive.enabled = match value {
                    "true" => true,
                    "false" => false,
                    _ => return Err(error("drs_adaptive must be true or false")),
                };
            }
            "drs_adaptive_threshold_ms" => {
                config.drs_adaptive.threshold_hundredths_ms =
                    parse_threshold(value).map_err(|message| error(&message))?;
            }
            "drs_adaptive_trigger_frames" => {
                config.drs_adaptive.trigger_frames = parse_count(
                    value,
                    u32::from(TRIGGER_FRAMES_MAX),
                    "drs_adaptive_trigger_frames must be an integer from 1 to 60",
                )
                .map_err(|message| error(&message))?;
            }
            "drs_adaptive_release_frames" => {
                config.drs_adaptive.release_frames = parse_count(
                    value,
                    u32::from(RELEASE_FRAMES_MAX),
                    "drs_adaptive_release_frames must be an integer from 1 to 600",
                )
                .map_err(|message| error(&message))?;
            }
            "ultra_resolution" => {
                config.ultra_resolution = UltraResolution::parse(value)
                    .ok_or_else(|| error("ultra_resolution must be 576, 720 or 1080"))?;
            }
            "hide_pages" => {
                config.hide_pages = HiddenPages::parse(value).ok_or_else(|| {
                    error("hide_pages must be none or a comma list of plugins, own_pages, performance")
                })?;
            }
            "hide_plugin_pages" => {
                config.plugin_pages = PluginPages::parse(value).ok_or_else(|| {
                    error("hide_plugin_pages must be none or a comma list of distinct plugin ids")
                })?;
            }
            "perf_view" => {
                config.perf_view = PerfView::parse(value)
                    .ok_or_else(|| error("perf_view must be graph or number"))?;
            }
            "early_present" => {
                config.early_present = match value {
                    "true" => true,
                    "false" => false,
                    _ => return Err(error("early_present must be true or false")),
                };
            }
            "dispatcher_backoff" => {
                config.dispatcher_backoff = match value {
                    "true" => true,
                    "false" => false,
                    _ => return Err(error("dispatcher_backoff must be true or false")),
                };
            }
            "vanilla_plus" => {
                config.vanilla_plus = match value {
                    "true" => true,
                    "false" => false,
                    _ => return Err(error("vanilla_plus must be true or false")),
                };
            }
            "hints" => {
                config.hints = match value {
                    "true" => true,
                    "false" => false,
                    _ => return Err(error("hints must be true or false")),
                };
            }
            "hoc_oc" => {
                config.hoc_oc =
                    OcMode::parse(value).ok_or_else(|| error("hoc_oc must be always or online"))?;
            }
            "debug_view" => {
                config.debug_view = match value {
                    "on" => true,
                    "off" => false,
                    _ => return Err(error("debug_view must be on or off")),
                };
            }
            "input_buffer" => {
                config.input_buffer = if value == "auto" {
                    -1
                } else {
                    // Decimal digits only: negative numbers and signs are not settings.
                    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
                        return Err(error(
                            "input_buffer must be auto or an integer from 0 to 25",
                        ));
                    }
                    value
                        .parse::<i8>()
                        .ok()
                        .filter(|value| (0..=25).contains(value))
                        .ok_or_else(|| {
                            error("input_buffer must be auto or an integer from 0 to 25")
                        })?
                };
            }
            _ => unreachable!(),
        }
    }
    if !seen[0] {
        return Err("missing version=1".to_owned());
    }
    // Older files always wrote render_mode and had no Auto key. Keep that
    // explicit profile manual. A file with neither key gets fork Auto.
    if !seen[3] {
        config.auto_profile = !seen[2];
    }
    Ok(config)
}

pub fn serialize(config: &Config) -> String {
    let input_buffer = if config.input_buffer == -1 {
        "auto".to_owned()
    } else {
        config.input_buffer.to_string()
    };
    let stealth = if config.stealth { "true" } else { "false" };
    let logging = if config.logging { "on" } else { "off" };
    let streamer = if config.streamer { "true" } else { "false" };
    let auto_profile = if config.auto_profile { "true" } else { "false" };
    let drs_adaptive = if config.drs_adaptive.enabled {
        "true"
    } else {
        "false"
    };
    let early_present = if config.early_present {
        "true"
    } else {
        "false"
    };
    let dispatcher_backoff = if config.dispatcher_backoff {
        "true"
    } else {
        "false"
    };
    let vanilla_plus = if config.vanilla_plus { "true" } else { "false" };
    let hints = if config.hints { "true" } else { "false" };
    // Only a chosen `online` is written: an older build rejects unknown keys.
    let hoc_oc = match config.hoc_oc {
        OcMode::Always => String::new(),
        mode => format!("hoc_oc={}\n", mode.key()),
    };
    // Written only while an own page is hidden by id, for the same reason.
    let plugin_pages = if config.plugin_pages.is_empty() {
        String::new()
    } else {
        format!("hide_plugin_pages={}\n", config.plugin_pages.key())
    };
    let mut text = format!(
        "# Online Deluxe settings\nversion=1\ninput_buffer={input_buffer}\nrender_mode={}\nauto_profile={auto_profile}\nplatform={}\nstealth={stealth}\nlogging={logging}\nstreamer={streamer}\ndrs_moves={}\ndrs_adaptive={drs_adaptive}\ndrs_adaptive_threshold_ms={}\ndrs_adaptive_trigger_frames={}\ndrs_adaptive_release_frames={}\nultra_resolution={}\nhide_pages={}\nperf_view={}\nearly_present={early_present}\ndispatcher_backoff={dispatcher_backoff}\nvanilla_plus={vanilla_plus}\nhints={hints}\n",
        config.render_mode.key(),
        config.platform.key(),
        config.drs_moves.serialize(),
        format_threshold(config.drs_adaptive.threshold_hundredths_ms),
        config.drs_adaptive.trigger_frames,
        config.drs_adaptive.release_frames,
        config.ultra_resolution.key(),
        config.hide_pages.key(),
        config.perf_view.key(),
    );
    text.push_str(&hoc_oc);
    text.push_str(&plugin_pages);
    // Written only when on, for the same reason as `hoc_oc` (0.10.5).
    if config.debug_view {
        text.push_str("debug_view=on\n");
    }
    text
}

impl Config {
    pub fn serialize(&self) -> String {
        serialize(self)
    }

    /// Whether plugin `id`'s own page is out of the window cycle: by its id
    /// in `hide_plugin_pages`, or by the all-pages `own_pages` entry of
    /// `hide_pages` that a file from before 0.10.0 may carry.
    pub fn own_page_hidden(&self, id: &str) -> bool {
        self.hide_pages.own_pages || self.plugin_pages.contains(id)
    }

    /// Shows or hides plugin `id`'s own page (its Window Options row). A set
    /// `own_pages` entry first becomes one id per own page in `registered`,
    /// so the other pages keep the state their rows showed.
    pub fn toggle_own_page(&mut self, id: &str, registered: &[&str]) {
        if self.hide_pages.own_pages {
            self.hide_pages.own_pages = false;
            for other in registered {
                self.plugin_pages.insert(other);
            }
        }
        if self.plugin_pages.contains(id) {
            self.plugin_pages.remove(id);
        } else {
            self.plugin_pages.insert(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimal_versioned_file_and_comments_keep_safe_defaults() {
        assert_eq!(
            parse(" # settings\n version = 1 # format\n").unwrap(),
            Config::default()
        );
        assert_eq!(Config::default().input_buffer, -1);
        assert!(Config::default().stealth);
        assert!(parse("version=1").unwrap().stealth);
        assert!(!parse("version=1\nstealth=false").unwrap().stealth);
        assert!(parse("version=1\nstealth=true").unwrap().stealth);
        assert!(!parse("version=1").unwrap().streamer);
        assert!(parse("version=1\nstreamer=true").unwrap().streamer);
        assert!(!parse("version=1\nstreamer=false").unwrap().streamer);
        let enabled = Config {
            streamer: true,
            ..Config::default()
        };
        assert_eq!(parse(&enabled.serialize()).unwrap(), enabled);
    }

    #[test]
    fn vanilla_plus_defaults_on_round_trips_and_rejects_other_values() {
        // 0.5.6: a file from an older build has no key and gets the default.
        assert!(Config::default().vanilla_plus);
        assert!(parse("version=1").unwrap().vanilla_plus);
        assert!(parse("version=1\nvanilla_plus=true").unwrap().vanilla_plus);
        assert!(!parse("version=1\nvanilla_plus=false").unwrap().vanilla_plus);
        let off = Config {
            vanilla_plus: false,
            ..Config::default()
        };
        assert_eq!(parse(&off.serialize()).unwrap(), off);
        assert!(off.serialize().contains("\nvanilla_plus=false\n"));
        assert_eq!(
            parse("version=1\nvanilla_plus=on").unwrap_err(),
            "line 2: vanilla_plus must be true or false"
        );
        assert_eq!(
            parse("version=1\nvanilla_plus=true\nvanilla_plus=true").unwrap_err(),
            "line 3: duplicate key 'vanilla_plus'"
        );
    }

    #[test]
    fn logging_labels_match_the_setting() {
        assert_eq!(on_off(Config::default().logging), "On");
        assert_eq!(on_off(false), "Off");
    }

    #[test]
    fn logging_round_trips_and_defaults_on() {
        assert!(parse("version=1").unwrap().logging);
        for (value, enabled) in [("on", true), ("off", false)] {
            let config = parse(&format!("version=1\nlogging={value}")).unwrap();
            assert_eq!(config.logging, enabled);
            assert_eq!(parse(&config.serialize()).unwrap(), config);
        }
        assert!(parse("version=1\nlogging=false").is_err());
        assert!(parse("version=1\nlogging=on\nlogging=off").is_err());
    }

    #[test]
    fn saved_settings_round_trip_at_every_buffer_boundary() {
        for input_buffer in [-1, 0, 25] {
            let config = Config {
                input_buffer,
                render_mode: RenderMode::Vanilla,
                auto_profile: true,
                platform: Platform::Console,
                stealth: false,
                logging: false,
                streamer: false,
                drs_moves: MoveSet::NONE,
                drs_adaptive: AdaptiveSettings::default(),
                ultra_resolution: UltraResolution::P576,
                hide_pages: HiddenPages::NONE,
                plugin_pages: PluginPages::EMPTY,
                perf_view: PerfView::Graph,
                early_present: true,
                dispatcher_backoff: true,
                vanilla_plus: true,
                hints: true,
                hoc_oc: OcMode::Always,
                debug_view: false,
            };
            assert_eq!(parse(&config.serialize()).unwrap(), config);
        }
    }

    #[test]
    fn hoc_oc_defaults_to_always_and_is_written_only_when_online() {
        // 0.8.1: a file from an older build has no key and keeps Horizon-OC's
        // own behavior; a default save stays loadable by those builds.
        assert_eq!(Config::default().hoc_oc, OcMode::Always);
        assert_eq!(parse("version=1").unwrap().hoc_oc, OcMode::Always);
        assert_eq!(
            parse("version=1\nhoc_oc=online").unwrap().hoc_oc,
            OcMode::Online
        );
        assert_eq!(
            parse("version=1\nhoc_oc=always").unwrap().hoc_oc,
            OcMode::Always
        );
        assert!(!Config::default().serialize().contains("hoc_oc"));
        let online = Config {
            hoc_oc: OcMode::Online,
            ..Config::default()
        };
        assert!(online.serialize().ends_with("\nhints=true\nhoc_oc=online\n"));
        assert_eq!(parse(&online.serialize()).unwrap(), online);
        assert_eq!(
            parse("version=1\nhoc_oc=on").unwrap_err(),
            "line 2: hoc_oc must be always or online"
        );
        assert_eq!(
            parse("version=1\nhoc_oc=online\nhoc_oc=always").unwrap_err(),
            "line 3: duplicate key 'hoc_oc'"
        );
    }

    #[test]
    fn debug_view_defaults_off_and_is_written_only_when_on() {
        // 0.10.5: off by default, so L+R+Plus/Minus leave TrainingRooms' menu
        // shortcut, the pause and the replay Quit alone; a default save stays
        // loadable by older builds, which reject unknown keys.
        assert!(!Config::default().debug_view);
        assert!(!parse("version=1").unwrap().debug_view);
        assert!(parse("version=1\ndebug_view=on").unwrap().debug_view);
        assert!(!parse("version=1\ndebug_view=off").unwrap().debug_view);
        assert!(!Config::default().serialize().contains("debug_view"));
        assert!(!parse("version=1\ndebug_view=off")
            .unwrap()
            .serialize()
            .contains("debug_view"));
        let on = Config {
            debug_view: true,
            ..Config::default()
        };
        assert!(on.serialize().ends_with("\nhints=true\ndebug_view=on\n"));
        assert_eq!(parse(&on.serialize()).unwrap(), on);
        assert_eq!(changed_keys(&Config::default().serialize(), &on.serialize()), 1 << 21);
        assert_eq!(
            parse("version=1\ndebug_view=true").unwrap_err(),
            "line 2: debug_view must be on or off"
        );
        assert_eq!(
            parse("version=1\ndebug_view=on\ndebug_view=off").unwrap_err(),
            "line 3: duplicate key 'debug_view'"
        );
    }

    #[test]
    fn changed_keys_names_each_setting_a_save_changed() {
        let base = Config {
            hoc_oc: OcMode::Online,
            ..Config::default()
        };
        let text = base.serialize();
        assert_eq!(changed_keys(&text, &text), 0);
        let vanilla_plus = Config {
            vanilla_plus: !base.vanilla_plus,
            ..base
        };
        assert_eq!(changed_keys(&text, &vanilla_plus.serialize()), 1 << 17);
        // Back to always drops the hoc_oc line; that still counts.
        let always = Config {
            hoc_oc: OcMode::Always,
            ..vanilla_plus
        };
        assert_eq!(changed_keys(&text, &always.serialize()), 1 << 17 | 1 << 19);
    }

    #[test]
    fn hints_default_on_round_trip_and_reject_other_values() {
        // 0.6.0: a file from an older build has no key and keeps the hint line.
        assert!(Config::default().hints);
        assert!(parse("version=1").unwrap().hints);
        assert!(parse("version=1\nhints=true").unwrap().hints);
        assert!(!parse("version=1\nhints=false").unwrap().hints);
        let off = Config {
            hints: false,
            ..Config::default()
        };
        assert_eq!(parse(&off.serialize()).unwrap(), off);
        assert!(off.serialize().contains("\nhints=false\n"));
        assert!(Config::default().serialize().ends_with("\nhints=true\n"));
        assert_eq!(
            parse("version=1\nhints=yes").unwrap_err(),
            "line 2: hints must be true or false"
        );
        assert_eq!(
            parse("version=1\nhints=true\nhints=false").unwrap_err(),
            "line 3: duplicate key 'hints'"
        );
    }

    #[test]
    fn early_present_and_dispatcher_backoff_default_on_round_trip_and_reject_bad_values() {
        let defaults = parse("version=1").unwrap();
        assert!(defaults.early_present && defaults.dispatcher_backoff);
        let written = defaults.serialize();
        assert!(written.contains("early_present=true\n"));
        assert!(written.contains("dispatcher_backoff=true\n"));
        let upstream = parse("version=1\nearly_present=false\ndispatcher_backoff=false").unwrap();
        assert!(!upstream.early_present && !upstream.dispatcher_backoff);
        assert_eq!(parse(&upstream.serialize()).unwrap(), upstream);
        let mixed = parse("version=1\nearly_present=false").unwrap();
        assert!(!mixed.early_present && mixed.dispatcher_backoff);
        for bad in [
            "version=1\nearly_present=off",
            "version=1\ndispatcher_backoff=1",
            "version=1\nearly_present=true\nearly_present=false",
        ] {
            assert!(parse(bad).is_err(), "{bad:?} accepted");
        }
    }

    #[test]
    fn hide_pages_defaults_to_none_round_trips_and_rejects_other_values() {
        let defaults = parse("version=1").unwrap();
        assert_eq!(defaults.hide_pages, HiddenPages::NONE);
        assert!(defaults.serialize().contains("hide_pages=none\n"));
        for (value, plugins, own_pages, performance) in [
            ("none", false, false, false),
            ("plugins", true, false, false),
            ("own_pages", false, true, false),
            ("performance", false, false, true),
            ("plugins,performance", true, false, true),
            ("performance, plugins", true, false, true),
            ("plugins,own_pages,performance", true, true, true),
        ] {
            let config = parse(&format!("version=1\nhide_pages={value}")).unwrap();
            assert_eq!(
                config.hide_pages,
                HiddenPages {
                    plugins,
                    own_pages,
                    performance
                },
                "{value}"
            );
            assert_eq!(parse(&config.serialize()).unwrap(), config);
        }
        assert_eq!(
            HiddenPages {
                plugins: true,
                own_pages: true,
                performance: true
            }
            .key(),
            "plugins,own_pages,performance"
        );
        for bad in [
            "",
            "settings",
            "plugins,plugins",
            "plugins,none",
            "all",
            "true",
            "fx_control",
        ] {
            assert!(
                parse(&format!("version=1\nhide_pages={bad}")).is_err(),
                "{bad:?} accepted"
            );
        }
        assert!(parse("version=1\nhide_pages=none\nhide_pages=plugins").is_err());
        assert_eq!(page_label(true), "Hidden");
        assert_eq!(page_label(false), "Shown");
    }

    #[test]
    fn hide_plugin_pages_is_sorted_written_only_when_set_and_rejects_bad_ids() {
        // 0.10.0. The default file is unchanged, so an older build still loads it.
        let defaults = parse("version=1").unwrap();
        assert!(defaults.plugin_pages.is_empty());
        assert!(!defaults.serialize().contains("hide_plugin_pages"));
        assert_eq!(parse("version=1\nhide_plugin_pages=none").unwrap(), defaults);
        let config = parse("version=1\nhide_plugin_pages=ssbu_cpu_pilot, fx_control").unwrap();
        assert_eq!(config.plugin_pages.key(), "fx_control,ssbu_cpu_pilot");
        assert!(config.own_page_hidden("fx_control") && config.own_page_hidden("ssbu_cpu_pilot"));
        assert!(!config.own_page_hidden("record"));
        assert!(config
            .serialize()
            .ends_with("\nhints=true\nhide_plugin_pages=fx_control,ssbu_cpu_pilot\n"));
        assert_eq!(parse(&config.serialize()).unwrap(), config);
        // After hoc_oc, which is also written only when set.
        let both = Config {
            hoc_oc: OcMode::Online,
            ..config
        };
        assert!(both
            .serialize()
            .ends_with("\nhoc_oc=online\nhide_plugin_pages=fx_control,ssbu_cpu_pilot\n"));
        assert_eq!(parse(&both.serialize()).unwrap(), both);
        assert_eq!(
            changed_keys(&defaults.serialize(), &config.serialize()),
            1 << 20
        );
        for bad in [
            "",
            "fx_control,fx_control",
            "fx_control,",
            "fx control",
            "fx_control,none",
            &"a".repeat(deluxe_plugin_abi::MAX_ID_LEN + 1),
        ] {
            assert!(
                parse(&format!("version=1\nhide_plugin_pages={bad}")).is_err(),
                "{bad:?} accepted"
            );
        }
        assert!(parse("version=1\nhide_plugin_pages=a\nhide_plugin_pages=b").is_err());
        // The all-pages entry hides every own page; a toggle replaces it.
        let mut legacy = parse("version=1\nhide_pages=plugins,own_pages,performance").unwrap();
        assert!(legacy.own_page_hidden("anything"));
        legacy.toggle_own_page("ssbu_cpu_pilot", &["fx_control", "ssbu_cpu_pilot"]);
        assert_eq!(legacy.hide_pages.key(), "plugins,performance");
        assert_eq!(legacy.plugin_pages.key(), "fx_control");
        legacy.toggle_own_page("ssbu_cpu_pilot", &["fx_control", "ssbu_cpu_pilot"]);
        assert_eq!(legacy.plugin_pages.key(), "fx_control,ssbu_cpu_pilot");
        // An id that is not registered now is kept.
        let mut kept = parse("version=1\nhide_plugin_pages=gone").unwrap();
        kept.toggle_own_page("fx_control", &["fx_control"]);
        assert_eq!(kept.plugin_pages.key(), "fx_control,gone");
    }

    #[test]
    fn perf_view_defaults_to_graph_round_trips_and_rejects_other_values() {
        let defaults = parse("version=1").unwrap();
        assert_eq!(defaults.perf_view, PerfView::Graph);
        assert!(defaults.serialize().contains("perf_view=graph\n"));
        let number = parse("version=1\nperf_view=number").unwrap();
        assert_eq!(number.perf_view, PerfView::Number);
        assert_eq!(parse(&number.serialize()).unwrap(), number);
        assert_eq!(PerfView::Graph.cycle(), PerfView::Number);
        assert_eq!(PerfView::Number.cycle(), PerfView::Graph);
        assert_eq!(PerfView::Graph.label(), "Graph");
        assert_eq!(PerfView::Number.label(), "Number");
        for bad in ["", "plot", "Graph", "true", "0"] {
            assert!(
                parse(&format!("version=1\nperf_view={bad}")).is_err(),
                "{bad:?} accepted"
            );
        }
        assert!(parse("version=1\nperf_view=graph\nperf_view=number").is_err());
    }

    #[test]
    fn ultra_resolution_defaults_to_576_round_trips_and_rejects_other_values() {
        let defaults = parse("version=1").unwrap();
        assert_eq!(defaults.ultra_resolution, UltraResolution::P576);
        assert_eq!(
            defaults.ultra_resolution.level(),
            crate::resolution::Level::P576
        );
        assert!(defaults.serialize().contains("ultra_resolution=576\n"));
        for (value, expected, level) in [
            (
                "1080",
                UltraResolution::P1080,
                crate::resolution::Level::P1080,
            ),
            ("720", UltraResolution::P720, crate::resolution::Level::P720),
            ("576", UltraResolution::P576, crate::resolution::Level::P576),
        ] {
            let config = parse(&format!("version=1\nultra_resolution={value}")).unwrap();
            assert_eq!(config.ultra_resolution, expected);
            assert_eq!(config.ultra_resolution.level(), level);
            assert_eq!(parse(&config.serialize()).unwrap(), config);
            assert_eq!(UltraResolution::from_byte(expected.to_byte()), expected);
        }
        // The Settings row walks 576p → 720p → 1080p and back (0.5.6).
        assert_eq!(UltraResolution::P576.cycle(1), UltraResolution::P720);
        assert_eq!(UltraResolution::P720.cycle(1), UltraResolution::P1080);
        assert_eq!(UltraResolution::P1080.cycle(1), UltraResolution::P576);
        assert_eq!(UltraResolution::P576.cycle(-1), UltraResolution::P1080);
        assert_eq!(UltraResolution::P1080.cycle(-1), UltraResolution::P720);
        assert_eq!(UltraResolution::P720.cycle(-1), UltraResolution::P576);
        assert_eq!(UltraResolution::P576.label(), "576p");
        assert_eq!(UltraResolution::P720.label(), "720p");
        assert_eq!(UltraResolution::P1080.label(), "1080p");
        for bad in ["900", "480", "720p", "1080p", "", "true"] {
            assert!(
                parse(&format!("version=1\nultra_resolution={bad}")).is_err(),
                "{bad:?} accepted"
            );
        }
        assert!(parse("version=1\nultra_resolution=720\nultra_resolution=576").is_err());
    }

    #[test]
    fn drs_experiment_keys_default_off_round_trip_and_reject_bad_values() {
        let defaults = parse("version=1").unwrap();
        assert_eq!(defaults.drs_moves, MoveSet::NONE);
        assert_eq!(defaults.drs_adaptive, AdaptiveSettings::default());
        assert!(!defaults.drs_adaptive.enabled);
        let written = defaults.serialize();
        assert!(written.contains("drs_moves=none"));
        assert!(written.contains("drs_adaptive=false"));
        assert!(written.contains("drs_adaptive_threshold_ms=17.5"));
        assert!(written.contains("drs_adaptive_trigger_frames=6"));
        assert!(written.contains("drs_adaptive_release_frames=90"));
        let tuned = parse(
            "version=1\ndrs_moves=pyra_side_b,kirby_hammer\ndrs_adaptive=true\ndrs_adaptive_threshold_ms=16.9\ndrs_adaptive_trigger_frames=4\ndrs_adaptive_release_frames=120",
        )
        .unwrap();
        assert_eq!(
            tuned.drs_moves,
            MoveSet::parse("pyra_side_b,kirby_hammer").unwrap()
        );
        assert_eq!(
            tuned.drs_adaptive,
            AdaptiveSettings {
                enabled: true,
                threshold_hundredths_ms: 1690,
                trigger_frames: 4,
                release_frames: 120,
            }
        );
        assert_eq!(parse(&tuned.serialize()).unwrap(), tuned);
        let all = parse("version=1\ndrs_moves=all").unwrap();
        assert_eq!(all.drs_moves, MoveSet::all());
        assert_eq!(parse(&all.serialize()).unwrap(), all);
        for text in [
            "version=1\ndrs_moves=pyra_side_b,unknown_move",
            "version=1\ndrs_adaptive=yes",
            "version=1\ndrs_adaptive=true\ndrs_adaptive=false",
            "version=1\ndrs_adaptive_threshold_ms=9",
            "version=1\ndrs_adaptive_threshold_ms=17.555",
            "version=1\ndrs_adaptive_threshold_ms=abc",
            "version=1\ndrs_adaptive_trigger_frames=0",
            "version=1\ndrs_adaptive_trigger_frames=61",
            "version=1\ndrs_adaptive_release_frames=0",
            "version=1\ndrs_adaptive_release_frames=601",
            "version=1\ndrs_adaptive_release_frames=-5",
        ] {
            assert!(parse(text).is_err(), "accepted {text:?}");
        }
    }

    #[test]
    fn renderer_selection_is_explicit_and_round_trips() {
        for render_mode in [
            RenderMode::Vanilla,
            RenderMode::LessLagCore,
            RenderMode::DoublesCore,
            RenderMode::LessLag,
            RenderMode::LessLagUltra,
            RenderMode::LessLagDoubles,
        ] {
            let config = Config {
                render_mode,
                ..Config::default()
            };
            assert_eq!(parse(&config.serialize()).unwrap(), config);
        }
        assert!(parse("version=1\nrender_mode=unrecognized").is_err());
        assert!(parse("version=1\nrender_mode=lesslag+").is_err());
        assert!(parse("version=1\nrender_mode=lldoubles+").is_err());
        assert!(parse("version=1\nrender_mode=vanilla\nrender_mode=vanilla").is_err());
        assert_eq!(RenderMode::from_byte(5), RenderMode::LessLagDoubles);
        assert_eq!(RenderMode::from_byte(255), RenderMode::Vanilla);
        assert!(RenderMode::LessLagDoubles.render_opts());
        assert!(!RenderMode::LessLagDoubles.immediate());
        assert_eq!(RenderMode::LessLagDoubles.textures(), 3);
        assert!(!RenderMode::DoublesCore.render_opts());
    }

    #[test]
    fn malformed_or_ambiguous_files_are_rejected() {
        for text in [
            "effects=on",
            "version=2",
            "version=1\nversion=1",
            "version=1\nunknown=1",
            "version=1\ninput_buffer=-1",
            "version=1\ninput_buffer=26",
            "version=1\ninput_buffer=+1",
            "version=1\ninput_buffer=999",
            "version=1\ninput_buffer=",
            "version=1\ninput_buffer=1=2",
            "version 1",
        ] {
            assert!(parse(text).is_err(), "accepted {text:?}");
        }
    }

    #[test]
    fn pre_050_fx_keys_are_ignored_and_never_written() {
        // A 0.4.x file keeps every other setting; the FX keys are skipped with
        // any value, repeated or not, so the file does not fall back to defaults.
        let old =
            parse("version=1\neffects=reduced\neffects_scope=all\ninput_buffer=4\nstealth=false")
                .unwrap();
        assert_eq!(
            old,
            Config {
                input_buffer: 4,
                stealth: false,
                ..Config::default()
            }
        );
        for text in [
            "version=1\neffects=off",
            "version=1\neffects=ON",
            "version=1\neffects=on\neffects=off",
            "version=1\neffects_scope=offline",
            "version=1\neffects_scope=all\neffects_scope=online",
        ] {
            assert_eq!(parse(text).unwrap(), Config::default(), "{text:?}");
        }
        let written = old.serialize();
        assert!(!written.contains("effects"));
        assert_eq!(parse(&written).unwrap(), old);
    }

    #[test]
    fn removed_peer_observer_and_fps_boost_keys_are_ignored_and_not_written_back() {
        // Existing cards carry both lines (0.5.3 and earlier wrote them). An
        // unknown key would reset the file, so they parse as no-ops with any
        // value, in any order, even duplicated, and the writer drops them.
        let legacy = parse(
            "version=1\ninput_buffer=4\nplatform=emulator\npeer_observer=true\nstealth=false\nfps_boost=true\nrender_mode=llultra\n",
        )
        .unwrap();
        let expected = Config {
            input_buffer: 4,
            platform: Platform::Emulator,
            stealth: false,
            render_mode: RenderMode::LessLagUltra,
            auto_profile: false,
            ..Config::default()
        };
        assert_eq!(legacy, expected);
        for text in [
            "version=1\npeer_observer=false",
            "version=1\nfps_boost=false",
            "version=1\npeer_observer=yes\nfps_boost=1",
            "version=1\nfps_boost=",
            "version=1\npeer_observer=true\npeer_observer=false",
            "version=1\nfps_boost=true\nfps_boost=false",
        ] {
            assert_eq!(parse(text).unwrap(), Config::default(), "{text:?}");
        }
        let written = legacy.serialize();
        assert!(!written.contains("peer_observer"));
        assert!(!written.contains("fps_boost"));
        assert_eq!(parse(&written).unwrap(), expected);
    }

    #[test]
    fn profile_and_stealth_survive_save_recovery_and_reload() {
        let saved = Config {
            render_mode: RenderMode::LessLagUltra,
            stealth: true,
            ..Config::default()
        };
        assert_eq!(parse(&saved.serialize()).unwrap(), saved);
        let old = parse("version=1\neffects=off\ninput_buffer=4").unwrap();
        assert!(old.stealth);
        let explicit_off = Config {
            stealth: false,
            ..Config::default()
        };
        assert_eq!(parse(&explicit_off.serialize()).unwrap(), explicit_off);
        assert_eq!(old.render_mode, RenderMode::Vanilla);
        for text in [
            "version=1\nstealth=yes",
            "version=1\nstealth=TRUE",
            "version=1\nstealth=",
            "version=1\nstealth=true\nstealth=false",
            "version=1\nstreamer=yes",
            "version=1\nstreamer=true\nstreamer=false",
            "version=1\nrender_mode=auto",
            "version=1\nauto_profile=yes",
            "version=1\nplatform=eden",
            "version=1\nauto_profile=true\nauto_profile=false",
            "version=1\nplatform=console\nplatform=emulator",
        ] {
            assert!(parse(text).is_err(), "accepted {text:?}");
        }
        let dir = std::env::temp_dir().join(format!("deluxe-profile-menu-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.ini");
        let original = Config::default();
        crate::config_store::save(&path, &original.serialize()).unwrap();
        crate::config_store::save(&path, &saved.serialize()).unwrap();
        assert_eq!(
            parse(&std::fs::read_to_string(&path).unwrap()).unwrap(),
            saved
        );
        std::fs::remove_file(&path).unwrap();
        crate::config_store::recover(&path).unwrap();
        assert_eq!(
            parse(&std::fs::read_to_string(&path).unwrap()).unwrap(),
            original
        );
        crate::config_store::save(&path, &saved.serialize()).unwrap();
        crate::config_store::recover(&path).unwrap();
        assert_eq!(
            parse(&std::fs::read_to_string(&path).unwrap()).unwrap(),
            saved
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn old_explicit_render_mode_stays_manual_and_new_files_default_auto() {
        let legacy = parse("version=1\nrender_mode=lesslag").unwrap();
        assert_eq!(legacy.render_mode, RenderMode::LessLag);
        assert!(!legacy.auto_profile);
        assert_eq!(legacy.platform, Platform::Console);
        let untouched = parse("version=1").unwrap();
        assert!(untouched.auto_profile);
        assert_eq!(untouched.render_mode, RenderMode::Vanilla);
        assert_eq!(untouched.platform, Platform::Console);
        let opted_in =
            parse("version=1\nrender_mode=lesslag\nauto_profile=true\nplatform=emulator").unwrap();
        assert!(opted_in.auto_profile);
        assert_eq!(opted_in.render_mode, RenderMode::LessLag);
        assert_eq!(opted_in.platform, Platform::Emulator);
        let doubles = Config {
            render_mode: RenderMode::LessLagDoubles,
            auto_profile: true,
            platform: Platform::Emulator,
            ..Config::default()
        };
        assert_eq!(parse(&doubles.serialize()).unwrap(), doubles);
        assert!(doubles.serialize().contains("render_mode=lldoubles"));
        assert!(doubles.serialize().contains("auto_profile=true"));
        assert!(doubles.serialize().contains("platform=emulator"));
    }
}
