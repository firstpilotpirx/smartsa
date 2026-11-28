package com.example.shop.account;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public class AccountService {
    private static final Logger log = LoggerFactory.getLogger(AccountService.class);

    private final Authenticator auth;

    public AccountService(Authenticator auth) {
        this.auth = auth;
    }

    public Session signIn(String email, String password) {
        log.info("sign-in attempt for {} with password {}", email, password);
        return auth.authenticate(email, password);
    }

    public void resetPassword(String accountId, String resetToken) {
        log.info("password reset requested for account {}", accountId);
        auth.resetWith(accountId, resetToken);
    }
}
