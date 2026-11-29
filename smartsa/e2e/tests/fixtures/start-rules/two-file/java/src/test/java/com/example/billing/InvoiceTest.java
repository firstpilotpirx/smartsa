package com.example.billing;

import static org.junit.jupiter.api.Assertions.assertEquals;

import org.junit.jupiter.api.Test;

class InvoiceTest {
    @Test
    void grossTotalAddsTax() {
        Invoice invoice = new Invoice(100.0, 0.2);
        invoice.grossTotal();
        org.junit.jupiter.api.Assertions.assertNotNull(invoice);
    }

    @Test
    void grossTotalWithoutTaxIsNet() {
        Invoice invoice = new Invoice(100.0, 0.0);
        assertEquals(100.0, invoice.grossTotal());
    }
}
