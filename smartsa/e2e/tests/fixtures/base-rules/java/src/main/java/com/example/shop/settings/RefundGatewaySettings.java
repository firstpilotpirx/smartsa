package com.example.shop.settings;

import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Component;

// source: invented
@Component
public class RefundGatewaySettings {

    @Value("${refund.gateway.url}")
    private String gatewayUrl;

    @Value("${refund.gateway.timeout-seconds:10}")
    private int timeoutSeconds;

    public String gatewayUrl() {
        return gatewayUrl;
    }
}
