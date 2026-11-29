package com.example.shop.billing;

// source: invented
public class InvoiceMapper {

    private final InvoiceStore invoices;
    private final LedgerClient ledger;

    public InvoiceMapper(InvoiceStore invoices, LedgerClient ledger) {
        this.invoices = invoices;
        this.ledger = ledger;
    }

    public void forwardOpenInvoices() {
        for (Invoice invoice : invoices.open()) {
            ledger.post(invoice.number(), invoice.total());
            invoices.markForwarded(invoice.number());
        }
    }
}
