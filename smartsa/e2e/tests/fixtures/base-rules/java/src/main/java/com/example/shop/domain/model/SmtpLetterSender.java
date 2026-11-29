package com.example.shop.domain.model;

// source: invented
public class SmtpLetterSender {

    private final SmtpClient smtp;

    public SmtpLetterSender(SmtpClient smtp) {
        this.smtp = smtp;
    }

    public void deliver(String to, String subject, String text) {
        smtp.connect();
        smtp.write(to, subject, text);
        smtp.quit();
    }
}
