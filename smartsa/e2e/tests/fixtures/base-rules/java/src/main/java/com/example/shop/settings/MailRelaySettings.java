package com.example.shop.settings;

import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Component;

// source: invented
@Component
public class MailRelaySettings {

    @Value("${mail.relay.host}")
    private String relayHost;

    @Value("${mail.relay.password:changeme}")
    private String relayPassword;

    public String relayHost() {
        return relayHost;
    }
}
