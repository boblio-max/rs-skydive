use std::io::{self, Write};

/// Require explicit approval before executing an AI-proposed desktop action.
pub fn confirm_action(description: &str) -> io::Result<bool> {
    print!("{description}\nExecute this action? [y/N] ");
    io::stdout().flush()?;

    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    let answer = answer.trim();

    Ok(answer.eq_ignore_ascii_case("y") || answer.eq_ignore_ascii_case("yes"))
}
