use crate::{
    dialogs::{ErrorDialog as _, TaskExt as _},
    downloader::{Downloader, settings::Settings},
    error::Result,
    kobo::request::{SignInSession, UserInfo, poll_activation},
    screen::{Library, LibraryEvent, LoadStep, Screen, SignIn},
};
use async_compat::Compat;
use futures::StreamExt;
use gpui_kit::{App, AppContext as _, ClickEvent, Context, Entity, Task, Window};

impl Downloader {
    pub fn on_library_event(
        &mut self,
        _: &Entity<Library>,
        event: &LibraryEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            LibraryEvent::Logout => self.logout(window, cx),
        }
    }

    /// Forgets the user and goes back to the landing screen.
    /// The saved settings are removed so the next launch doesn't sign them back in.
    /// The removal is queued after any save already in progress, so it always wins.
    pub fn logout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Anything still running belongs to the old user. Dropping the library also
        // cancels its refresh.
        self.load_task = None;
        self.sign_in_request = None;
        self.client.update(cx, |client, _| client.logout());
        self.screen = Screen::Landing;

        self.settings_file.remove(cx).detach_and_prompt_err(
            "Failed to remove saved login",
            window,
            cx,
        );

        // Set the new device up the same way a fresh install does.
        self.start(window, cx);
        cx.notify();
    }

    pub fn authenticate_in(&self, _: &mut Window, cx: &mut Context<Self>) -> Task<Result<()>> {
        self.authenticate(cx)
    }

    pub fn authenticate(&self, cx: &mut Context<Self>) -> Task<Result<()>> {
        let client = self.client.read(cx).clone();
        cx.spawn(async move |this, cx| {
            let response = Compat::new(client.authenticate()).await?;
            this.update(cx, |this, cx| {
                this.client
                    .update(cx, |client, _| client.set_auth_token(response));
                cx.notify();
            })?;

            Ok(())
        })
    }

    pub fn initialization_in(&self, _: &mut Window, cx: &mut Context<Self>) -> Task<Result<()>> {
        self.initialization(cx)
    }

    pub fn initialization(&self, cx: &mut Context<Self>) -> Task<Result<()>> {
        let client = self.client.read(cx).clone();
        cx.spawn(async move |this, cx| {
            let resources = Compat::new(client.initialization()).await?;
            log::info!("resources: {resources:#?}");
            this.update(cx, |this, cx| {
                this.client
                    .update(cx, |client, _| client.set_resources(resources));
                cx.notify();
            })?;
            Ok(())
        })
    }

    pub fn set_books(&self, window: &mut Window, cx: &mut Context<Self>) -> Task<Result<()>> {
        let Screen::Library(library) = &self.screen else {
            return Task::ready(Ok(()));
        };
        let library = library.clone();

        let client = self.client.read(cx).clone();
        cx.spawn_in(window, async move |_, cx| {
            let books = Compat::new(client.get_book_list()).await?;
            library.update_in(cx, |this, window, cx| {
                this.set_books(books, window, cx);
                cx.notify();
            })?;
            Ok(())
        })
    }

    pub fn set_book_covers_in(&self, _: &mut Window, cx: &mut Context<Self>) -> Task<Result<()>> {
        self.set_book_covers(cx)
    }

    pub fn set_book_covers(&self, cx: &mut Context<Self>) -> Task<Result<()>> {
        let Screen::Library(library) = &self.screen else {
            return Task::ready(Ok(()));
        };
        let library = library.clone();
        let cover_ids: Vec<_> = library.read_with(cx, |this, _| {
            this.cover_ids().map(ToString::to_string).collect()
        });
        let client = self.client.read(cx).clone();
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

    pub fn save_settings_in(&self, _: &mut Window, cx: &mut Context<Self>) -> Task<Result<()>> {
        self.save_settings(cx)
    }

    pub fn save_settings(&self, cx: &mut Context<Self>) -> Task<Result<()>> {
        // Logged out while loading, so don't bring the removed settings back.
        if !matches!(self.screen, Screen::Library(_)) {
            return Task::ready(Ok(()));
        }
        let client = self.client.read(cx);
        let auth_token = client
            .auth_token
            .as_ref()
            .map(|token| token.read().unwrap().clone());

        let settings = Settings {
            user: client.user.clone(),
            auth_token,
        };

        self.settings_file.save(settings, cx)
    }

    pub fn retry_start(&mut self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.startup_failed {
            return;
        }
        self.start(window, cx);
        cx.notify();
    }

    /// The sign in url only exists once `initialization` has finished.
    pub fn can_sign_in(&self, cx: &App) -> bool {
        self.sign_in_request.is_none() && !self.client.read(cx).resources.sign_in_page.is_empty()
    }

    pub fn active_on_web(&mut self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_sign_in(cx) {
            return;
        }

        let client = self.client.read(cx).clone();
        let request = cx.background_spawn(Compat::new(async move { client.start_sign_in().await }));
        self.sign_in_request = Some(cx.spawn_in(window, async move |this, cx| {
            let result = request.await;
            this.update_in(cx, |this, window, cx| {
                this.sign_in_request = None;
                match result {
                    Ok(session) => this.show_sign_in(session, window, cx),
                    Err(error) => error.prompt("Failed to get login information", window, cx),
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn show_sign_in(&mut self, session: SignInSession, window: &Window, cx: &mut Context<Self>) {
        let SignInSession {
            qr_code,
            code,
            poll_url,
        } = session;

        let http = self.client.read(cx).client.clone();
        let poll = cx.background_spawn(Compat::new(poll_activation(http, poll_url)));
        let poll_task = cx.spawn_in(window, async move |this, cx| {
            let result = poll.await;
            this.update_in(cx, |this, window, cx| {
                this.finish_sign_in(result, window, cx)
            })
            .ok();
        });

        self.screen = Screen::SignIn(SignIn::new(qr_code, code, poll_task));
    }

    fn finish_sign_in(
        &mut self,
        result: Result<Option<UserInfo>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(Some(user)) => {
                // The old code was used while a new one was loading, so it's not needed.
                self.sign_in_request = None;
                self.client.update(cx, |client, _| {
                    client
                        .user
                        .update_user_info(user.email, user.user_key, user.user_id)
                });
                self.load_library(window, cx);
            }
            Ok(None) => self.screen = Screen::Landing,
            Err(error) => {
                self.screen = Screen::Landing;
                error.prompt("Failed to sign in", window, cx);
            }
        }
        cx.notify();
    }

    pub fn load_library(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_default_library(window, cx);
        let steps: Vec<(&'static str, LoadStep<Self>)> = vec![
            ("Failed to authenticate", Self::authenticate_in),
            ("Failed to update config", Self::save_settings_in),
            ("Failed to get books", Self::set_books),
            ("Failed to get book covers", Self::set_book_covers_in),
        ];
        let load = self.run_steps(steps, window, cx);
        self.load_task = Some(cx.spawn(async move |_, _| {
            load.await;
        }));
    }

    /// Runs the steps in order, stopping at the first failure and showing its error.
    /// Resolves to whether they all succeeded.
    ///
    /// Each step clones the client when it starts, so a step must only be started
    /// once the previous one has finished updating the entity (auth token, resources, books).
    pub fn run_steps(
        &self,
        steps: Vec<(&'static str, LoadStep<Self>)>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Task<bool> {
        cx.spawn_in(window, async move |this, cx| {
            for (title, step) in steps {
                let result = match this.update_in(cx, |this, window, cx| step(this, window, cx)) {
                    Ok(task) => task.await,
                    Err(error) => Err(error.into()),
                };
                if let Err(error) = result {
                    error.display_error(title, cx);
                    return false;
                }
            }
            true
        })
    }
}
