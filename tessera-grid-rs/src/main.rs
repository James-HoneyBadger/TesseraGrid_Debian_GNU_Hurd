//! Tessera Grid — a cellular-automaton simulator built with egui.
//!
//! Launching without arguments opens the GUI; step/export flags switch to the
//! headless CLI. All engine and UI logic lives in the `tessera_grid` library.

use clap::Parser;

#[cfg(feature = "gui")]
use tessera_grid::app::TesseraGridApp;
use tessera_grid::cli::{self, Cli};

fn main() {
    let args = Cli::parse();
    if args.is_headless() {
        match cli::run(&args) {
            Ok(()) => return,
            Err(err) => {
                use std::io::Write as _;
                let _ = writeln!(std::io::stderr(), "tessera: {err}");
                std::process::exit(1);
            }
        }
    }

    #[cfg(feature = "gui")]
    if let Err(err) = run_gui() {
        eprintln!("tessera: {err}");
        std::process::exit(1);
    }
    #[cfg(not(feature = "gui"))]
    {
        eprintln!("tessera: GUI disabled; use --help for headless options");
        std::process::exit(2);
    }
}

#[cfg(feature = "gui")]
fn run_gui() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Tessera Grid")
            .with_app_id("tessera-grid")
            .with_inner_size([1200.0, 750.0])
            .with_min_inner_size([800.0, 500.0]),
        ..Default::default()
    };

    eframe::run_native(
        "tessera-grid",
        options,
        Box::new(|cc| Ok(Box::new(TesseraGridApp::new(cc)))),
    )
}
