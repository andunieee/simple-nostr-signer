use crate::nostr::POOL;
use crate::util::{clear_local_data, set_local_data};
use crate::*;

#[derive(Debug, Clone)]
pub enum Message {
    Logout,

    KeyChanged(String),
    PasswordChanged(String),
    Submit,
    MetadataLoaded(ritual::Profile),

    PrimaryPasted(Option<String>),
    PastePrimaryTrigger,

    ProfilePicture(lazy_image::Action),
}

pub fn update(state: &mut State, message: Message) -> iced::Task<Message> {
    match message {
        Message::Logout => {
            match clear_local_data() {
                Ok(_) => {
                    state.screen = Screen::Welcome;
                    state.user = None;
                    state.error = None;
                }
                Err(err) => {
                    state.error = Some(err.to_string());
                }
            }
            iced::Task::none()
        }

        // passes data down to the profile_picture lazy_image::LazyImage component
        Message::ProfilePicture(action) => {
            if let Some(ref mut user) = state.user {
                let task = user.avatar.update(action);
                task.map(Message::ProfilePicture)
            } else {
                iced::Task::none()
            }
        }

        // this is invoked by the setup screen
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

        // this is invoked either by the setup screen or the key decrypt screen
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

        // this is a generic submit button invoked from many places, we should probably refactor this
        Message::Submit => match &state.screen {
            Screen::Welcome => {
                state.screen = Screen::InputKey {
                    input: "".to_string(),
                    password: None,
                };
                iced::Task::none()
            }
            Screen::InputKey { input, password } => {
                let mut task = iced::Task::none();

                if let Ok(sk) = input.parse::<ritual::SecretKey>() {
                    let storeable_key = match password.as_deref() {
                        None | Some("") => {
                            // store unencrypted
                            util::SecretKey::Plain(sk)
                        }
                        Some(passwd) => {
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

                    match set_local_data(storeable_key) {
                        Err(err) => {
                            state.error = Some(format!("failed to save key: {}", err));
                        }
                        Ok(_) => {
                            state.screen = Screen::Main;
                            state.error = None;

                            task = iced::Task::perform(
                                ritual::Profile::from_metadata_fetch(&POOL, sk.pubkey()),
                                Message::MetadataLoaded,
                            );
                            state.user = Some(Current {
                                secret_key: sk,
                                avatar: lazy_image::LazyImage::new(),
                                profile: ritual::Profile::blank_from_pubkey(sk.pubkey()),
                            });
                        }
                    }
                }

                task
            }
            _ => panic!("unexpected message {:?} at {:?}", message, state),
        },

        // this is called when we have nostr metadata
        Message::MetadataLoaded(profile) => {
            let mut task = iced::Task::none();

            match state.user {
                Some(ref mut current) => {
                    if let Some(ref picture) = profile.metadata.picture {
                        task = current
                            .avatar
                            .update(lazy_image::Action::LoadImage(picture.to_owned()))
                            .map(Message::ProfilePicture);
                    }

                    current.profile = profile;
                }
                None => {}
            };

            task
        }

        // trying to get linux primary clipboard to work is probably not worth it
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
