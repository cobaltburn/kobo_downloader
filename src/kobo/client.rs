use std::{env, path::PathBuf, sync::LazyLock};
use url::Url;

mod middleware;
pub mod request;
mod state;
mod update;

pub use state::*;

const TOKEN_TYPE: &str = "Bearer";
const SYNC_TOKEN_HEADER: &str = "x-kobo-synctoken";
const SYNC_HEADER: &str = "x-kobo-sync";
static TEMP_DIR: LazyLock<PathBuf> = LazyLock::new(env::temp_dir);

pub static STORE_API: LazyLock<Url> =
    LazyLock::new(|| Url::parse("https://storeapi.kobo.com/").expect("Invalid url"));
pub const INITIALIZATION: &str = "v1/initialization";
pub const AUTH: &str = "v1/auth/device";
pub const REFRESH: &str = "v1/auth/refresh";
