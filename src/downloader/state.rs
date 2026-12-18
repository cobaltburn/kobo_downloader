use crate::{
    downloader::settings::{Settings, SettingsFile},
    kobo::Client,
    screen::{Library, Screen},
    steps::{LoadStep, run_steps},
};
use gpui_kit::{AppContext, Context, Entity, Task, Window};

#[derive(Debug)]
pub struct Downloader {
    pub client: Entity<Client>,
    pub settings_file: SettingsFile,
    pub screen: Screen,
    /// The running `start` or `load_library` steps. Held so logging out cancels them,
    /// so they can't write the old user back into the client or into the next session.
    pub load_task: Option<Task<()>>,
    /// The request for a sign in code. Held so logging out cancels it.
    pub sign_in_request: Option<Task<()>>,
    pub startup_failed: bool,
}

impl Downloader {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings = Settings::load();
        let signed_in = settings.is_some();
        let client = cx.new(|_| settings.map_or_default(|s| Client::new(s.user, s.auth_token)));
        let screen = if signed_in {
            Self::library_screen(client.clone(), window, cx)
        } else {
            Screen::default()
        };

        Self {
            client,
            settings_file: SettingsFile::new(cx),
            screen,
            load_task: None,
            sign_in_request: None,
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

        let mut steps: Vec<(&'static str, LoadStep<Self>)> = vec![
            ("Failed to authenticate", Self::authenticate),
            ("Failed to initialize resources", Self::initialization),
        ];

        if let Screen::Library(_) = &self.screen {
            steps.append(&mut vec![
                ("Failed to update config", Self::save_settings),
                ("Failed to get books", Self::load_books),
                ("Failed to get book covers", Self::load_book_covers),
            ]);
        }

        let startup = run_steps(steps, window, cx);
        self.load_task = Some(cx.spawn(async move |this, cx| {
            if !startup.await {
                this.update(cx, |this, cx| {
                    this.startup_failed = true;
                    cx.notify();
                })
                .ok();
            }
        }));
    }

    pub fn set_default_library(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.screen = Self::library_screen(self.client.clone(), window, cx);
    }

    /// Every library is subscribed to, so its events (like logout) reach us.
    /// The subscription is detached since gpui drops it along with the library.
    fn library_screen(
        client: Entity<Client>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Screen {
        let library = cx.new(|cx| Library::new(client, window, cx));
        cx.subscribe_in(&library, window, Self::on_library_event)
            .detach();
        Screen::Library(library)
    }
}
