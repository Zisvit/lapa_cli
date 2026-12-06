mod app;
pub mod screens;
mod ui;
pub mod widgets;

use crate::app::AppContext;
use anyhow::Result;

pub fn run(ctx: AppContext) -> Result<()> {
    app::run(ctx)
}
