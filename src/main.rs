pub use crate::state::*;
pub use crate::update::*;
pub use crate::view::*;

mod lazy_image;
mod nostr;
mod state;
mod update;
mod util;
mod view;

pub fn main() -> iced::Result {
    iced::application(Boot, update, view)
        .title(title)
        .window_size(iced::Size::new(370.0, 490.0))
        .run()
}

struct Boot;

impl iced::application::BootFn<State, Message> for Boot {
    fn boot(&self) -> (State, iced::Task<Message>) {
        State::new()
    }
}

fn title(_state: &State) -> String {
    String::from("Simple Nostr Signer")
}
