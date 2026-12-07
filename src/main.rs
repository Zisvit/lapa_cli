mod app;
mod catalog;
mod cli;
mod config;
pub mod dialogue;
mod guides;
mod i18n;
mod lapa;
mod system;
mod tui;

fn main() {
    install_broken_pipe_hook();
    if let Err(e) = cli::run() {
        eprintln!("lapa: {e:#}");
        std::process::exit(1);
    }
}

/// `println!` panics on EPIPE (e.g. `lapa catalog | head`). Treat that as a
/// normal end of output instead of showing a Rust panic to the user.
fn install_broken_pipe_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let payload = info
            .payload()
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| info.payload().downcast_ref::<&str>().copied())
            .unwrap_or_default();
        if is_broken_pipe_panic(payload) {
            std::process::exit(0);
        }
        default_hook(info);
    }));
}

fn is_broken_pipe_panic(payload: &str) -> bool {
    payload.contains("Broken pipe") || payload.contains("os error 32")
}

#[cfg(test)]
mod tests {
    use super::is_broken_pipe_panic;

    #[test]
    fn broken_pipe_payload_is_recognised() {
        assert!(is_broken_pipe_panic(
            "failed printing to stdout: Broken pipe (os error 32)"
        ));
    }

    #[test]
    fn ordinary_panic_is_not_broken_pipe() {
        assert!(!is_broken_pipe_panic("assertion failed"));
    }
}
