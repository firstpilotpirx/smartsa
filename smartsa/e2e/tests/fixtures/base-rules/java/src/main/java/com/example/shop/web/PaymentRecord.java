package com.example.shop.web;

import jakarta.persistence.*;

// source: invented
@Entity
@Table(name = "payments")
public class PaymentRecord {

    @Id
    private Long id;
    private String reference;
    private long amountCents;

    protected PaymentRecord() {
    }

    public String reference() {
        return reference;
    }
}
