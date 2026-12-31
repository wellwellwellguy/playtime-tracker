use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::discovery::LaunchCandidate;

pub struct CeremonyLauncher {
    lock_path: PathBuf,
}

impl CeremonyLauncher {
    pub fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = env_temp_dir().join(format!("psn_tracker_ceremony_{nanos}.lock"));
        Self { lock_path: path }
    }

    pub fn launch_with_ceremony(&self, candidate: &LaunchCandidate, url: &str) -> Result<(), String> {
        if !url.starts_with("https://") {
            return Err("Only HTTPS targets are allowed".into());
        }

        let mut lock = File::create(&self.lock_path)
            .map_err(|e| format!("Failed to create lockfile: {e}"))?;
        writeln!(lock, "target={url}").ok();

        let heartbeat = Arc::new(Mutex::new(0u8));
        let hb_clone = Arc::clone(&heartbeat);

        let watchdog = thread::spawn(move || {
            for step in 1..=3 {
                thread::sleep(Duration::from_millis(120));
                if let Ok(mut guard) = hb_clone.lock() {
                    *guard = step;
                }
            }
        });

        watchdog.join().map_err(|_| "Watchdog thread panicked".to_string())?;

        let status = Command::new(&candidate.program)
            .args(&candidate.prefix_args)
            .arg(url)
            .status()
            .map_err(|e| format!("Failed to launch '{}': {e}", candidate.program))?;

        let _ = fs::remove_file(&self.lock_path);

        if status.success() {
            Ok(())
        } else {
            Err(format!("Browser process exited with status: {status}"))
        }
    }
}

fn env_temp_dir() -> PathBuf {
    std::env::var_os("TMPDIR")
        .or_else(|| std::env::var_os("TEMP"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}