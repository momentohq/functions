use std::fmt::Write as FmtWrite;

use log::Log;

use crate::wit::momento::log::logging;

/// Send everything logged through the [`log`](https://docs.rs/log) macros to the
/// destinations your function is configured with.
///
/// Messages more verbose than any of those destinations accepts are skipped before
/// they are formatted, so leaving detailed logging in your function costs little
/// when it is turned off.
///
/// Web and event functions built with `momento-functions-guest-web` or
/// `momento-functions-guest-event` call this for you. Call it yourself only if you
/// turned off their `log` feature.
///
/// Calling this more than once is harmless.
pub fn init() {
    static LOGGER: HostLog = HostLog;
    log::set_max_level(match logging::max_level() {
        None => log::LevelFilter::Off,
        Some(logging::Level::Error) => log::LevelFilter::Error,
        Some(logging::Level::Warn) => log::LevelFilter::Warn,
        Some(logging::Level::Info) => log::LevelFilter::Info,
        Some(logging::Level::Debug) => log::LevelFilter::Debug,
        Some(logging::Level::Trace) => log::LevelFilter::Trace,
    });
    // Fails only when a logger is already installed, which is what a repeated call finds.
    let _ = log::set_logger(&LOGGER);
}

struct HostLog;

impl Log for HostLog {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        // The host timestamps every line itself.
        let mut buffer = String::with_capacity(128);
        let record_level = record.level();
        let level = record_level.as_str();
        let module = record.module_path().unwrap_or("<unknown>");
        let file = record.file().unwrap_or("<unknown>");
        let line = record.line().unwrap_or(0);
        let log_message = record.args();

        let _ = write!(&mut buffer, "{level} {module} {file}:{line} {log_message}");

        logging::log(
            match record_level {
                log::Level::Error => logging::Level::Error,
                log::Level::Warn => logging::Level::Warn,
                log::Level::Info => logging::Level::Info,
                log::Level::Debug => logging::Level::Debug,
                log::Level::Trace => logging::Level::Trace,
            },
            &buffer,
        );
    }

    fn flush(&self) {}
}
