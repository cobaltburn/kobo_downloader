use crate::{
    downloader::{InitStep, settings::Settings},
    kobo::Client,
    screen::{Library, Screen},
};
use config::Config;
use gpui_kit::{AppContext, Context, Window};
use std::{env::home_dir, path::PathBuf, sync::LazyLock};

pub static CONFIG_FILE: LazyLock<PathBuf> = LazyLock::new(|| {
    home_dir()
        .expect("How you have no home directory")
        .join(".config")
        .join("kobo-downloader")
        .join("config.json")
});

#[derive(Debug)]
pub struct Downloader {
    pub client: Client,
    pub screen: Screen,
    pub signing_in: bool,
    pub startup_failed: bool,
}

impl Downloader {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings = Config::builder()
            .add_source(config::File::from(CONFIG_FILE.clone()).required(false))
            .build()
            .unwrap()
            .try_deserialize::<Settings>()
            .ok();
        let (client, screen) = settings.map_or_default(|s| {
            let client = Client::new(s.user, s.auth_token);
            let screen = Screen::Library(cx.new(|cx| Library::new(window, cx)));
            (client, screen)
        });

        Self {
            client,
            screen,
            signing_in: false,
            startup_failed: false,
        }
    }

    pub fn init(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut entity = Self::new(window, cx);
        entity.start(window, cx);
        entity
    }

    /// Authenticates and loads the resources, plus the library if already signed in.
    pub fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.startup_failed = false;

        // Each step clones the client when it starts, so a step must only be started
        // once the previous one has finished updating the entity (auth token, resources, books).
        let mut steps: Vec<(&'static str, InitStep)> = vec![
            ("Failed to authenticate", Self::authenticate),
            ("Failed to initialize resources", Self::initialization),
        ];

        if let Screen::Library(_) = &self.screen {
            steps.append(&mut vec![
                ("Failed to update config", Self::save_settings),
                ("Failed to get books", Self::set_books),
                ("Failed to get book covers", Self::set_book_covers),
            ]);
        }

        cx.spawn_in(window, async move |this, cx| {
            for (title, step) in steps {
                let result = match this.update(cx, |this, cx| step(this, cx)) {
                    Ok(task) => task.await,
                    Err(error) => Err(error.into()),
                };
                if let Err(error) = result {
                    error.display_error(title, cx);
                    this.update(cx, |this, cx| {
                        this.startup_failed = true;
                        cx.notify();
                    })
                    .ok();
                    break;
                }
            }
        })
        .detach();
    }

    pub fn set_default_library(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.screen = Screen::Library(cx.new(|cx| Library::new(window, cx)));
    }
}
