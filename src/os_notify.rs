//! System notifications for agent alerts, in place of the in-app toast. macOS goes through `osascript`, Linux through `notify-send`; the text travels as
//! arguments, never inside a script. Windows has none. Off the UI thread, best effort.

/// Shows a system notification: `title` (who and what happened), `subtitle` (where) and `body`
/// (the agent's state). Inside the app bundle macOS shows Sunna's own name and icon. False when there
/// is no way to show one here (the caller keeps its in-app toast).
pub fn notify(title: &str, subtitle: Option<&str>, body: &str) -> bool {
    if cfg!(test) || crate::envx::var_os("APP_NO_SOUND").is_some() || crate::envx::var_os("APP_NO_NOTIFY").is_some() {
        return false;
    }
    #[cfg(target_os = "macos")]
    if bundled() && native(title, subtitle.unwrap_or_default(), body) {
        return true;
    }
    let body = [subtitle.unwrap_or_default(), body].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · ");
    let title = title.to_owned();
    let Some(mut cmd) = command(&title, &body) else { return false };
    std::thread::spawn(move || {
        let _ = cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    });
    true
}

/// Only the installed `.app` has an identity for the notification center; a bare binary doesn't.
#[cfg(target_os = "macos")]
fn bundled() -> bool {
    std::env::current_exe().is_ok_and(|p| p.to_string_lossy().contains(".app/Contents/MacOS/"))
}

/// Delivers through `NSUserNotificationCenter`, which labels it with the app's name and icon.
#[cfg(target_os = "macos")]
fn native(title: &str, subtitle: &str, body: &str) -> bool {
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2::msg_send;
    use objc2_foundation::NSString;
    let (Some(note), Some(center)) = (AnyClass::get(c"NSUserNotification"), AnyClass::get(c"NSUserNotificationCenter")) else { return false };
    // SAFETY: documented NSUserNotification calls with NSString arguments; the center is checked for nil.
    unsafe {
        let n: Retained<AnyObject> = msg_send![note, new];
        let (t, s, b) = (NSString::from_str(title), NSString::from_str(subtitle), NSString::from_str(body));
        let _: () = msg_send![&*n, setTitle: &*t];
        let _: () = msg_send![&*n, setSubtitle: &*s];
        let _: () = msg_send![&*n, setInformativeText: &*b];
        let c: *mut AnyObject = msg_send![center, defaultUserNotificationCenter];
        if c.is_null() {
            return false;
        }
        let _: () = msg_send![c, deliverNotification: &*n];
        // It would sit in the notification center until dismissed: take it back after a while.
        let held = Held(n, c);
        std::thread::spawn(move || {
            std::thread::sleep(SHOWN);
            let held = held;
            // Same center and notification that were delivered; both are kept alive by `held`.
            let _: () = msg_send![held.1, removeDeliveredNotification: &*held.0];
        });
    }
    true
}

/// How long a system notification stays before it is removed on its own.
#[cfg(target_os = "macos")]
const SHOWN: std::time::Duration = std::time::Duration::from_secs(8);

/// The delivered notification and its center, moved to the thread that removes it.
#[cfg(target_os = "macos")]
struct Held(objc2::rc::Retained<objc2::runtime::AnyObject>, *mut objc2::runtime::AnyObject);
// SAFETY: the center is a process-wide singleton and the notification is only read; they are used from one thread.
#[cfg(target_os = "macos")]
unsafe impl Send for Held {}

#[cfg(target_os = "macos")]
fn command(title: &str, body: &str) -> Option<std::process::Command> {
    let mut c = std::process::Command::new("osascript");
    c.args(["-e", "on run argv", "-e", "display notification (item 2 of argv) with title (item 1 of argv)", "-e", "end run", title, body]);
    Some(c)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn command(title: &str, body: &str) -> Option<std::process::Command> {
    let mut c = std::process::Command::new("notify-send");
    c.args(["-a", "Sunna", "--", title, body]);
    Some(c)
}

#[cfg(windows)]
fn command(_title: &str, _body: &str) -> Option<std::process::Command> {
    None
}
