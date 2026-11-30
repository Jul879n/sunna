//! System notifications for agent alerts, next to the in-app toast: the person may be in another
//! app. macOS goes through `osascript`, Linux through `notify-send`; the text travels as
//! arguments, never inside a script. Windows has none. Off the UI thread, best effort.

/// Shows `title` and `body` as a system notification.
pub fn notify(title: &str, body: Option<&str>) {
    if cfg!(test) || crate::envx::var_os("APP_NO_SOUND").is_some() || crate::envx::var_os("APP_NO_NOTIFY").is_some() {
        return;
    }
    let (title, body) = (title.to_owned(), body.unwrap_or_default().to_owned());
    std::thread::spawn(move || {
        if let Some(mut cmd) = command(&title, &body) {
            let _ = cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
        }
    });
}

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
