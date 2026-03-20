use clap::Parser;
use iced::Task;
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

mod db;
mod models;
mod nix;
mod ui;
mod utils;

/// Skalnix - A Nix-based game library manager for Linux
#[derive(Parser)]
#[command(name = "skalnix")]
#[command(author, version, about, long_about = None)]
struct Cli {
    // Future CLI options and subcommands will be added here
}

fn main() -> iced::Result {
    // Parse command-line arguments
    let _cli = Cli::parse();

    // Initialize logging
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env().add_directive(tracing::Level::INFO.into()))
        .init();

    tracing::info!("Starting Skalnix...");

    // Run the GUI application using iced 0.13 functional API
    iced::application("Skalnix", ui::Skalnix::update, ui::Skalnix::view)
        .theme(ui::Skalnix::theme)
        .run_with(|| (ui::Skalnix::new(), Task::none()))
}
