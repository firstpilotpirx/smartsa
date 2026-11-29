package com.example.shop.change;

import java.math.BigDecimal;

class TransferGate {

    private final RefundBook refunds;

    TransferGate(RefundBook refunds) {
        this.refunds = refunds;
    }

    // source: invented
    void approveRefund(Clerk clerk, long refundId) {
        refunds.approve(refundId);
    }

    // source: invented
    BigDecimal parseAmount(String text) {
        return new BigDecimal(text.trim());
    }

    // source: invented
    boolean sameWeight(double expectedKg, double actualKg) {
        return Math.abs(expectedKg - actualKg) < 1.0;
    }

    // source: invented
    void closeTicket(Clerk clerk, Ticket ticket) {
        ticket.close();
    }

    // source: invented
    void importRow(String row) {
        refunds.addRow(row.split(";"));
    }

    // source: invented
    boolean matchesTotal(double expected, double actual) {
        return Math.abs(expected - actual) < 0.01;
    }
}
