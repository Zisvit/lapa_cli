mod app;
pub mod screens;
mod ui;
pub mod widgets;

use crate::app::AppContext;
use anyhow::Result;

pub fn run(_ctx: AppContext) -> Result<()> {
    println!("TUI пока не реализован. Используй: lapa status / lapa doctor / lapa explain <name> / lapa catalog");
    println!("TUI is not implemented yet. Use: lapa status / lapa doctor / lapa explain <name> / lapa catalog");
    Ok(())
}
