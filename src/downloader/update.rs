use crate::{
    downloader::{CONFIG_FILE, Downloader, InitStep, settings::Settings},
    error::Result,
    kobo::request::{SignInSession, UserInfo, poll_activation},
    screen::{Screen, SignIn},
};
use async_compat::Compat;
use futures::StreamExt;
use gpui_kit::{AppContext as _, ClickEvent, Context, Task, Window};
use smol::fs;

impl Downloader {
    pub fn authenticate(&self, cx: &mut Context<Self>) -> Task<Result<()>> {
        let client = self.client.clone();
        cx.spawn(async move |this, cx| {
            let response = Compat::new(client.authenticate()).await?;
            this.update(cx, |this, cx| {
                this.client.set_auth_token(response);
                cx.notify();
            })?;

            Ok(())
        })
    }

    pub fn initialization(&self, cx: &mut Context<Self>) -> Task<Result<()>> {
        let client = self.client.clone();
        cx.spawn(async move |this, cx| {
            let resources = Compat::new(client.initialization()).await?;
            log::info!("resources: {resources:#?}");
            this.update(cx, |this, cx| {
                this.client.set_resources(resources);
                cx.notify();
            })?;
            Ok(())
        })
    }

    pub fn set_books(&self, cx: &mut Context<Self>) -> Task<Result<()>> {
        let Screen::Library(library) = self.screen.clone() else {
            return Task::ready(Ok(()));
        };

        let client = self.client.clone();
        cx.spawn(async move |_, cx| {
            let books = Compat::new(client.get_book_list()).await?;
            library.update(cx, |this, cx| {
                this.books = books;
                cx.notify();
            });
            Ok(())
        })
    }

    pub fn set_book_covers(&self, cx: &mut Context<Self>) -> Task<Result<()>> {
        let Screen::Library(library) = self.screen.clone() else {
            return Task::ready(Ok(()));
        };
        let cover_ids: Vec<_> = library.read_with(cx, |this, _| {
            this.cover_ids().map(ToString::to_string).collect()
        });
        let client = self.client.clone();
        cx.spawn(async move |_, cx| {
            let mut stream = client.book_cover_stream(&cover_ids);

            while let Some(response) = Compat::new(stream.next()).await {
                match response {
                    Ok((bytes, id)) => library.update(cx, |this, cx| {
                        this.set_book_cover(id, bytes);
                        cx.notify();
                    }),
                    Err(error) => log::error!("{}", error),
                }
            }

            Ok(())
        })
    }

    pub fn save_settings(&self, cx: &mut Context<Self>) -> Task<Result<()>> {
        let auth_token = self
            .client
            .auth_token
            .as_ref()
            .map(|token| token.read().unwrap().clone());

        let settings = Settings {
            user: self.client.user.clone(),
            auth_token,
        };

        cx.background_spawn(async move {
            let contents = serde_json::to_string_pretty(&settings)?;
            if let Some(dir) = CONFIG_FILE.parent() {
                fs::create_dir_all(dir).await?;
            }
            fs::write(&*CONFIG_FILE, contents.as_str()).await?;
            Ok(())
        })
    }

    pub fn retry_start(&mut self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.startup_failed {
            return;
        }
        self.start(window, cx);
        cx.notify();
    }

    /// The sign in url only exists once `initialization` has finished.
    pub fn can_sign_in(&self) -> bool {
        !self.signing_in && !self.client.resources.sign_in_page.is_empty()
    }

    pub fn active_on_web(&mut self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_sign_in() {
            return;
        }
        self.signing_in = true;
        cx.notify();

        let client = self.client.clone();
        let request = cx.background_spawn(Compat::new(async move { client.start_sign_in().await }));
        cx.spawn_in(window, async move |this, cx| {
            let result = request.await;
            this.update_in(cx, |this, window, cx| {
                this.signing_in = false;
                match result {
                    Ok(session) => this.show_sign_in(session, window, cx),
                    Err(error) => error.prompt("Failed to get login information", window, cx),
                }
                cx.notify();
            })
        })
        .detach();
    }

    fn show_sign_in(&mut self, session: SignInSession, window: &Window, cx: &mut Context<Self>) {
        let SignInSession {
            qr_code,
            code,
            poll_url,
        } = session;

        let http = self.client.client.clone();
        let poll = cx.background_spawn(Compat::new(poll_activation(http, poll_url)));
        let poll_task = cx.spawn_in(window, async move |this, cx| {
            let result = poll.await;
            this.update_in(cx, |this, window, cx| {
                this.finish_sign_in(result, window, cx)
            })
            .ok();
        });

        self.screen = Screen::SignIn(cx.new(|_| SignIn::new(qr_code, code, poll_task)));
    }

    fn finish_sign_in(
        &mut self,
        result: Result<Option<UserInfo>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(Some(user)) => {
                self.client
                    .user
                    .update_user_info(user.email, user.user_key, user.user_id);
                self.load_libary(window, cx);
            }
            Ok(None) => self.screen = Screen::Landing,
            Err(error) => {
                self.screen = Screen::Landing;
                error.prompt("Failed to sign in", window, cx);
            }
        }
        cx.notify();
    }

    pub fn load_libary(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_default_library(window, cx);
        let steps: Vec<(&'static str, InitStep)> = vec![
            ("Failed to authenticate", Self::authenticate),
            ("Failed to update config", Self::save_settings),
            ("Failed to get books", Self::set_books),
            ("Failed to get book covers", Self::set_book_covers),
        ];

        cx.spawn_in(window, async move |this, cx| {
            for (title, step) in steps {
                let result = match this.update(cx, |this, cx| step(this, cx)) {
                    Ok(task) => task.await,
                    Err(error) => Err(error.into()),
                };
                if let Err(error) = result {
                    error.display_error(title, cx);
                    break;
                }
            }
        })
        .detach();
    }
}
