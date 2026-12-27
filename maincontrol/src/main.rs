use serde_json::{json, Value};
use std::env;
use std::error::Error;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};
use xa11y_lib::{App, activate_app_window, capture_screenshot, control_app, foreground_app, gen_app, list_apps, return_controls};

type AppResult<T> = Result<T, Box<dyn Error>>;

const ACTIONS: &[&str] = &[
    "press", "focus", "toggle", "select", "expand", "collapse",
    "scroll_into_view", "type_text", "set_value",
];

fn main() {
    if let Err(error) = run() {
        eprintln!("Layrs error: {error}");
        std::process::exit(1);
    }
}

fn run() -> AppResult<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(command) = args.first().map(String::as_str) else {
        print_help();
        return Ok(());
    };

    match command {
        "list-apps" => list_running_apps(),
        "inspect" => {
            let name = required(&args, 1, "inspect requires an application name")?;
            let app = gen_app(name, 5)?;
            println!("{}", return_controls(&app, 8)?);
            Ok(())
        }
        "screenshot" => {
            let path = args.get(1).map(PathBuf::from).unwrap_or_else(default_screenshot_path);
            ensure_parent(&path)?;
            capture_screenshot(&path)?;
            println!("Screenshot saved: {}", path.display());
            Ok(())
        }
        "act" => direct_action(&args),
        "agent" => run_agent_command(&args),
        "help" | "--help" | "-h" => {
            print_help();
            Ok(())
        }
        other => Err(format!("Unknown command: {other}. Run maincontrol help.").into()),
    }
}

fn list_running_apps() -> AppResult<()> {
    for app in list_apps()? {
        println!("{}{}", app.name, app.pid.map(|pid| format!(" (pid {pid})")).unwrap_or_default());
    }
    Ok(())
}

fn direct_action(args: &[String]) -> AppResult<()> {
    let app_name = required(args, 1, "act requires APP SELECTOR ACTION [VALUE]")?;
    let selector = required(args, 2, "act requires APP SELECTOR ACTION [VALUE]")?;
    let action = required(args, 3, "act requires APP SELECTOR ACTION [VALUE]")?;
    let value = args.get(4).map(String::as_str);

    if !ACTIONS.contains(&action) {
        return Err(format!("Unsupported action '{action}'. Allowed: {}", ACTIONS.join(", ")).into());
    }

    let app = gen_app(app_name, 5)?;
    control_app(&app, selector, action, value)?;
    println!("Executed {action} on {selector} in {app_name}.");
    Ok(())
}

fn run_agent_command(args: &[String]) -> AppResult<()> {
    let task = required(args, 1, "agent requires a task description")?;
    let mut app_name: Option<String> = None;
    let mut max_steps = 8usize;

    let mut index = 2;
    while index < args.len() {
        match args[index].as_str() {
            "--app" => {
                index += 1;
                app_name = Some(required(args, index, "--app requires a name")?.to_owned());
            }
            "--steps" => {
                index += 1;
                max_steps = required(args, index, "--steps requires a number")?.parse()?;
                if max_steps == 0 || max_steps > 20 {
                    return Err("--steps must be between 1 and 20".into());
                }
            }
            flag => return Err(format!("Unknown agent option: {flag}").into()),
        }
        index += 1;
    }

    let app = match app_name {
        Some(name) => gen_app(&name, 5)?,
        None => foreground_app()?,
    };

    println!("Layrs target: {} ({} maximum steps)", app.name, max_steps);
    println!("Task: {task}");

    for step in 1..=max_steps {
        println!("\n--- Observe / reason / act: step {step} ---");
        activate_app_window(&app)?;
        let tree = return_controls(&app, 8)?;
        let screenshot = save_observation()?;
        let model_text = ask_g4f(task, &app, &tree, &screenshot, step)?;
        let decision = parse_decision(&model_text)?;

        if decision.get("done").and_then(Value::as_bool).unwrap_or(false) {
            let summary = decision.get("reasoning").and_then(Value::as_str).unwrap_or("The task is complete.");
            println!("Layrs: {summary}");
            return Ok(());
        }

        let action = decision.get("action").ok_or("G4F response did not contain an action")?;
        let kind = action.get("kind").and_then(Value::as_str).ok_or("Action is missing a string kind")?;
        let selector = action.get("selector").and_then(Value::as_str).ok_or("Action is missing a string selector")?;
        let value = action.get("value").and_then(Value::as_str);

        if !ACTIONS.contains(&kind) {
            return Err(format!("G4F proposed unsupported action '{kind}'. No action was executed.").into());
        }
        if selector.trim().is_empty() || selector.len() > 500 {
            return Err("G4F proposed an empty or oversized accessibility selector. No action was executed.".into());
        }
        if matches!(kind, "type_text" | "set_value") && value.is_none() {
            return Err(format!("G4F action '{kind}' requires a string value. No action was executed.").into());
        }

        let reasoning = decision.get("reasoning").and_then(Value::as_str).unwrap_or("No explanation supplied.");
        let mut description = format!(
            "Proposed action: {kind}\nApplication: {}\nSelector: {selector}\nReason: {reasoning}",
            app.name
        );
        if let Some(text) = value {
            description.push_str(&format!("\nValue: {text}"));
        }

        if !gui_lib::confirm_action(&description)? {
            println!("Action declined. Stopping without executing it.");
            return Ok(());
        }

        control_app(&app, selector, kind, value)?;
    }

    println!("Reached the {max_steps}-step limit. No further action was taken.");
    Ok(())
}

