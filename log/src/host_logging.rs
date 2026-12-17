use log::{Level, LevelFilter, Log, Metadata, Record, SetLoggerError};

use crate::wit::momento::log::logging;

static LOGGER: HostLog = HostLog;

/// Install the host-backed logger as the global `log` logger.
///
/// The maximum level is whatever the function's destinations accept; logging is off when
/// none are configured. Fails if a logger was already installed.
///
/// ```rust,no_run
/// if let Err(e) = momento_functions_host_log::init() {
///     eprintln!("failed to install logger: {e}");
/// }
/// log::info!("hello from my function");
/// ```
pub fn init() -> Result<(), SetLoggerError> {
    log::set_logger(&LOGGER)?;
    log::set_max_level(logging::max_level().map_or(LevelFilter::Off, level_filter));
    Ok(())
}

struct HostLog;

fn level_filter(level: logging::Level) -> LevelFilter {
    match level {
        logging::Level::Trace => LevelFilter::Trace,
        logging::Level::Debug => LevelFilter::Debug,
        logging::Level::Info => LevelFilter::Info,
        logging::Level::Warn => LevelFilter::Warn,
        logging::Level::Error => LevelFilter::Error,
    }
}

fn host_level(level: Level) -> logging::Level {
    match level {
        Level::Trace => logging::Level::Trace,
        Level::Debug => logging::Level::Debug,
        Level::Info => logging::Level::Info,
        Level::Warn => logging::Level::Warn,
        Level::Error => logging::Level::Error,
    }
}

impl Log for HostLog {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let message = format!(
            "{} {}:{} {}",
            record.module_path().unwrap_or("<unknown>"),
            record.file().unwrap_or("<unknown>"),
            record.line().unwrap_or(0),
            record.args()
        );
        logging::log(host_level(record.level()), &message);
    }

    fn flush(&self) {}
}
