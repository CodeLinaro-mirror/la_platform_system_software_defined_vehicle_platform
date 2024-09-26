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
