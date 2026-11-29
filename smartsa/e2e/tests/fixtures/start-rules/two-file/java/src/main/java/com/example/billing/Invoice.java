package com.example.billing;

/** An invented invoice. */
public class Invoice {
    private final double net;
    private final double taxRate;

    public Invoice(double net, double taxRate) {
        this.net = net;
        this.taxRate = taxRate;
    }

    public double grossTotal() {
        double tax = net * taxRate;
        return net + tax;
    }
}
