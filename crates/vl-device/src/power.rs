//! Standby-Sperre: Solange ein Job läuft oder der Laserpunkt an ist, darf Windows weder den Bildschirm abschalten noch in
//! den Standby gehen. Auf Notebooks mit „Modern Standby“ genügt schon das Abschalten des Bildschirms, damit Programme
//! und USB gedrosselt werden – der Laser bekommt dann keine Daten mehr.

/// Sperre für den aufrufenden Thread setzen oder aufheben; endet der Thread, hebt Windows sie von selbst auf.
/// `false`, wenn das System die Anforderung ablehnt.
#[cfg(windows)]
pub fn keep_awake(on: bool) -> bool {
    use windows_sys::Win32::System::Power::{
        ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
    };
    let flags = if on { ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED } else { ES_CONTINUOUS };
    // SAFETY: Aufruf ohne Zeiger, wirkt nur auf den eigenen Thread.
    unsafe { SetThreadExecutionState(flags) != 0 }
}

#[cfg(not(windows))]
pub fn keep_awake(_on: bool) -> bool {
    true
}

#[cfg(all(test, windows))]
mod tests {
    use windows_sys::Win32::System::Power::{
        ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
    };

    #[test]
    fn request_is_set_and_cleared() {
        // Der Aufruf liefert jeweils den vorherigen Zustand des Threads.
        assert!(super::keep_awake(true));
        let before = unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED) };
        assert_eq!(before & (ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED), ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED);
        assert!(super::keep_awake(false));
        let before = unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
        assert_eq!(before & (ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED), 0);
    }
}
