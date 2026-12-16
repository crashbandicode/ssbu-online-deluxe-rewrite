use super::file_io::{self as fs, File};
use super::{publish, record, settings_with_pages, Code, CONFIG_GENERATION, DATA_DIR, RECORDER};
use crate::{
    build_info,
    config::{self, Config},
};
use std::{
    ffi::CString,
    fs::OpenOptions,
    io::{self, Write},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

extern "C" {
    // Hidden, module-local symbols from the Skyline Rust linker script. Using
    // them avoids get_plugin_addresses(), whose C++ singleton is distinct from
    // the manager used by the loader and enters __cxa_guard_acquire at startup.
    static __text_start: u8;
    static __bss_end: u8;
}

const MAX_LOG_BYTES: u64 = 4 * 1024 * 1024;
/// Stack of the diagnostics thread. The platform default of 2 MiB was the
/// largest single resident cost of the plugin through 0.3.6.
const DIAGNOSTICS_STACK_BYTES: usize = 256 * 1024;
static PANICKING: AtomicBool = AtomicBool::new(false);

static LOGGING: AtomicBool = AtomicBool::new(false);
static INSTALL: Sink = Sink::new("install.log");
static EVENTS: Sink = Sink::new("events.log");
static PANIC: Sink = Sink::new("panic.log");

pub(super) fn enabled() -> bool {
    LOGGING.load(Ordering::Acquire)
}

pub(super) fn set_enabled(enabled: bool) {
    LOGGING.store(enabled, Ordering::Release);
}

pub(super) struct Sink {
    name: &'static str,
    failure: crate::log_sink::FailureLatch,
}

impl Sink {
    pub(super) const fn new(name: &'static str) -> Self {
        Self {
            name,
            failure: crate::log_sink::FailureLatch::new(),
        }
    }

    pub(super) fn ready(&self) -> bool {
        enabled() && !self.failure.failed()
    }

    pub(super) fn run<T>(
        &self,
        operation: impl FnOnce() -> io::Result<T>,
    ) -> Option<io::Result<T>> {
        self.failure.attempt(enabled(), operation, |error| {
            skyline::println!(
                "[Deluxe] {} disabled after filesystem error: {}",
                self.name,
                error
            );
        })
    }
}

/// Start logging after reading the preference, before querying the game version.
pub(super) fn prepare() {
    INSTALL.run(|| {
        let root = Path::new(DATA_DIR);
        fs::create_dir_all(root)?;
        let mut file = rotate(&root.join("install.log"))?;
        writeln!(file, "build={}\nphase=entered_main", build_info::BUILD_ID)?;
        file.sync_all()
    });
}

fn append_install(write: impl FnOnce(&mut File) -> io::Result<()>) {
    INSTALL.run(|| {
        let mut file = File::with_options(
            OpenOptions::new().create(true).append(true),
            Path::new(DATA_DIR).join("install.log"),
        )?;
        write(&mut file)?;
        file.sync_all()
    });
}

pub(super) fn startup_phase(phase: &str) {
    append_install(|file| writeln!(file, "phase={phase}"));
}

/// `<name>.log` becomes `<name>.previous.log`; also used by the hang trace.
pub(super) fn rotate(path: &Path) -> io::Result<File> {
    if fs::exists(path) {
        let previous = path.with_extension("previous.log");
        if fs::exists(&previous) {
            fs::remove_file(&previous)?;
        }
        fs::rename(path, &previous)?;
    }
    File::with_options(OpenOptions::new().create(true).append(true), path)
}

fn open_events(path: &Path, header: &str) -> Option<File> {
    EVENTS
        .run(|| {
            let mut file = rotate(path)?;
            file.write_all(header.as_bytes())?;
            file.sync_data()?;
            Ok(file)
        })
        .and_then(Result::ok)
}

fn save_config(config: &Config) -> io::Result<()> {
    let path = Path::new(DATA_DIR).join("config.ini");
    crate::config_store::save(&path, &config.serialize())
}

/// Confirmed-missing check through the native API. Also used for plugin INIs.
pub(super) fn file_is_missing(path: &Path) -> bool {
    config_is_missing(path)
}

fn config_is_missing(path: &Path) -> bool {
    // skyline-v3's std maps GetEntryType's 0x202 to ErrorKind::Other.
    // Ask the native API so only a confirmed missing file is created; an
    // unreadable or invalid existing config must remain untouched.
    let Ok(path) = CString::new(path.as_os_str().as_encoded_bytes()) else {
        return false;
    };
    let mut entry_type = 0;
    crate::fs_guard::with(|| unsafe {
        skyline::nn::fs::GetEntryType(&mut entry_type, path.as_ptr().cast()) == 0x202
    })
}

pub(super) fn load_config() -> (Config, String) {
    let root = Path::new(DATA_DIR);
    let config_path = root.join("config.ini");
    if let Err(error) = crate::config_store::recover(&config_path) {
        skyline::println!("[Deluxe] config recovery failed: {}", error);
    }
    match fs::read_to_string(&config_path) {
        Ok(text) => match config::parse(&text) {
            Ok(config) => (config, "loaded config".to_owned()),
            Err(error) => {
                record(Code::ConfigRejected, 0, 0);
                (
                    Config::default(),
                    format!("rejected config (file preserved): {error}"),
                )
            }
        },
        Err(error)
            if error.kind() == io::ErrorKind::NotFound || config_is_missing(&config_path) =>
        {
            let config = Config::default();
            let note = match fs::create_dir_all(root).and_then(|()| save_config(&config)) {
                Ok(()) => "created default config".to_owned(),
                Err(error) => format!("default config not persisted: {error}"),
            };
            (config, note)
        }
        Err(error) => (Config::default(), format!("config unreadable: {error}")),
    }
}

pub(super) fn start(version: &str, config: Config, config_note: String) {
    let root = Path::new(DATA_DIR);
    startup_phase("config_read_complete");
    publish(&config);
    startup_phase("recorder_begin");
    // `a` carried the FX mode until 0.5.0 and is always 0 now.
    record(Code::ConfigLoaded, 0, config.input_buffer as i64 as u64);
    startup_phase("recorder_ready");
    let text_base =
        unsafe { skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as u64 };
    super::connection_transport::refresh_local_facts();
    startup_phase("game_text_ready");
    let plugin_start = core::ptr::addr_of!(__text_start) as u64;
    let plugin_end = core::ptr::addr_of!(__bss_end) as u64;
    startup_phase("plugin_bounds_ready");
    let module_id = if plugin_end.saturating_sub(plugin_start) >= 0x60
        && unsafe { super::memory::accessible(plugin_start as usize, 0x60, false) }
    {
        let bytes = unsafe { std::slice::from_raw_parts(plugin_start as *const u8, 0x60) };
        if &bytes[0x10..0x14] == b"NRO0" {
            bytes[0x40..0x60]
                .iter()
                .map(|v| format!("{v:02x}"))
                .collect::<String>()
        } else {
            "header-unavailable".to_owned()
        }
    } else {
        "range-unavailable".to_owned()
    };
    let header = format!(
        "Deluxe rewrite {}\ncommit={}\nSmash={version}\ngame_text=0x{text_base:x}\nplugin_start=0x{plugin_start:x} plugin_end=0x{plugin_end:x}\nmodule_id={module_id}\n{config_note}\nsettings={config:?}\nrender_backend=not-installed\nsequence tick code arg0 arg1\n",
        build_info::BUILD_ID, build_info::GIT_COMMIT,
    );
    startup_phase("skyline_header_begin");
    skyline::println!("{}", header);
    startup_phase("skyline_header_queued");
    append_install(|file| file.write_all(header.as_bytes()));
    let log_path = root.join("events.log");
    let mut log = open_events(&log_path, &header);

    startup_phase("panic_hook_begin");

    // Preserve other mods' panic hook. Hardware exceptions never reach this hook.
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if !PANICKING.swap(true, Ordering::AcqRel) {
            record(Code::Panic, 0, 0);
            PANIC.run(|| {
                let mut file = File::create(Path::new(DATA_DIR).join("panic.log"))?;
                writeln!(file, "build={}\n{info}", build_info::BUILD_ID)?;
                if let Some(snapshot) = RECORDER.snapshot() {
                    for event in snapshot.after(0) {
                        writeln!(file, "{event:?}")?;
                    }
                    writeln!(file, "dropped={}", snapshot.dropped)?;
                }
                file.sync_all()
            });
        }
        previous(info);
    }));
    startup_phase("panic_hook_ready");
    record(Code::Boot, plugin_start, text_base);

    let mut generation = CONFIG_GENERATION.load(Ordering::Acquire);
    // The settings as loaded, then as last saved, so each save names its keys.
    let mut saved = settings_with_pages().serialize();
    startup_phase("diagnostic_thread_begin");
    // The Switch std default is a 2 MiB stack per thread, taken from the game
    // heap for the whole run. This thread formats log lines and streams CSV
    // rows through heap buffers; its deepest frames are the file writers.
    if let Err(error) = std::thread::Builder::new()
        .name("deluxe-diagnostics".into())
        .stack_size(DIAGNOSTICS_STACK_BYTES)
        .spawn(move || {
            let mut persisted = 0;
            let mut dropped = 0;
            let mut iteration = 0u64;
            let mut config_error_reported = false;
            let mut capture = super::capture::Service::default();
            let mut stages = super::match_log::MatchLog::default();
            loop {
                // A running capture drains its rings twice per period so a
                // match's row rate has twice the headroom of the 30 s capture.
                std::thread::sleep(Duration::from_millis(250));
                if capture.capturing() {
                    capture.poll();
                }
                std::thread::sleep(Duration::from_millis(250));
                capture.poll();
                super::auto_driver::poll();
                super::dispatcher_backoff::publish();
                super::pia_rtt::poll();
                super::online_session::poll();
                super::connection_transport::poll();
                super::fighter_probe::poll();
                iteration += 1;
                super::hang_trace::poll(iteration);
                super::clock_probe::poll(iteration);
                super::late_hud::poll(iteration);
                #[cfg(feature = "coverage")]
                super::coverage::poll(iteration);
                if iteration.is_multiple_of(10) {
                    super::nvn::write_status();
                    super::match_log::record_refresh_clock();
                    record(Code::Heartbeat, 0, iteration);
                    record(
                        Code::OverlayHealth,
                        super::overlay_host::ready() as u64,
                        super::overlay_host::bootstrap_calls(),
                    );
                    super::pia_rtt::log_counters();
                }
                if let Some(snapshot) = RECORDER.snapshot() {
                    if enabled() {
                        for event in snapshot.after(persisted) {
                            stages.event(event);
                        }
                        stages.sync();
                        if log.is_none() && EVENTS.ready() {
                            log = open_events(&log_path, &header);
                        }
                        if let Some(file) = log.as_mut() {
                            let result = EVENTS.run(|| {
                                if snapshot.newest.saturating_sub(persisted)
                                    > crate::diagnostics::CAPACITY as u64
                                {
                                    writeln!(
                                        file,
                                        "gap: ring overwritten after sequence {persisted}"
                                    )?;
                                }
                                for event in snapshot.after(persisted) {
                                    writeln!(
                                        file,
                                        "{} {} {} 0x{:x} 0x{:x}",
                                        event.sequence, event.tick, event.code, event.a, event.b
                                    )?;
                                }
                                if snapshot.dropped != dropped {
                                    writeln!(file, "dropped_total={}", snapshot.dropped)?;
                                }
                                file.sync_data()?;
                                Ok(file.metadata().is_ok_and(|m| m.len() >= MAX_LOG_BYTES))
                            });
                            match result {
                                Some(Ok(true)) => {
                                    drop(log.take());
                                    log = open_events(&log_path, &header);
                                }
                                Some(Ok(false)) => {}
                                _ => log = None,
                            }
                        }
                    } else {
                        stages.discard();
                    }
                    persisted = snapshot.newest;
                    dropped = snapshot.dropped;
                }
                super::plugin_export::flush_persistence();
                let next_generation = CONFIG_GENERATION.load(Ordering::Acquire);
                if next_generation != generation {
                    let config = settings_with_pages();
                    generation = next_generation;
                    match save_config(&config) {
                        Ok(()) => {
                            let text = config.serialize();
                            let changed = crate::config::changed_keys(&saved, &text);
                            record(Code::ConfigSaved, generation, changed);
                            saved = text;
                        }
                        Err(error) if !config_error_reported => {
                            skyline::println!("[Deluxe] config save failed: {}", error);
                            config_error_reported = true;
                        }
                        Err(_) => {}
                    }
                }
            }
        })
    {
        skyline::println!("[Deluxe] diagnostic thread failed: {}", error);
    }
    startup_phase("diagnostic_thread_returned");
}

/// Synchronous only during installation, never in a frame/effect callback.
pub(super) fn install_checkpoint(code: Code, address: u64, detail: u64) {
    append_install(|file| writeln!(file, "{} 0x{address:x} 0x{detail:x}", code as u16));
}
