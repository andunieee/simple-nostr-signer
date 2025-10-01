use iced::widget::{button, column, container, row, text, text_input};
use iced::{Alignment, Application, Command, Element, Settings, Theme};

pub fn main() -> iced::Result {
    App::run(Settings::default())
}

#[derive(Debug, Clone)]
enum Message {
    InputChanged(String),
    Submit,
}

#[derive(Default)]
struct App {
    screen: Screen,
    input: String,
}

#[derive(Default)]
enum Screen {
    #[default]
    First,
    Second(String),
}

impl Application for App {
    type Message = Message;
    type Theme = Theme;
    type Executor = iced::executor::Default;
    type Flags = ();

    fn new(_flags: ()) -> (App, Command<Message>) {
        (App::default(), Command::none())
    }

    fn title(&self) -> String {
        String::from("Simple Iced App")
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::InputChanged(value) => {
                self.input = value;
                Command::none()
            }
            Message::Submit => {
                self.screen = Screen::Second(self.input.clone());
                Command::none()
            }
        }
    }

    fn view<'x>(&'x self) -> Element<'x, Message> {
        match &self.screen {
            Screen::First => {
                let input =
                    text_input("Enter your name", &self.input).on_input(Message::InputChanged);

                let button = button("Submit").on_press(Message::Submit);

                let content = column![input, button]
                    .spacing(20)
                    .align_items(Alignment::Center);

                container(content)
                    .width(iced::Length::Fill)
                    .height(iced::Length::Fill)
                    .center_x()
                    .center_y()
                    .into()
            }
            Screen::Second(name) => {
                let display_text = text(format!("Hello, {}!", name));
                let other_text = text("Welcome to the second screen.");

                let left_column = column![display_text, other_text]
                    .spacing(10)
                    .align_items(Alignment::Start);

                let avatar = container(text("Avatar"))
                    .width(100)
                    .height(100)
                    .center_x()
                    .center_y()
                    .style(iced::theme::Container::Box);

                let name_text = text(name.clone());

                let right_column = column![avatar, name_text]
                    .spacing(10)
                    .align_items(Alignment::Center);

                let content = row![left_column, right_column]
                    .spacing(20)
                    .align_items(Alignment::Center);

                container(content)
                    .width(iced::Length::Fill)
                    .height(iced::Length::Fill)
                    .center_x()
                    .center_y()
                    .into()
            }
        }
    }
}

