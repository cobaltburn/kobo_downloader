use crate::kobo::{Token, User};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub user: User,
    pub auth_token: Option<Token>,
}
