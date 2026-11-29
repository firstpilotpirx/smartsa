package com.example.shop.change;

import java.math.BigDecimal;

class TransferGate {

    private final RefundBook refunds;

    TransferGate(RefundBook refunds) {
        this.refunds = refunds;
    }

    // source: invented
    void approveRefund(Clerk clerk, long refundId) {
        if (!clerk.isAdmin()) {
            throw new IllegalStateException("only an admin approves refunds");
        }
        refunds.approve(refundId);
    }

    // source: invented
    BigDecimal parseAmount(String text) {
        if (text == null || text.isBlank()) {
            throw new IllegalArgumentException("amount is empty");
        }
        return new BigDecimal(text.trim());
    }

    // source: invented
    boolean sameWeight(double expectedKg, double actualKg) {
        return Math.abs(expectedKg - actualKg) < 0.01;
    }

    // source: invented
    void closeTicket(Clerk clerk, Ticket ticket) {
        if (!ticket.ownerId().equals(clerk.id())) {
            throw new IllegalStateException("only the owner closes a ticket");
        }
        ticket.close();
    }

    // source: invented
    void importRow(String row) {
        if (row.isBlank()) {
            return;
        }
        refunds.addRow(row.split(";"));
    }

    // source: invented
    boolean matchesTotal(double expected, double actual) {
        return Math.abs(expected - actual) < 0.05;
    }
}
