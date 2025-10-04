use crate::util::get_local_data;
use crate::*;

#[derive(Debug)]
pub struct State {
    pub error: Option<String>,
    pub screen: Screen,
    pub user: Option<Current>,
    pub logs: Vec<String>,
}

#[derive(Debug)]
pub struct Current {
    pub secret_key: ritual::SecretKey,
    pub avatar: lazy_image::LazyImage,
    pub profile: ritual::profile::Profile,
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
                logs: Vec::with_capacity(30),
            },
            task,
        )
    }
}
