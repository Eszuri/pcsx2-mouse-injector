use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn app_dir() -> PathBuf {
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let p = PathBuf::from(local_app_data).join("PCSX2MouseInjector");
        let _ = std::fs::create_dir_all(&p);
        p
    } else if let Ok(mut exe) = std::env::current_exe() {
        exe.pop();
        exe
    } else {
        PathBuf::from(".")
    }
}

pub fn log(msg: &str) {
    let log_path = app_dir().join("injector_run.log");

    if let Ok(meta) = std::fs::metadata(&log_path)
        && meta.len() > 512 * 1024
    {
        let _ = std::fs::rename(&log_path, app_dir().join("injector_run.old.log"));
    }

    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&log_path) {
        let _ = writeln!(f, "[{}] {}", now_secs(), msg);
    }
}

pub struct LogThrottle(AtomicU64);

impl LogThrottle {
    pub const fn new() -> Self {
        Self(AtomicU64::new(0))
    }

    pub fn log(&self, force: bool, gap_ms: u64, msg: impl FnOnce() -> String) {
        let now = now_ms();
        if force || now.saturating_sub(self.0.load(Ordering::Relaxed)) >= gap_ms {
            self.0.store(now, Ordering::Relaxed);
            log(&msg());
        }
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}