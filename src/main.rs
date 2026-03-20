use iced::Task;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

mod db;
mod models;
mod nix;
mod ui;
mod utils;

fn main() -> iced::Result {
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
