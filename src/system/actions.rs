use anyhow::Result;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Risk {
    Safe,
    Caution,
    Danger,
}

#[derive(Debug, Clone)]
pub struct CommandSpec {
    pub program: String,
    pub args: Vec<String>,
    #[allow(dead_code)]
    pub risk: Risk,
    #[allow(dead_code)]
    pub needs_root: bool,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct RunResult {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
}

#[allow(dead_code)]
pub fn run(spec: &CommandSpec) -> Result<RunResult> {
    let output = Command::new(&spec.program).args(&spec.args).output()?;
    Ok(RunResult {
        status: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
    })
}

#[allow(dead_code)]
pub fn confirm_prompt(prompt: &str) -> Result<bool> {
    use std::io::{self, Write};
    print!("{prompt} [y/N]: ");
    io::stdout().flush()?;
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    Ok(matches!(
        buf.trim().to_lowercase().as_str(),
        "y" | "yes" | "д" | "да"
    ))
}

#[allow(dead_code)]
pub fn render_command(spec: &CommandSpec) -> String {
    let mut parts = Vec::new();
    if spec.needs_root {
        parts.push("sudo".to_string());
    }
    parts.push(spec.program.clone());
    parts.extend(spec.args.clone());
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render() {
        let s = CommandSpec {
            program: "apt".into(),
            args: vec!["update".into()],
            risk: Risk::Caution,
            needs_root: true,
        };
        assert_eq!(render_command(&s), "sudo apt update");
    }
}
