use crate::{
    error::{Error, Result},
    kobo::{
        Resources, Token, User,
        client::middleware::{AuthInit, AuthRetryMiddleware},
    },
};
use reqwest_middleware::{ClientBuilder, ClientWithMiddleware};
use std::sync::{Arc, RwLock};

#[derive(Debug, Clone)]
pub struct Client {
    pub user: User,
    pub resources: Resources,
    pub client: reqwest::Client,
    pub auth_token: Option<Arc<RwLock<Token>>>,
}

impl Client {
    pub fn new(user: User, token: Option<Token>) -> Self {
        let client = reqwest::Client::builder()
            .cookie_store(true)
            .build()
            .expect("Invalid client");

        Self {
            client,
            user,
            resources: Resources::default(),
            auth_token: token.map(|token| Arc::new(RwLock::new(token))),
        }
    }

    pub fn client_with_auth(&self) -> Result<ClientWithMiddleware> {
        let auth_token = self
            .auth_token
            .as_ref()
            .ok_or(Error::error("Auth token has not been set"))?;

        let client = ClientBuilder::new(self.client.clone())
            .with(AuthRetryMiddleware {
                token: auth_token.clone(),
                refresh_url: self.resources.device_refresh.clone(),
                client: self.client.clone(),
            })
            .with_init(AuthInit(auth_token.clone()))
            .build();
        Ok(client)
    }
}

impl Default for Client {
    fn default() -> Self {
        let client = reqwest::Client::builder()
            .cookie_store(true)
            .build()
            .expect("Invalid client");

        Self {
            client,
            user: Default::default(),
            resources: Default::default(),
            auth_token: Default::default(),
        }
    }
}
