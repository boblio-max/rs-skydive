use std::time::Duration;
pub use xa11y::*;

pub fn gen_app(name: &str, dur: u64) -> Result<App> {
    let app = App::by_name(name, Duration::from_secs(dur))?;
    Ok(app)
}

pub fn return_controls(app: &App) -> Result<Vec<(Option<String>, Role, Option<Rect>)>> {
    let mut data = Vec::new();

    for element in app.locator("*").elements()? {
        data.push((
            element.name.clone(),
            element.role.clone(),
            element.bounds,
        ));
    }

    Ok(data)
}

pub fn control_app(app: &App, method: &str) -> Result<()> {
    for element in app.locator("*").elements()? {
        if element.name.as_deref() == Some(method) {
            element.press()?;
        }
    }

    Ok(())
}
