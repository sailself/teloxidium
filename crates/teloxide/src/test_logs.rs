use std::{cell::RefCell, sync::Once};

use log::{Level, Log, Metadata, Record};

thread_local! {
    static LOGS: RefCell<Vec<(Level, String)>> = const { RefCell::new(Vec::new()) };
}

struct Capture;

impl Log for Capture {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        matches!(metadata.target().split("::").next(), Some("teloxide" | "teloxide_core"))
    }

    fn log(&self, record: &Record<'_>) {
        if self.enabled(record.metadata()) {
            let message = record.args().to_string();
            LOGS.with_borrow_mut(|logs| logs.push((record.level(), message)));
        }
    }

    fn flush(&self) {}
}

/// Capture this thread's records, including workers on a current-thread Tokio
/// runtime.
pub(crate) async fn capture(future: impl std::future::Future<Output = ()>) -> Vec<(Level, String)> {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        log::set_logger(&Capture).unwrap();
        log::set_max_level(log::LevelFilter::Trace);
    });
    LOGS.take();
    future.await;
    LOGS.take()
}

#[tokio::test]
async fn captures_nested_logs_across_crates() {
    struct Nested;
    impl std::fmt::Display for Nested {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            log::warn!(target: "teloxide_core::types", "inner");
            f.write_str("outer")
        }
    }

    let logs = capture(async {
        log::error!(target: "teloxide", "{Nested}");
        log::info!(target: "teloxide_core", "root");
    })
    .await;
    assert_eq!(
        logs,
        [
            (Level::Warn, "inner".to_owned()),
            (Level::Error, "outer".to_owned()),
            (Level::Info, "root".to_owned()),
        ]
    );
}
