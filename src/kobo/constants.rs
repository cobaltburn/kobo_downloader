//! Values the Kobo store API expects, in one place.

use std::sync::LazyLock;
use url::Url;

// Endpoints used before `v1/initialization` has returned the full list of `Resources`.

pub static STORE_API: LazyLock<Url> =
    LazyLock::new(|| Url::parse("https://storeapi.kobo.com/").expect("Invalid url"));
pub const INITIALIZATION: &str = "v1/initialization";
pub const AUTH: &str = "v1/auth/device";
pub const REFRESH: &str = "v1/auth/refresh";

// Authentication and library sync.

pub const TOKEN_TYPE: &str = "Bearer";
pub const SYNC_TOKEN_HEADER: &str = "x-kobo-synctoken";
pub const SYNC_HEADER: &str = "x-kobo-sync";

// The device this app identifies itself as.

pub const AFFILIATE: &str = "Kobo";
pub const APPLICATION_VERSION: &str = "4.38.23171";
pub const DEFAULT_PLATFORM_ID: &str = "00000000-0000-0000-0000-000000000373";
pub const DISPLAY_PROFILE: &str = "Android";
// pub const DEVICE_MODEL: &str = "Kobo Aura ONE";
pub const DEVICE_OS: &str = "3.0.35+";
pub const DEVICE_OS_VERSION: &str = "NA";
// pub const USER_AGENT: &str = "Mozilla/5.0 (Linux; U; Android 2.0; en-us;) AppleWebKit/538.1 (KHTML, like Gecko) Version/4.0 Mobile Safari/538.1 (Kobo Touch 0373/4.38.23171)";
