mod app;
mod catalog;
mod cli;
mod config;
mod guides;
mod i18n;
mod lapa;
mod system;
mod tui;

fn main() {
    if let Err(e) = cli::run() {
        eprintln!("lapa: {e:#}");
        std::process::exit(1);
    }
}
