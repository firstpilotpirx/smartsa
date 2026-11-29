package com.example.shop.money;

// source: invented
public class CardFeePolicy {

    /** Share of the payment the card network keeps, 0.015 for 1.5 percent. */
    private final double feeRatio;

    public CardFeePolicy(double feeRatio) {
        this.feeRatio = feeRatio;
    }

    public Money feeOf(Money payment) {
        return payment.times(feeRatio);
    }
}
