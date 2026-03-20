use iced::{
    widget::{column, container, text},
    Element, Length, Task, Theme,
};

/// Main application state
pub struct Skalnix {
    // Application state will be added in Phase 1
}

/// Messages that can be sent in the application
#[derive(Debug, Clone)]
pub enum Message {
    // Messages will be added as features are implemented
}

impl Skalnix {
    pub fn new() -> Self {
        tracing::info!("Initializing Skalnix application");

        Skalnix {
            // Initialize state
        }
    }

    pub fn title(&self) -> String {
        String::from("Skalnix - Nix Game Library Manager")
    }

    pub fn update(&mut self, _message: Message) -> Task<Message> {
        // Message handling will be implemented in Phase 1
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let content = column![
            text("Skalnix").size(48),
            text("Nix-based Game Library Manager").size(24),
            text("Phase 0: Foundation Complete").size(16),
        ]
        .spacing(20)
        .padding(20);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    }

    pub fn theme(&self) -> Theme {
        Theme::Dark
    }
}
