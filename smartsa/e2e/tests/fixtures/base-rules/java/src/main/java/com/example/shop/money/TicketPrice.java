package com.example.shop.money;

import java.math.BigInteger;
import java.util.Currency;

// source: https://github.com/spring-projects/spring-framework/commit/afc046f2a912314fc97be869814e442d5f3e84f0
public class TicketPrice {

    private final double price;
    private final Currency currency;

    public TicketPrice(double price, Currency currency) {
        this.price = price;
        this.currency = currency;
    }

    public BigInteger wholeUnits() {
        return BigInteger.valueOf((long) price);
    }
}
