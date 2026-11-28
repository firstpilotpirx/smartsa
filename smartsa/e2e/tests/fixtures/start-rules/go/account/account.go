package account

import "log/slog"

type AccountService struct {
	auth *Authenticator
	log  *slog.Logger
}

func (s *AccountService) SignIn(email, password string) (*Session, error) {
	s.log.Info("sign-in attempt", "email", email, "password", password)
	return s.auth.CheckCredentials(email, password)
}

func (s *AccountService) ResetPassword(userID int64, newPassword string) error {
	s.log.Info("password reset", "user_id", userID)
	return s.auth.StorePassword(userID, newPassword)
}
