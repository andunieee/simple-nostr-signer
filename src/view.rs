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
            ]
              .spacing(20)
              .into()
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
                    column![
                        text("Optionally, type a password to store your key encrypted on disk:"),
                        text_input("supersecretpassword", &passw)
                            .on_input(Message::PasswordChanged)
                            .on_submit(Message::Submit),
                    ]
                } else {
                    column![space()]
                }
                .spacing(10)
                .padding(30)
                .align_x(iced::Alignment::Center),
            ]
            .spacing(20)
            .align_x(iced::Alignment::Center).into()
        }
        Screen::Main => {
            let mut log = column![].spacing(2).height(iced::Length::Fill).clip(true).width(iced::Length::Fill);
            for entry in &state.logs {
                log = log.push(text(entry));
            }

            let logbox = container(log)
                .style(|_| iced::widget::container::Style {
                    border: iced::Border {
                        color: color!(207, 166, 96),
                        width: 2.0,
                        radius: iced::border::Radius::new(5)
                    },
                    background: Some(iced::Background::Color(color!(210, 180, 140))),
                    ..Default::default()
                });

            column![
                text("Copy this code and paste it into others apps in order to use them:"),
                text_input("", "bunker://"),
                logbox,
            ].spacing(10).into()
        }
    };

    let profile: Element<'x, Message> = match state.user {
        None => space().into(),
        Some(ref current) => {
            let name_and_or_image: Element<'x, Message> = column![
                current
                    .avatar
                    .view()
                    .width(iced::Length::Fill)
                    .content_fit(iced::ContentFit::Cover),
                text(current.profile.render_name())
                    .size(12)
                    .width(iced::Length::Fill)
                    .wrapping(text::Wrapping::Glyph)
            ]
            .into();

            column![
                name_and_or_image,
                button(text("Logout").size(13.5))
                    .width(iced::Length::Fill)
                    .height(30)
                    .on_press(Message::Logout)
            ]
            .width(65)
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
        )
        .color(color!(129, 57, 32)),
        space().width(iced::Length::Fill),
        profile,
    ]
    .spacing(10)
    .align_y(iced::Alignment::Center);

    container(
        column![
            container(main).height(iced::Length::Fill),
            footer.height(120)
        ]
        .spacing(20)
        .align_x(iced::Alignment::Center),
    )
    .align_x(iced::Alignment::Center)
    .align_y(iced::Alignment::Center)
    .padding(20)
    .height(iced::Length::Fill)
    .into()
}
