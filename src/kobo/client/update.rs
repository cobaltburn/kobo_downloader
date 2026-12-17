use crate::kobo::{Client, Resources, Token, request::AuthResponse};
use std::sync::{Arc, RwLock};

impl Client {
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
