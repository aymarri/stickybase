//! Temporary, for measuring memory.

/// The options that wry sets by itself, and one more when STICKYBASE_PROBE is "limit".
pub fn args() -> String {
    let own = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required";
    if std::env::var("STICKYBASE_PROBE").is_ok_and(|v| v == "limit") {
        format!("{own} --renderer-process-limit=1")
    } else {
        own.into()
    }
}
