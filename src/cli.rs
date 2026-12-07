use crate::app::AppContext;
use crate::catalog::{embedded, overlay::Overlay, scan, store::InstalledIndex};
use crate::guides;
use crate::system::{detect, doctor};
use anyhow::{bail, Result};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "lapa",
    version,
    about = "Лапа — терминальный помощник / terminal helper"
)]
pub struct Cli {
    #[arg(long, global = true)]
    pub lang: Option<String>,
    #[arg(long, global = true)]
    pub dry_run: bool,
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Show system summary
    Status,
    /// Run system health checks
    Doctor,
    /// Explain a utility
    Explain { name: String },
    /// List catalog
    Catalog {
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        installed: bool,
        #[arg(long)]
        os: Option<String>,
        #[command(subcommand)]
        action: Option<CatalogAction>,
    },
    /// Edit a utility/category in $EDITOR (overlay)
    CatalogEdit { name: String },
    /// Remove an overlay override/addition
    CatalogReset { name: String },
    /// Scan PATH for installed utilities
    Scan,
    /// Run a guide
    Guide { name: String },
    /// Update packages (guided)
    Update,
    /// Clean packages/cache (guided)
    Clean,
    /// Open TUI
    Tui,
}

#[derive(Subcommand)]
pub enum CatalogAction {
    /// Edit a utility/category in $EDITOR (overlay)
    Edit { name: String },
    /// Remove an overlay override/addition
    Reset { name: String },
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();
    let mut ctx = AppContext::load()?;
    if let Some(lang) = cli.lang {
        ctx.config.lang = lang;
        ctx.lang = crate::i18n::Lang::from_code(&ctx.config.lang);
    }

    match cli.command.unwrap_or(Commands::Tui) {
        Commands::Tui => crate::tui::run(ctx),
        Commands::Status => {
            let info = detect::detect();
            println!("OS: {:?}", info.os);
            if let Some(d) = info.distro {
                println!("Distro: {d}");
            }
            println!(
                "Package manager: {}",
                info.package_manager.unwrap_or_else(|| "unknown".into())
            );
            Ok(())
        }
        Commands::Doctor => {
            let info = detect::detect();
            for c in doctor::run_checks(&info) {
                let mark = match c.status {
                    doctor::Status::Ok => "OK",
                    doctor::Status::Warn => "WARN",
                    doctor::Status::Fail => "FAIL",
                };
                println!("[{mark}] {}: {}", c.name, c.detail);
            }
            Ok(())
        }
        Commands::Explain { name } => {
            let mut cat = embedded::load_embedded()?;
            Overlay::load()?.apply_to(&mut cat);
            if let Some(u) = cat.find_utility(&name) {
                let summary = if ctx.lang == crate::i18n::Lang::Ru {
                    &u.summary_ru
                } else {
                    &u.summary_en
                };
                println!("{} — {}", u.name, summary);
                println!("category: {}", u.category);
                println!("danger: {:?}", u.danger);
                if !u.usage.is_empty() {
                    println!("usage:");
                    for x in &u.usage {
                        println!("  {x}");
                    }
                }
                if !u.examples.is_empty() {
                    println!("examples:");
                    for ex in &u.examples {
                        let note = if ctx.lang == crate::i18n::Lang::Ru {
                            &ex.note_ru
                        } else {
                            &ex.note_en
                        };
                        println!("  $ {}  # {}", ex.cmd, note);
                    }
                }
            } else if let Some(desc) = scan::describe_with_whatis(&name) {
                println!("{desc}");
                println!("(no detailed Lapa card yet)");
            } else {
                bail!("utility not found: {name}");
            }
            Ok(())
        }
        Commands::Catalog {
            category,
            installed,
            os,
            action,
        } => {
            if let Some(action) = action {
                return match action {
                    CatalogAction::Edit { name } => catalog_edit(&name),
                    CatalogAction::Reset { name } => catalog_reset(&name),
                };
            }
            let mut cat = embedded::load_embedded()?;
            Overlay::load()?.apply_to(&mut cat);
            let installed_index = if installed {
                Some(InstalledIndex::load().unwrap_or_default())
            } else {
                None
            };
            for u in &cat.utilities {
                if let Some(ref c) = category {
                    if &u.category != c {
                        continue;
                    }
                }
                if let Some(ref os) = os {
                    if !u.os.is_empty() && !u.os.iter().any(|x| x == os) {
                        continue;
                    }
                }
                if let Some(ref idx) = installed_index {
                    if !idx.tools.iter().any(|t| t.name == u.name) {
                        continue;
                    }
                }
                let summary = if ctx.lang == crate::i18n::Lang::Ru {
                    &u.summary_ru
                } else {
                    &u.summary_en
                };
                println!("{} ({}) - {}", u.name, u.category, summary);
            }
            Ok(())
        }
        Commands::Scan => {
            let mut tools = scan::scan_path()?;
            for t in &mut tools {
                t.description = scan::describe_with_whatis(&t.name).unwrap_or_default();
            }
            let index = InstalledIndex {
                tools: tools.clone(),
            };
            index.save()?;
            println!("scanned {} tools", tools.len());
            Ok(())
        }
        Commands::CatalogEdit { name } => catalog_edit(&name),
        Commands::CatalogReset { name } => catalog_reset(&name),
        Commands::Guide { name } => {
            let g = guides::builtin::all().into_iter().find(|g| g.id == name);
            match g {
                Some(guide) => guides::runner::run_cli(&guide, cli.dry_run),
                None => bail!("unknown guide: {name}"),
            }
        }
        Commands::Update => guides::runner::run_cli(&guides::builtin::update_guide(), cli.dry_run),
        Commands::Clean => guides::runner::run_cli(&guides::builtin::clean_guide(), cli.dry_run),
    }
}

fn catalog_edit(name: &str) -> Result<()> {
    let mut overlay = Overlay::load()?;
    let mut cat = embedded::load_embedded()?;
    overlay.apply_to(&mut cat);
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "nano".into());
    let tmp = std::env::temp_dir().join(format!("lapa-{name}.toml"));
    let initial = if let Some(u) = cat.find_utility(name) {
        toml::to_string_pretty(u)?
    } else if let Some(c) = cat.categories.iter().find(|c| c.id == name) {
        toml::to_string_pretty(c)?
    } else {
        format!(
            "name = \"{}\"\ncategory = \"misc\"\nsummary_ru = \"\"\nsummary_en = \"\"\nusage = []\nos = []\nsee_also = []\ndanger = \"safe\"\n",
            name
        )
    };
    std::fs::write(&tmp, initial)?;
    let status = std::process::Command::new(&editor).arg(&tmp).status()?;
    if !status.success() {
        bail!("editor exited with error");
    }
    let edited = std::fs::read_to_string(&tmp)?;
    if edited.contains("id =") && !edited.contains("category =") {
        let c: crate::catalog::model::Category = toml::from_str(&edited)?;
        overlay.upsert_category(c);
    } else {
        let u: crate::catalog::model::Utility = toml::from_str(&edited)?;
        overlay.upsert_utility(u);
    }
    overlay.save()?;
    println!("saved overlay: {}", Overlay::path().display());
    Ok(())
}

fn catalog_reset(name: &str) -> Result<()> {
    let mut overlay = Overlay::load()?;
    if overlay.remove(name) {
        overlay.save()?;
        println!("removed overlay entry: {name}");
    } else {
        println!("no overlay entry for: {name}");
    }
    Ok(())
}
