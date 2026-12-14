#[cfg(target_os = "macos")]
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventSourceSecondsSinceLastEventType(state_id: i32, event_type: u32) -> f64;
}

pub fn system_idle_seconds() -> u64 {
    #[cfg(target_os = "macos")]
    unsafe {
        // kCGEventSourceStateCombinedSessionState = 0, kCGAnyInputEventType = u32::MAX
        let secs = CGEventSourceSecondsSinceLastEventType(0, u32::MAX);
        if secs.is_finite() && secs > 0.0 {
            secs.floor() as u64
        } else {
            0
        }
    }

    #[cfg(not(target_os = "macos"))]
    {
        0
    }
}
