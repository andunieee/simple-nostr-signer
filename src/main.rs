pub use crate::state::*;
pub use crate::update::*;
pub use crate::view::*;

mod lazy_image;
mod state;
mod update;
mod util;
mod view;

pub fn main() -> iced::Result {
    iced::application(State::default, update, view)
        .title(title)
        .run()
}

fn title(_state: &State) -> String {
    String::from("Simple Nostr Signer")
}
