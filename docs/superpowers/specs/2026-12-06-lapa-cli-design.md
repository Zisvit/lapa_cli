# Lapa CLI — Design Spec

## Summary

`lapa` is a cross-platform terminal assistant for Debian and other operating systems, written in Rust. It combines a friendly mascot character ("Lapa", inspired by FurrOS) with a practical command catalog, guided actions, and system health checks.

The product ships as one binary with two frontends over shared core logic:
- **TUI** (default, `lapa`) — full-screen interactive terminal app.
- **CLI** (`lapa <command>`) — fast non-interactive commands.

Default UI language is Russian, with English available via `--lang en` or config.

## Goals

- Provide a full-fledged terminal helper in the spirit of FurrOS "Lapa".
- Cover "all terminal utilities" by combining a curated catalog with a system PATH scan.
- Offer guided actions that explain, confirm, and (when safe/appropriate) execute commands.
- Work on any OS with a terminal; Debian/Linux is the first-class target for auto-actions.

## Non-goals (MVP)

- No GUI.
- No remote/agent backend; everything is local.
- No automatic privileged actions without explicit confirmation.
- No guarantee of full auto-action coverage on every OS; unknown environments fall back to guidance.

## UX

### Entry modes

- `lapa` — opens TUI home screen.
- `lapa <command>` — runs CLI command and exits.

### CLI commands (MVP)

- `lapa doctor` — system checks: disk, updates, broken packages, failed units/services, basic network, time/sync (OS-aware).
- `lapa status` — short summary: OS, uptime, disk, available updates.
- `lapa explain <utility>` — catalog card for a utility; falls back to `whatis`/man snippet when not curated.
- `lapa catalog [--category <cat>] [--installed] [--os <os>]` — list utilities.
- `lapa scan` — scan `PATH`, refresh local installed-utility index.
- `lapa guide <topic>` — run a guided scenario (stepwise in CLI).
- `lapa update` / `lapa clean` — guided package maintenance with confirmation.
- `lapa catalog edit <utility|category>` — open overlay entry in `$EDITOR`.

Global flags: `--lang ru|en`, `--dry-run`, `--yes` (only for explicitly safe flows; never bypasses danger confirmation).

### Character

Lapa is a compact ASCII/Unicode mascot with moods: `wave`, `think`, `ok`, `warn`, `grr`, `sleep`. It speaks in short friendly lines (RU/EN), helpful and direct. On narrow terminals the mascot degrades to a minimal one-line form.

## Architecture

Single Cargo project, one binary.

```text
src/
  main.rs            # entry: parse CLI -> dispatch
  cli.rs             # clap commands/args
  app.rs             # AppContext (config, lang, catalog, paths, detected OS)
  config.rs          # load/save config (~/.config/lapa/config.toml via dirs)
  i18n.rs            # RU/EN strings

  lapa/
    mod.rs
    mascot.rs        # ASCII/Unicode art + moods
    voice.rs         # contextual Lapa lines

  catalog/
    mod.rs
    model.rs         # Utility, Category, Guide, ActionStep (serde)
    embedded.rs      # embedded curated catalog (include_str!)
    scan.rs          # PATH scan + whatis/man fallback
    store.rs         # installed index cache (~/.local/share/lapa/installed.toml)
    overlay.rs       # user overrides (descriptions/sections/custom entries)

  guides/
    mod.rs
    runner.rs        # step engine: Say/Show/Confirm/Run/Check/Note
    builtin.rs       # built-in guides

  system/
    mod.rs
    detect.rs        # OS/distro/package manager/init detection
    doctor.rs        # health checks
    actions.rs       # command runner (confirm, timeout, capture, logging)
    providers.rs     # package-manager providers (apt/dnf/pacman/brew/winget...)

  tui/
    mod.rs
    app.rs           # TUI state + event loop
    ui.rs            # layout/render
    screens/         # home, catalog, utility_view, guides, doctor, guide_run, settings
    widgets/         # mascot pane, list, details, confirm dialog, editor form
```

### Boundaries

- Core logic (`catalog`, `guides`, `system`, `lapa`, `config`) has no ratatui dependency.
- CLI and TUI are frontends over the same use-cases.
- All external command execution goes through `system/actions.rs`.
- Catalog is data-driven and UI-agnostic.

## Catalog

### Data model

Embedded TOML catalog compiled into the binary. Example:

```toml
[[utility]]
name = "apt"
category = "packages"
summary_ru = "Управление пакетами Debian"
summary_en = "Debian package management"
usage = ["sudo apt update", "sudo apt install <pkg>"]
examples = [
  { cmd = "apt search firefox", note_ru = "Найти пакет", note_en = "Search package" }
]
danger = "safe" # safe|caution|danger
os = ["linux"]
see_also = ["dpkg", "apt-cache", "apt-get"]
```

### Categories (17)

