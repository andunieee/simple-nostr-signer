use crate::util::get_local_data;
use crate::*;

#[derive(Debug)]
pub struct State {
    pub error: Option<String>,
    pub screen: Screen,
    pub user: Option<Profile>,
}

#[derive(Debug)]
pub struct Profile {
    pub secret_key: ritual::SecretKey,
    pub image: lazy_image::LazyImage,
    pub metadata: Option<ritual::metadata::Metadata>,
}

impl State {
    pub fn new() -> (Self, iced::Task<Message>) {
        let mut task = iced::Task::none();

        let screen = get_local_data()
            .map(|data| match data.secret_key {
                util::SecretKey::Plain(sk) => {
                    task = iced::Task::future(async { Message::Submit });
                    Screen::InputKey {
                        input: sk.to_hex(),
                        password: None,
                    }
                }
                util::SecretKey::Encrypted(ncryptsec1) => Screen::DecryptKey {
                    password: "".to_string(),
                    ncryptsec1,
                },
                util::SecretKey::Empty => Screen::Welcome,
            })
            .unwrap_or(Screen::Welcome);

        (
            Self {
                screen,
                error: None,
                user: None,
            },
            task,
        )
    }
}
