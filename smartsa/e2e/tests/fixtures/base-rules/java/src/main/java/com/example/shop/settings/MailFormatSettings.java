package com.example.shop.settings;

import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Component;

// source: invented
@Component
public class MailFormatSettings {

    @Value("${mail.format.sender}")
    private String sender;

    @Value("${mail.format.footer:}")
    private String footer;

    public String footer() {
        return footer;
    }
}
