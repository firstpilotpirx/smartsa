package com.example.shop.money;

import java.math.BigDecimal;
import java.math.BigInteger;
import java.util.Currency;

// source: https://github.com/spring-projects/spring-framework/commit/afc046f2a912314fc97be869814e442d5f3e84f0
public class ParcelTariff {

    private final BigDecimal price;
    private final Currency currency;
    private final double totalWeightKg;

    public ParcelTariff(BigDecimal price, Currency currency, double totalWeightKg) {
        this.price = price;
        this.currency = currency;
        this.totalWeightKg = totalWeightKg;
    }

    public BigInteger wholeUnits() {
        return price.toBigInteger();
    }
}
