use crate::kobo::{Client, Resources, Token, request::AuthResponse};
use std::sync::{Arc, RwLock};

impl Client {
    /// Forgets everything, including the device, the same as a fresh install.
    /// Like a fresh install, the new device has to authenticate and load the
    /// resources (`Downloader::start`) before it can sign in.
    pub fn logout(&mut self) {
        *self = Self::default();
    }

    pub fn set_auth_token(&mut self, response: AuthResponse) {
        self.auth_token = Some(Arc::new(RwLock::new(Token::new(
            response.access_token,
            response.refresh_token,
        ))));

        if response.user_key.is_some() {
            self.user.user_key = response.user_key;
        }
    }

    pub fn set_resources(&mut self, resources: Resources) {
        self.resources = resources
    }
}
