package com.example.shop.payment;

import jakarta.persistence.*;

// source: invented
@Entity
@Table(name = "payments")
public class PaymentEntry {

    @Id
    private Long id;
    private String reference;
    private long amountCents;

    protected PaymentEntry() {
    }

    public String reference() {
        return reference;
    }
}
