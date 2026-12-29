use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();
static LOG_ENABLED: OnceLock<bool> = OnceLock::new();
static LOG_LOCK: Mutex<()> = Mutex::new(());

pub fn init(dir: &Path, enabled: bool) {
    let path = dir.join("UEDemosaic.log");
    let _ = LOG_PATH.set(path.clone());
    let _ = LOG_ENABLED.set(enabled);
    if enabled {
        let _g = LOG_LOCK.lock();
        if let Ok(mut f) = File::create(&path) {
            let _ = writeln!(f, "=== UEDemosaic v1.0.0 Log ===");
        }
    }
}

pub fn log(msg: &str) {
    if !LOG_ENABLED.get().copied().unwrap_or(false) {
        return;
    }
    let Some(path) = LOG_PATH.get() else {
        return;
    };
    let _g = LOG_LOCK.lock();
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{msg}");
    }
}

pub fn write_report(dir: &Path, content: &str) -> Option<PathBuf> {
    let path = dir.join("UEDemosaic_Report.txt");
    if let Ok(mut f) = File::create(&path) {
        if f.write_all(content.as_bytes()).is_ok() {
            return Some(path);
        }
    }
    None
}
