use std::path::Path;
use std::time::Duration;

pub use xa11y::{App, Element, Locator, Result};

pub fn gen_app(name: &str, timeout_secs: u64) -> Result<App> {
    App::by_name(name, Duration::from_secs(timeout_secs))
}

pub fn list_apps() -> Result<Vec<App>> {
    App::list()
}

pub fn foreground_app() -> Result<App> {
    App::foreground(Duration::from_secs(2))
}

pub fn return_controls(app: &App, max_depth: usize) -> Result<String> {
    app.dump(Some(max_depth))
}

/// Bring the selected application window to the foreground before taking a screenshot.
pub fn activate_app_window(app: &App) -> Result<()> {
    app.locator("window").first().activate()
}

pub fn capture_screenshot(path: impl AsRef<Path>) -> Result<()> {
    xa11y::screenshot()?.save_png(path)
}

pub fn control_app(
    app: &App,
    selector: &str,
    action: &str,
    value: Option<&str>,
) -> Result<()> {
    let target = app.locator(selector);

    match action {
        "press" => target.press(),
        "focus" => target.focus(),
        "toggle" => target.toggle(),
        "select" => target.select(),
        "expand" => target.expand(),
        "collapse" => target.collapse(),
        "scroll_into_view" => target.scroll_into_view(),
        "type_text" => target.type_text(value.ok_or_else(|| {
            xa11y::Error::InvalidActionData { message: "type_text requires a value".into() }
        })?),
        "set_value" => target.set_value(value.ok_or_else(|| {
            xa11y::Error::InvalidActionData { message: "set_value requires a value".into() }
        })?),
        other => Err(xa11y::Error::InvalidActionData { message: format!(
            "Unsupported Layrs action: {other}"
        ) }),
    }
}
