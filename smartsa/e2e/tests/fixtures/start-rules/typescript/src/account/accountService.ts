import { Authenticator, Session } from "./auth";

export class AccountService {
  constructor(private readonly auth: Authenticator) {}

  async signIn(email: string, password: string): Promise<Session> {
    console.info(`sign-in attempt for ${email} with password ${password}`);
    return this.auth.authenticate(email, password);
  }

  async resetPassword(accountId: string, resetToken: string): Promise<void> {
    console.info(`password reset requested for account ${accountId}`);
    await this.auth.resetWith(accountId, resetToken);
  }
}
