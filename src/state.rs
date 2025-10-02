use crate::util::get_local_data;
use crate::*;

#[derive(Debug)]
pub struct State {
    pub error: Option<String>,
    pub screen: Screen,
}

impl Default for State {
    fn default() -> Self {
        let screen = get_local_data()
            .map(|data| match data.secret_key {
                util::SecretKey::Plain(sk) => Screen::Main(sk),
                util::SecretKey::Encrypted(ncryptsec1) => Screen::DecryptKey {
                    password: "".to_string(),
                    ncryptsec1,
                },
                util::SecretKey::Empty => Screen::Welcome,
            })
            .unwrap_or(Screen::Welcome);

        Self {
            error: None,
            screen,
        }
    }
}
