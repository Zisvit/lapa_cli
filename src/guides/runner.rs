use anyhow::{bail, Result};

use crate::system::actions::{self, CommandSpec};

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Step {
    Say(String),
    ShowCommand(CommandSpec),
    Confirm(String),
    Run(CommandSpec),
    /// Like `Run`, but a non-zero exit does not stop the guide.
    RunSoft(CommandSpec),
    Note(String),
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Guide {
    pub id: String,
    pub title_ru: String,
    pub title_en: String,
    pub steps: Vec<Step>,
}

#[allow(dead_code)]
pub fn run_cli(guide: &Guide, dry_run: bool) -> Result<()> {
    for step in &guide.steps {
        match step {
            Step::Say(t) | Step::Note(t) => println!("\n🐾 {t}"),
            Step::ShowCommand(c) => println!("\n$ {}", actions::render_command(c)),
            Step::Confirm(q) => {
                if dry_run {
                    println!("[dry-run] confirm: {q}");
                    continue;
                }
                if !actions::confirm_prompt(q)? {
                    println!("пропуск / skipped");
                    return Ok(());
                }
            }
            Step::RunSoft(c) => {
                println!("\n$ {}", actions::render_command(c));
                if dry_run {
                    println!("[dry-run] not executed");
                    continue;
                }
                let r = actions::run(c)?;
                if !r.stdout.trim().is_empty() {
                    println!("{}", r.stdout);
                }
                if !r.stderr.trim().is_empty() {
                    eprintln!("{}", r.stderr);
                }
                if r.status != 0 {
                    println!("[exit {}] продолжаю / continuing", r.status);
                }
            }
            Step::Run(c) => {
                println!("\n$ {}", actions::render_command(c));
                if dry_run {
                    println!("[dry-run] not executed");
                    continue;
                }
                let r = actions::run(c)?;
                if !r.stdout.trim().is_empty() {
                    println!("{}", r.stdout);
                }
                if !r.stderr.trim().is_empty() {
                    eprintln!("{}", r.stderr);
                }
                println!("[exit {}]", r.status);
                if r.status != 0 {
                    bail!("command failed with exit {}", r.status);
                }
            }
        }
    }
    Ok(())
}