fn ask_g4f(task: &str, app: &App, tree: &str, screenshot: &Path, step: usize) -> AppResult<String> {
    let bridge = env::var_os("LAYRS_G4F_BRIDGE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("provider/g4f_bridge.py"));
    if !bridge.exists() {
        return Err(format!("G4F bridge not found at {}. Run from the repository root or set LAYRS_G4F_BRIDGE.", bridge.display()).into());
    }

    let request = json!({
        "task": task,
        "application": app.name,
        "step": step,
        "accessibility_tree": tree.chars().take(40_000).collect::<String>(),
        "screenshot_path": screenshot,
        "model": env::var("LAYRS_G4F_MODEL").unwrap_or_else(|_| "auto".to_owned()),
        "provider": env::var("LAYRS_G4F_PROVIDER").unwrap_or_default(),
    });

    let python = env::var("PYTHON").unwrap_or_else(|_| {
        if cfg!(windows) { "python".to_owned() } else { "python3".to_owned() }
    });
    let mut child = Command::new(python)
        .arg(bridge)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    child.stdin.take().ok_or_else(|| std::io::Error::other("Could not open G4F bridge stdin"))?
        .write_all(request.to_string().as_bytes())?;

    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(format!("G4F bridge failed: {}", String::from_utf8_lossy(&output.stderr).trim()).into());
    }

    let envelope: Value = serde_json::from_slice(&output.stdout)?;
    envelope.get("content").and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| "G4F bridge returned no text content".into())
}

fn parse_decision(content: &str) -> AppResult<Value> {
    let trimmed = content.trim();
    let without_opening = trimmed.strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .unwrap_or(trimmed)
        .trim();
    let cleaned = without_opening.strip_suffix("```").unwrap_or(without_opening).trim();

    serde_json::from_str(cleaned)
        .map_err(|error| format!("G4F did not return the required JSON action format: {error}\nResponse: {content}").into())
}

fn save_observation() -> AppResult<PathBuf> {
    let path = default_screenshot_path();
    ensure_parent(&path)?;
    capture_screenshot(&path)?;
    println!("Screenshot: {}", path.display());
    Ok(path)
}

fn default_screenshot_path() -> PathBuf {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
    PathBuf::from("artifacts").join(format!("layrs-{stamp}.png"))
}

fn ensure_parent(path: &Path) -> AppResult<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    Ok(())
}

fn required<'a>(args: &'a [String], index: usize, message: &'static str) -> AppResult<&'a str> {
    args.get(index).map(String::as_str).ok_or_else(|| message.into())
}

fn print_help() {
    println!(
        "RS Skydive / Origin Layrs\n\n\
         Commands:\n\
         maincontrol list-apps\n\
         maincontrol inspect APP\n\
         maincontrol screenshot [PATH]\n\
         maincontrol act APP SELECTOR ACTION [VALUE]\n\
         maincontrol agent \"TASK\" [--app APP] [--steps N]\n\n\
         Agent actions are proposed by G4F and require explicit terminal approval.\n\
         Environment: LAYRS_G4F_PROVIDER, LAYRS_G4F_MODEL, LAYRS_G4F_BRIDGE, PYTHON."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_json_decision() {
        let decision = parse_decision(r#"{"done":true,"reasoning":"Finished"}"#).unwrap();
        assert_eq!(decision["done"], true);
    }

    #[test]
    fn parses_fenced_json_decision() {
        let decision = parse_decision("\x60\x60\x60json\n{\"done\":true}\n\x60\x60\x60").unwrap();
        assert_eq!(decision["done"], true);
    }

    #[test]
    fn rejects_non_json_decision() {
        assert!(parse_decision("click the button").is_err());
    }
}
