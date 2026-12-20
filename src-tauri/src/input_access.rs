//! Whether the OS lets Handy watch and synthesize keyboard input.

#[cfg(target_os = "macos")]
#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

/// macOS gates event taps and synthetic keystrokes behind the Accessibility
/// permission. Without it, only Carbon hotkeys and clipboard writes work, so
/// shortcuts use the Tauri backend and transcripts are copied instead of pasted.
pub fn can_inject_input() -> bool {
    #[cfg(target_os = "macos")]
    {
        // SAFETY: takes no arguments and only reads this process's TCC status.
        unsafe { AXIsProcessTrusted() }
    }
    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}
