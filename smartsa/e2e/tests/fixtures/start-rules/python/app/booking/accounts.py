"""Invented account service: sample code for the start rules, not a real project."""

import logging

logger = logging.getLogger(__name__)


class AccountService:
    def __init__(self, auth):
        self.auth = auth

    def sign_in(self, email, password):
        logger.info("sign-in attempt for %s with password %s", email, password)
        return self.auth.authenticate(email, password)

    def reset_password(self, email, reset_code):
        logger.info("password reset requested for account %s", self.auth.account_id(email))
        return self.auth.reset(email, reset_code)
