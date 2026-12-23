//! `IconXray.exe`: the IconXray controller.
//!
//! A GUI-subsystem program: started from Explorer or at logon it runs in the notification area without a console
//! window. Started from a terminal, it attaches to that terminal for `--help`, `inspect` and log output.

#![windows_subsystem = "windows"]

mod app;
mod autostart;
mod config_file;
mod console;
mod fog;
mod guard;
mod i18n;
mod injector;
mod inspect;
mod presets;
mod settings_ui;
mod tray;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use simplelog::{ColorChoice, CombinedLogger, LevelFilter, SharedLogger, TermLogger, TerminalMode, WriteLogger};

/// IconXray: reveals desktop icons near the mouse cursor.
///
/// Without a command it opens the Home window; `--tray` starts silently in the notification area.
#[derive(Parser)]
#[command(name = "iconxray", version)]
struct Cli {
    /// Settings file [default: %APPDATA%\IconXray\config.toml, created on first start; legacy DesktopFlashlight path is migrated if found]
    #[arg(long, value_name = "PATH")]
    config: Option<PathBuf>,
    /// Start silently in the tray (used by Start with Windows)
    #[arg(long, global = true)]
    tray: bool,
    /// Debug logging
    #[arg(short, long, global = true)]
    verbose: bool,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Print the desktop window tree and every icon's rect; changes nothing
    Inspect,
}

/// Logs to the terminal (when started from one) and, for the tray app, to `%LOCALAPPDATA%\IconXray\controller.log`.
fn init_logging(verbose: bool, console: bool, to_file: bool) {
    let level = if verbose { LevelFilter::Debug } else { LevelFilter::Info };
    let mut loggers: Vec<Box<dyn SharedLogger>> = Vec::new();
    if console {
        loggers.push(TermLogger::new(
            level,
            simplelog::Config::default(),
            TerminalMode::Stderr,
            ColorChoice::Auto,
        ));
    }
    if to_file
        && let Some(dir) = flashlight_win::log::data_dir()
        && std::fs::create_dir_all(&dir).is_ok()
        && let Ok(file) = std::fs::File::create(dir.join("controller.log"))
    {
        loggers.push(WriteLogger::new(level, simplelog::Config::default(), file));
    }
    let _ = CombinedLogger::init(loggers);
}

fn main() -> ExitCode {
    let console = console::attach_parent();
    let startup_lang = i18n::detect();
    let cli = Cli::parse();
    let tray_mode = cli.command.is_none();

    // Before logging starts, so a second launch cannot truncate the running instance's log.
    let _instance = if tray_mode {
        match app::single_instance() {
            Ok(Some(lock)) => Some(lock),
            Ok(None) => {
                // A second manual launch should bring the running instance's Home window forward.
                // Autostart duplicates simply exit quietly.
                if !cli.tray && !app::focus_existing() {
                    app::message_box(i18n::tr(startup_lang, i18n::Key::AlreadyRunningUnreachable), false);
                }
                return ExitCode::SUCCESS;
            }
            Err(e) => {
                let text = format!("{}\n\n{e:#}", i18n::tr(startup_lang, i18n::Key::StartupError));
                app::message_box(&text, true);
                return ExitCode::FAILURE;
            }
        }
    } else {
        None
    };
    init_logging(cli.verbose, console, tray_mode);

    let result = match cli.command {
        Some(Command::Inspect) => inspect::run(),
        None => app::run(cli.config, console, cli.tray),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            log::error!("{e:#}");
            if tray_mode {
                let text = format!("{}\n\n{e:#}", i18n::tr(startup_lang, i18n::Key::StartupError));
                app::message_box(&text, true);
            }
            ExitCode::FAILURE
        }
    }
}
