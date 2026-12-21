//! UI module: owns all iced state, messages, update logic, and layout.
//! `main.rs` only needs to call `ui::run()`.

use iced::widget::{button, column, container, row, text, text_input};
use iced::{window, Alignment, Element, Length, Subscription, Task, Theme};

/// Entry point called from main.rs.
pub fn run() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("Hello, Rust Window!")
        .theme(App::theme)
        .subscription(App::subscription)
        .exit_on_close_request(false)
        .run()
}

/// Application state.
#[derive(Default)]
struct App {
    counter: i32,
    input: String,
    submitted: Vec<String>,
}

/// Every event the UI can produce.
#[derive(Debug, Clone)]
enum Message {
    Increment,
    Decrement,
    InputChanged(String),
    Submit,
    CloseRequested(window::Id),
}

impl App {
    fn new() -> (Self, Task<Message>) {
        (Self::default(), Task::none())
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Increment => self.counter += 1,
            Message::Decrement => self.counter -= 1,
            Message::InputChanged(value) => self.input = value,
            Message::Submit => {
                let trimmed = self.input.trim();
                if !trimmed.is_empty() {
                    self.submitted.push(trimmed.to_string());
                    self.input.clear();
                }
            }
            Message::CloseRequested(id) => {
                println!("Closing window...");
                return window::close(id);
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        
        let counter_row = row![
            button("-").on_press(Message::Decrement),
            text(self.counter).size(28),
            button("+").on_press(Message::Increment),
        ]
        .spacing(16)
        .align_y(Alignment::Center);

        let input_row = row![
            text_input("Type something...", &self.input)
                .on_input(Message::InputChanged)
                .on_submit(Message::Submit)
                .width(Length::Fill),
            button("Add").on_press(Message::Submit),
        ]
        .spacing(8);

        let items = self
            .submitted
            .iter()
            .fold(column![].spacing(4), |col, item| col.push(text(item)));

        let content = column![counter_row, input_row, items]
            .spacing(20)
            .padding(20)
            .align_x(Alignment::Center);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        window::close_requests().map(Message::CloseRequested)
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}