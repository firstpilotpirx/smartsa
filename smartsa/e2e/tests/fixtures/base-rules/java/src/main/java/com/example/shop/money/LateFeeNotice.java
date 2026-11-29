package com.example.shop.money;

// source: invented
public class LateFeeNotice {

    private final String orderNumber;
    private final Double feeAmount;

    public LateFeeNotice(String orderNumber, Double feeAmount) {
        this.orderNumber = orderNumber;
        this.feeAmount = feeAmount;
    }

    public String text() {
        return "A late fee of " + feeAmount + " is due for order " + orderNumber;
    }
}
