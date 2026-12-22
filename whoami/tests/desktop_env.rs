#![cfg(all(unix, not(target_vendor = "apple"), feature = "std"))]

use std::env;

use whoami::DesktopEnvironment;

#[test]
fn detects_mate_desktop_environment() {
    for name in ["SSH_CLIENT", "SSH_TTY", "SSH_CONNECTION"] {
        unsafe { env::remove_var(name) };
    }

    unsafe { env::set_var("XDG_SESSION_DESKTOP", "MATE") };

    assert_eq!(whoami::desktop_env(), Some(DesktopEnvironment::Mate));
}
