use crate::util::set_local_data;
use crate::*;

#[derive(Debug, Clone)]
pub enum Message {
    KeyChanged(String),
    PasswordChanged(String),
    Submit,
    PrimaryPasted(Option<String>),
    PastePrimaryTrigger,

    ProfilePicture(lazy_image::Action),
}

pub fn update(state: &mut State, message: Message) -> iced::Task<Message> {
    match message {
        Message::ProfilePicture(action) => {
            if let Some(ref mut user) = state.user {
                let task = user.image.update(action);
                task.map(Message::ProfilePicture)
            } else {
                iced::Task::none()
            }
        }
        Message::KeyChanged(value) => match &state.screen {
            Screen::InputKey { input: _, password } => {
                if let Ok(_) = value.parse::<ritual::SecretKey>() {
                    state.screen = Screen::InputKey {
                        input: value,

                        // if we have a valid key we may allow the user to type a password to encrypt it
                        password: password.clone().or(Some("".to_string())),
                    };
                    iced::Task::none()
                } else if value.starts_with("ncryptsec1") {
                    state.screen = Screen::InputKey {
                        input: value,

                        // if we already got an encrypted key then we don't need any passwords
                        password: None,
                    };
                    iced::Task::none()
                } else {
                    state.screen = Screen::InputKey {
                        input: value,
                        password: password.clone(),
                    };
                    iced::Task::none()
                }
            }
            _ => iced::Task::none(),
        },
        Message::PasswordChanged(passw) => match &state.screen {
            Screen::InputKey { input, password: _ } => {
                state.screen = Screen::InputKey {
                    input: input.clone(),
                    password: Some(passw),
                };
                iced::Task::none()
            }
            Screen::DecryptKey {
                password: _,
                ncryptsec1,
            } => {
                state.screen = Screen::DecryptKey {
                    password: passw,
                    ncryptsec1: ncryptsec1.clone(),
                };
                iced::Task::none()
            }
            _ => iced::Task::none(),
        },
        Message::Submit => match &state.screen {
            Screen::Welcome => {
                state.screen = Screen::InputKey {
                    input: "".to_string(),
                    password: None,
                };
                iced::Task::none()
            }
            Screen::InputKey { input, password } => {
                println!("submitted {:?} {:?}", input, password);

                if let Ok(sk) = input.parse::<ritual::SecretKey>() {
                    println!("is key");
                    let storeable_key = match password.as_deref() {
                        None | Some("") => {
                            // store unencrypted
                            println!("no password");
                            util::SecretKey::Plain(sk)
                        }
                        Some(passwd) => {
                            println!("has password");
                            // encrypt before storing
                            match ritual::ncryptsec1::encrypt(&sk, &passwd,12, ritual::ncryptsec1::KeySecurityByte::KnownToHaveBeenHandledInsecurely) {
                                Ok(encrypted_key) => util::SecretKey::Encrypted(encrypted_key),
                                Err(err) => {
                                    state.error = Some(err.to_string());
                                    util::SecretKey::Empty
                                }
                            }
                        }
                    };

                    println!("saving {:?}", storeable_key);
                    match set_local_data(storeable_key) {
                        Err(err) => {
                            state.error = Some(format!("failed to save key: {}", err));
                        }
                        Ok(_) => {
                            state.user = Some(Profile {
                                secret_key: sk,
                                image: lazy_image::LazyImage::new(),
                                metadata: None,
                            });
                            state.screen = Screen::Main;
                            state.error = None;
                        }
                    }
                }

                iced::Task::none()
            }
            _ => panic!("unexpected message {:?} at {:?}", message, state),
        },
        Message::PrimaryPasted(content) => match &state.screen {
            Screen::InputKey { input, password } => {
                if let Some(content) = content {
                    let mut input = input.clone();
                    input.push_str(&content);
                    state.screen = Screen::InputKey {
                        input,
                        password: password.clone(),
                    }
                }
                iced::Task::none()
            }
            _ => iced::Task::none(),
        },
        Message::PastePrimaryTrigger => iced::clipboard::read_primary().map(Message::PrimaryPasted),
    }
}
