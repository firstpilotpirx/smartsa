package com.example.shop.settings;

import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Component;

// source: invented
@Component
public class PaymentGatewaySettings {

    @Value("${payment.gateway.url:http://localhost:8080}")
    private String gatewayUrl;

    @Value("${payment.gateway.timeout-seconds:10}")
    private int timeoutSeconds;

    public String gatewayUrl() {
        return gatewayUrl;
    }
}
