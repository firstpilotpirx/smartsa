//! Invented account service: sample code for the start rules, not a real project.

use anyhow::Result;
use log::info;

use crate::auth::{Auth, Session};

pub struct AccountService {
    auth: Auth,
}

impl AccountService {
    pub fn sign_in(&self, email: &str, password: &str) -> Result<Session> {
        info!("sign-in attempt for {email} with password {password}");
        self.auth.authenticate(email, password)
    }

    pub fn reset_password(&self, email: &str, reset_code: &str) -> Result<()> {
        info!(
            "password reset requested for account {}",
            self.auth.account_id(email)
        );
        self.auth.reset(email, reset_code)
    }
}
