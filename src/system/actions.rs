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
    let (program, args) = effective(spec);
    let status = Command::new(&program)
        .args(&args)
        .stdin(std::process::Stdio::inherit())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .status()?;
    Ok(RunResult {
        status: status.code().unwrap_or(-1),
        stdout: String::new(),
        stderr: String::new(),
    })
}

#[allow(dead_code)]
pub fn run_capture(spec: &CommandSpec) -> Result<RunResult> {
    let (program, args) = effective(spec);
    let output = Command::new(&program).args(&args).output()?;
    Ok(RunResult {
        status: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
    })
}

fn effective(spec: &CommandSpec) -> (String, Vec<String>) {
    if spec.needs_root {
        let mut args = vec![spec.program.clone()];
        args.extend(spec.args.clone());
        ("sudo".to_string(), args)
    } else {
        (spec.program.clone(), spec.args.clone())
    }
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
    let (program, args) = effective(spec);
    let mut parts = vec![program];
    parts.extend(args);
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
