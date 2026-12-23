//! Laser-Protokoll: Verbindung, Jobs, Fehler und Hinweise der Steuerung mit Uhrzeit in `laser.log` im
//! Einstellungsordner. Die Konsole ist nach dem Schließen weg; bei einem Ausfall mitten im Job braucht man sie aber
//! gerade dann. Bleibt auf dem Rechner und wird bei 512 KB einmal umgelegt, wächst also nicht unbegrenzt.

use std::io::Write;
use std::path::{Path, PathBuf};

const FILE: &str = "laser.log";
const OLD: &str = "laser-alt.log";
const MAX_BYTES: u64 = 512 * 1024;

pub fn path() -> Option<PathBuf> {
    crate::settings::config_dir().map(|d| d.join(FILE))
}

pub fn write(text: &str) {
    if let Some(p) = path() {
        append(&p, text, MAX_BYTES);
    }
}

fn append(path: &Path, text: &str, max: u64) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if std::fs::metadata(path).is_ok_and(|m| m.len() >= max) {
        let _ = std::fs::rename(path, path.with_file_name(OLD));
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{}  {text}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_is_appended_and_rotated() {
        let dir = std::env::temp_dir().join(format!("vectorlume-laserlog-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = dir.join(FILE);
        for i in 0..50 {
            append(&p, &format!("Zeile {i}"), 400);
        }
        let new = std::fs::read_to_string(&p).unwrap();
        assert!(new.contains("Zeile 49") && new.len() < 500, "{new}");
        assert!(dir.join(OLD).exists());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
