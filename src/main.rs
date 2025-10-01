use iced::widget::{MouseArea, button, column, container, row, text, text_input};

#[derive(Default)]
struct State {
    error: Option<String>,
    screen: Screen,
    input: String,
}

impl<S> iced::application::Title<S> for State {
    fn title(&self, _state: &S) -> String {
        return "Simple Nostr Signer".to_string();
    }
}

pub fn main() -> iced::Result {
    iced::run(State::default(), update, view)
}

#[derive(Debug, Clone)]
enum Message {
    InputChanged(String),
    Submit,
    PrimaryPasted(Option<String>),
    PastePrimaryTrigger,
}

fn update(state: &mut State, message: Message) -> iced::Task<Message> {
    match message {
        Message::InputChanged(value) => {
            state.input = value;
            iced::Task::none()
        }
        Message::Submit => match state.input.parse::<ritual::keys::SecretKey>() {
            Ok(sk) => {
                state.screen = Screen::MainKey(sk);
                state.error = None;
                iced::Task::none()
            }
            Err(err) => {
                state.error = Some(err.to_string());
                iced::Task::none()
            }
        },
        Message::PrimaryPasted(content) => {
            if let Some(content) = content {
                state.input.push_str(&content);
            }
            iced::Task::none()
        }
        Message::PastePrimaryTrigger => iced::clipboard::read_primary().map(Message::PrimaryPasted),
    }
}

#[derive(Default)]
enum Screen {
    #[default]
    InputSecretKey,
    MainKey(ritual::SecretKey),
}

fn view<'x>(state: &'x State) -> iced::Element<'x, Message> {
    match &state.screen {
        Screen::InputSecretKey => {
            let key_input = MouseArea::new(
                text_input("nsec1...", &state.input)
                    .on_input(Message::InputChanged)
                    .on_submit(Message::Submit),
            )
            .on_middle_press(Message::PastePrimaryTrigger);

            let button = button("Save").on_press(Message::Submit);
            let error = state
                .error
                .as_ref()
                .map(|err| text(err))
                .unwrap_or(text("".to_string()));

            let content = column![
                row![text("Paste your secret key: "), key_input, button]
                    .spacing(10)
                    .align_y(iced::Alignment::Center)
                    .padding(20),
                error
            ]
            .spacing(20)
            .align_x(iced::Alignment::Center);

            container(content)
                .center_x(iced::Length::Fill)
                .center_y(iced::Length::Fill)
                .into()
        }
        Screen::MainKey(sk) => {
            let npub = sk.pubkey().to_npub();

            let display_text = text(format!("Hello, {}!", npub));
            let other_text = text("welcome to the second screen");

            let left_column = column![display_text, other_text]
                .spacing(10)
                .align_x(iced::Alignment::Start);

            let avatar = container(text("avatar")).center_x(100).center_y(100);
            let name_text = text(npub);

            let right_column = column![avatar, name_text]
                .spacing(10)
                .align_x(iced::Alignment::Start);

            let content = row![left_column, right_column]
                .spacing(20)
                .align_y(iced::Alignment::Start);

            container(content)
                .center_x(iced::Length::Fill)
                .center_y(iced::Length::Fill)
                .into()
        }
    }
}
