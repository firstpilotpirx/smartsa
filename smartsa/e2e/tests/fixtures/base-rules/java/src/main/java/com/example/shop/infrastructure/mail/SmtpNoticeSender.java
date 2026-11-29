package com.example.shop.infrastructure.mail;

// source: invented
public class SmtpNoticeSender {

    private final SmtpClient smtp;

    public SmtpNoticeSender(SmtpClient smtp) {
        this.smtp = smtp;
    }

    public void deliver(String to, String subject, String text) {
        smtp.connect();
        smtp.write(to, subject, text);
        smtp.quit();
    }
}
