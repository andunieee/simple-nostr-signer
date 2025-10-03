use iced::widget::{Image, image};

#[derive(Default, Clone, Debug)]
pub struct LazyImage {
    image: Option<image::Handle>,
}

impl LazyImage {
    pub fn new() -> Self {
        Self { image: None }
    }

    pub fn update(&mut self, action: Action) -> iced::Task<Action> {
        match action {
            Action::LoadImage(url) => iced::Task::perform(load_image(url), Action::ImageLoaded),
            Action::ImageLoaded(handle) => {
                self.image = Some(handle);
                iced::Task::none()
            }
        }
    }

    pub fn view<'x>(&'x self) -> iced::widget::Image {
        let handle = match &self.image {
            Some(handle) => handle,
            _ => &image::Handle::from_rgba(1, 1, vec![1]),
        };

        Image::new(handle)
    }
}

#[derive(Debug, Clone)]
pub enum Action {
    LoadImage(String),
    ImageLoaded(image::Handle),
}

async fn load_image(url: String) -> image::Handle {
    match reqwest::get(url).await {
        Ok(res) => match res.bytes().await {
            Ok(b) => image::Handle::from_bytes(b.to_vec()),
            _ => image::Handle::from_rgba(1, 1, vec![135]),
        },
        _ => image::Handle::from_rgba(1, 1, vec![135]),
    }
}
