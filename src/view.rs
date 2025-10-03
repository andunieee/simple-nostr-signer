use crate::*;
use iced::{
    Element, color,
    widget::{MouseArea, button, column, container, rich_text, row, space, span, text, text_input},
};

#[derive(Debug, Default)]
pub enum Screen {
    #[default]
    Welcome,
    DecryptKey {
        password: String,
        ncryptsec1: String,
    },
    InputKey {
        input: String,
        password: Option<String>,
    },
    Main,
}

pub fn view<'x>(state: &'x State) -> iced::Element<'x, Message> {
    let main: iced::Element<'x, Message> = match &state.screen {
        Screen::Welcome => {
            column![
                text("Simple Nostr Signer").size(40),
                text(
                    "You input your key here and then you can use all other apps without risking typing your key on them."
                ),
                text("In the next screen you'll be asked to paste your secret key."),
                button("Start").on_press(Message::Submit)
            ].into()
        }
        Screen::DecryptKey {
            password,
            ncryptsec1: _,
        } => {
            let pass_input = text_input("password", &password)
                .on_input(Message::PasswordChanged)
                .on_submit(Message::Submit);
            let button = button("Decrypt").on_press(Message::Submit);

            column![
                text("Your secret key is stored as encrypted."),
                text("Before starting the signer you must type the password to decrypt it:"),
                row![pass_input, button],
            ].into()
        }
        Screen::InputKey { input, password } => {
            let key_input = MouseArea::new(
                text_input("nsec1... or ncryptsec1...", &input)
                    .on_input(Message::KeyChanged)
                    .on_submit(Message::Submit),
            )
            .on_middle_press(Message::PastePrimaryTrigger);

            let button = button("Save").on_press(Message::Submit);
            let call = rich_text![
                span("Paste (or "),
                span("generate").link(()).underline(true),
                span(") a secret key:"),
            ]
            .font(iced::Font::default())
            .on_link_click(|_: ()| Message::KeyChanged(ritual::SecretKey::generate().to_nsec()))
            .size(20);

            column![
                call,
                row![key_input, button]
                    .spacing(10)
                    .align_y(iced::Alignment::Center)
                    .padding(20),
                if let Some(passw) = password {
                    row![
                        container(text(
                            "Optionally, type a password to store your key encrypted on disk:"
                        ))
                        .width(180),
                        text_input("supersecretpassword", &passw)
                            .on_input(Message::PasswordChanged)
                            .on_submit(Message::Submit),
                    ]
                } else {
                    row![space()]
                }
                .spacing(10)
                .padding(60)
                .align_y(iced::Alignment::Center),
            ]
            .spacing(20)
            .align_x(iced::Alignment::Center).into()
        }
        Screen::Main => {
            let npub = state.user.as_ref().unwrap().secret_key.pubkey().to_npub();

            let display_text = text(format!("hello, {}!", npub));
            let other_text = text("welcome to the second screen");

            let left_column = column![display_text, other_text]
                .spacing(10)
                .align_x(iced::Alignment::Start);

            let avatar = container(text("avatar")).center_x(100).center_y(100);
            let name_text = text(npub);

            let right_column = column![avatar, name_text]
                .spacing(10)
                .align_x(iced::Alignment::Start);

            row![left_column, right_column]
                .spacing(20)
                .align_y(iced::Alignment::Start).into()
        }
    };

    let profile: Element<'x, Message> = match state.user {
        None => space().into(),
        Some(ref profile) => {
            let name_and_or_image: Element<'x, Message> = match profile.metadata {
                Some(ref metadata) => column![
                    profile.image.view().width(iced::Length::Fill).height(70),
                    text(metadata.render_name())
                ]
                .into(),
                None => text(profile.secret_key.pubkey().to_npub())
                    .width(iced::Length::Fill)
                    .wrapping(text::Wrapping::Glyph)
                    .into(),
            };

            column![
                name_and_or_image,
                button("Logout")
                    .width(iced::Length::Fill)
                    .on_press(Message::Logout)
            ]
            .width(70)
            .into()
        }
    };

    let footer = row![
        text(
            state
                .error
                .as_deref()
                .map(|s| s.to_owned())
                .unwrap_or("".to_string())
        ),
        space().width(iced::Length::Fill),
        profile,
    ]
    .spacing(10)
    .align_y(iced::Alignment::Center);

    let r: Element<'x, Message> = container(
        column![
            container(main).height(iced::Length::FillPortion(8)),
            footer.height(iced::Length::FillPortion(2))
        ]
        .spacing(20)
        .align_x(iced::Alignment::Center),
    )
    .align_x(iced::Alignment::Center)
    .align_y(iced::Alignment::Center)
    .padding(20)
    .height(iced::Length::Fill)
    .into();

    r.explain(color!(0, 104, 49))
}
