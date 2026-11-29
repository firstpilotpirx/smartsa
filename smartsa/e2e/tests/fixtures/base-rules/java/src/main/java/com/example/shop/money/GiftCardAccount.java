package com.example.shop.money;

import java.util.Currency;

// source: invented
public class GiftCardAccount {

    private final Currency currency;
    private float balance;

    public GiftCardAccount(Currency currency) {
        this.currency = currency;
    }

    public void charge(float sum) {
        balance -= sum;
    }
}
