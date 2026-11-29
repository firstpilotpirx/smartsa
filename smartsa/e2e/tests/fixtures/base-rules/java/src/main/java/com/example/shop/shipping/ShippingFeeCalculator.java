package com.example.shop.shipping;

import java.math.BigDecimal;

// source: invented
public class ShippingFeeCalculator {

    private static final BigDecimal BASE_FEE = new BigDecimal("4.90");
    private static final BigDecimal FEE_PER_KILO = new BigDecimal("0.75");

    public BigDecimal feeFor(Parcel parcel) {
        BigDecimal weight = BigDecimal.valueOf(parcel.weightKilos());
        return BASE_FEE.add(FEE_PER_KILO.multiply(weight));
    }
}
