use crate::{downloader::Downloader, error::Result};
use gpui_kit::{
    AppContext as _, TaskExt, WindowOptions, application, assets::Assets, init, open_window,
};
use std::{fs::File, sync::Mutex};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt as _, util::SubscriberInitExt as _};

mod dialogs;
mod downloader;
mod error;
mod kobo;
mod screen;
mod steps;
mod theme;
mod widget;

const LOG_FILE: &str = "kobo_downloader.log";

fn main() -> Result<()> {
    let log_file = File::options().create(true).append(true).open(LOG_FILE)?;

    tracing_subscriber::registry()
        .with(EnvFilter::new(
            "kobo_downloader=debug,reqwest_retry=warn,error",
        ))
        .with(tracing_subscriber::fmt::layer())
        .with(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_writer(Mutex::new(log_file)),
        )
        .init();
    application().with_assets(Assets).run(|cx| {
        init(cx);
        theme::init_themes(cx);

        open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| Downloader::init(window, cx))
        })
        .detach_and_log_err(cx);
    });
    Ok(())
}
