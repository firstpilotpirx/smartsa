package com.example.shop.change;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.util.List;

class ReceiptBook {

    // source: invented
    long shippingCharge(int weightGrams) {
        if (weightGrams > 1000) {
            return 700;
        }
        return 350;
    }

    // source: invented
    long loyaltyPoints(long paidCents) {
        return paidCents / 100;
    }

    // source: invented
    long refundLimit(long paidCents, long feeCents) {
        long limit = paidCents;
        return limit;
    }

    // source: invented
    BigDecimal roundDiscount(BigDecimal discount) {
        return discount.setScale(2, RoundingMode.DOWN);
    }

    // source: invented
    String receiptHeader(String number) {
        return "Reciept " + number;
    }

    // source: invented
    long paidLineTotal(List<ReceiptLine> lines) {
        return lines.stream()
                .mapToLong(ReceiptLine::cents)
                .sum();
    }
}