1. Packages (apt/dpkg/aptitude/dnf/pacman/brew/winget...)
2. Files and permissions (ls/cp/mv/rm/chmod/chown/find/ln/stat/du/df)
3. Text and search (cat/less/grep/rg/sed/awk/sort/cut/wc/nano)
4. Archives and transfer (tar/gzip/zip/unzip/curl/wget/rsync/scp)
5. Processes, services, logs (ps/top/htop/kill/systemctl/journalctl)
6. Network (ip/ss/ping/dig/nmcli/ssh/ufw)
7. Disks and filesystems (lsblk/mount/umount/blkid/fdisk/fsck) — caution/danger
8. Users and access (sudo/su/adduser/usermod/passwd/id/groups)
9. Hardware/system info (lscpu/lspci/lsusb/dmesg/uname/free/uptime)
10. Shell basics (bash/echo/env/alias/history/which/man)
11. Git and VCS (git/diff/patch)
12. Development and build (make/gcc/cmake/python/pip/node/npm/cargo/go)
13. Containers and virtualization (docker/podman/kubectl/qemu/virsh)
14. Security and crypto (gpg/openssl/ssh-keygen/age)
15. Media (ffmpeg/ffprobe/convert/magick)
16. Databases (sqlite3/psql/mysql/redis-cli)
17. Terminal multiplexers/clipboard (tmux/screen/script/xclip/wl-copy)

Each category contains curated "basic" utilities with full cards. The full installed system surface is covered by scan.

### "All utilities" via scan

- `lapa scan` enumerates executables from `PATH`.
- On Unix: executable bit. On Windows: `.exe/.cmd/.bat`/PATHEXT.
- For each binary: mark curated/not curated; fetch short description from `whatis` (or fallback).
- Cache result in `~/.local/share/lapa/installed.toml`.
- UI/CLI support filters: all / installed / curated, by category, by OS relevance, and search.

### Explain behavior

1. Curated card when available.
2. Otherwise `whatis`/man snippet + "no detailed Lapa card yet".
3. If not installed, Lapa says so and suggests package/provider when known.

### Editing categories and descriptions

- Embedded catalog is read-only.
- User overlay in `~/.local/share/lapa/overlay.toml` (or `catalog.d/*.toml`) overrides/adds entries.
- TUI: press `e` on a category/utility to edit fields (name/description/examples/notes), save to overlay.
- CLI: `lapa catalog edit <utility|category>` opens TOML fragment in `$EDITOR`, validates on save.
- Built-in entries cannot be deleted, only overridden. User-added entries can be removed.
- `lapa catalog reset <name>` removes overlay override.

## Guides and Actions

### Step engine

Step kinds: `Say`, `ShowCommand`, `Confirm`, `Run`, `Check`, `Note`.

### Built-in guides (MVP)

- `postinstall` — OS-aware first steps (Debian first-class: update, basic useful packages, sudo/user checks).
- `update` — refresh indexes, show upgrades, confirm, apply.
- `clean` — show reclaimable space (cache/autoremove), confirm, clean.
- `services` — inspect failed units/services, status/enable/disable with caution.
- `network` — ip/ss/ping/dns checks.
- `disk` — df/du/large dirs advice.
- `logs` — journalctl/log viewing by service/priority/time.

Guides are OS/provider-filtered. On unsupported environments they degrade to instructional mode.

### Safety

- Single command runner: timeout, stdout/stderr capture, exit code, log to `~/.local/share/lapa/run.log`.
- Risk levels: `safe` (read-only), `caution` (state change, usually reversible), `danger` (destructive/system-critical).
- `danger` requires explicit warning + strong confirmation.
- No implicit `sudo`. If root is required, Lapa shows the command with `sudo` and explains why; execution happens only after confirmation.
- `--dry-run` shows steps/commands without executing.

## TUI

### Home

- Mascot pane (ASCII Lapa + mood + short line).
- Menu: Doctor, Catalog, Guides, Update, System scan, Settings, Exit.
- Status bar: detected OS, language, key hints.

### Screens

- **Catalog**: categories left, utilities right, filters (all/installed/curated), search (`/`).
- **Utility card**: name, category, summary, usage/examples, danger, see-also, installed flag.
- **Guides**: guide list and step runner (Lapa line, step text, command, Confirm/Skip/Back).
- **Doctor**: checks with `OK/WARN/FAIL`, details, suggested fix guide.
- **Settings**: language, mascot on/off, danger confirmations.

### Keys

`↑↓/jk` navigate, `Enter` select, `/` search, `Tab` switch panes, `e` edit, `?` help, `q` back/quit.

## Cross-platform behavior

- Detect OS/distro/package manager/init/shell at runtime.
- Package providers: apt/dpkg, dnf/yum, pacman, zypper, brew, winget/choco/scoop (extensible).
- Linux: systemd/journalctl/apt checks where available.
- macOS: launchd/brew/disk/network basics.
- Windows: services/winget-choco/disk/network basics.
- Common everywhere: catalog, scan, explain, config, TUI, safe checks.

MVP promise: full Debian/Linux experience; other OSes get working catalog/scan/explain/doctor-basics and guided instructions, with auto-actions enabled only for detected providers.

## Error handling

- Missing tools (`whatis`, `man`, package manager) produce clear messages; no panic.
- Unknown OS/provider falls back to instructional mode.
- Small terminals trigger simplified layout (no ASCII art).
- External command failures show exit code and stderr.

## Testing

- Unit: TOML catalog parsing, overlay merge, PATH scan (fake dirs), danger classification, i18n selection, OS/provider detection.
- Integration: doctor checks with fakes, guide runner confirmation flow (no real sudo).
- Smoke/CI-local: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `cargo build --release`.

## Delivery

- `cargo build --release` produces `target/release/lapa`.
- README with install/usage.
- Config: `~/.config/lapa/config.toml` (or OS config dir). Data/cache: `~/.local/share/lapa/` (or OS data dir).
