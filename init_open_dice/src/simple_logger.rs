// Copyright 2024 Google LLC

pub(crate) struct SimpleLogger;
pub(crate) static LOGGER: SimpleLogger = SimpleLogger;

impl log::Log for SimpleLogger {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &log::Record) {
        std::println!("init open-dice: {} - {}", record.level(), record.args());
    }

    fn flush(&self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use log::Log;

    #[test]
    fn simple_logger_is_enabled() {
        assert!(LOGGER.enabled(&log::Metadata::builder().build()));
    }

    #[test]
    fn log_succeeds() {
        // should not panic
        LOGGER.log(&log::Record::builder().build());
    }

    #[test]
    fn flush_succeeds() {
        // should not panic
        LOGGER.flush();
    }
}
