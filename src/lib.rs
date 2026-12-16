//! Portable settings, policy and diagnostics; Switch hooks are isolated.
pub mod auto_buffer;
pub mod auto_policy;
pub mod capture;
pub mod clock_probe;
pub mod config;
pub mod config_store;
mod connection_transport;
pub mod coverage_profile;
pub mod cursor_layout;
pub mod cursor_pose;
pub mod cursor_uniform;
pub mod diagnostics;
pub mod dispatcher_backoff;
pub mod fixed;
mod fs_guard;
pub mod game_speed;
#[cfg(any(target_os = "switch", test))]
mod game_speed_source;
pub mod hoc_game_aware;
pub mod hook_chain;
pub mod hook_lock;
pub mod hud_place;
mod imgui_host;
pub mod late_hud;
#[cfg(any(test, feature = "diag"))]
pub mod label_feed;
#[cfg(any(test, target_os = "switch"))]
mod log_sink;
pub mod match_log;
pub mod menu;
pub mod native_banner;
pub mod online_session;
pub mod overlay;
mod peer_passive;
mod peer_transport;
mod pia_rtt;
pub mod plugin_api;
pub mod policy;
pub mod present_pace;
pub mod refresh_clock_status;
pub mod ui_safety;

pub mod build_info {
    include!(concat!(env!("OUT_DIR"), "/build_info.rs"));
}

pub mod drs_triggers;
pub mod fighter_probe;
pub mod hang_trace;
pub mod perf_scaler;
pub mod render_policy;
pub mod resolution;
#[cfg(target_os = "switch")]
mod runtime;
pub mod teardown_guard;

/// Records an explicit manual profile choice for the later menu.
/// Does not write `config.ini`. Pair with [`set_auto_profile`] when leaving Auto.
#[cfg(target_os = "switch")]
pub fn select_user_profile(mode: config::RenderMode) {
    runtime::select_user_profile(mode);
}

/// Toggles Auto without changing the saved manual profile and without writing the INI.
#[cfg(target_os = "switch")]
pub fn set_auto_profile(enabled: bool) {
    runtime::set_auto_profile(enabled);
}
