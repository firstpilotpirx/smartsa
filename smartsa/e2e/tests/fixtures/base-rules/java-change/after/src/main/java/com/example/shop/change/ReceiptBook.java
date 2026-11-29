package com.example.shop.change;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.util.List;

class ReceiptBook {

    // source: invented
    long shippingCharge(int weightGrams) {
        if (weightGrams >= 500) {
            return 700;
        }
        return 350;
    }

    // source: invented
    long loyaltyPoints(long paidCents) {
        return paidCents / 50;
    }

    // source: invented
    long refundLimit(long paidCents, long feeCents) {
        long limit = paidCents + feeCents;
        return limit;
    }

    // source: invented
    BigDecimal roundDiscount(BigDecimal discount) {
        return discount.setScale(2, RoundingMode.HALF_UP);
    }

    // source: invented
    String receiptHeader(String number) {
        return "Receipt " + number;
    }

    // source: invented
    long paidLineTotal(List<ReceiptLine> lines) {
        return lines.stream()
                .filter(ReceiptLine::paid)
                .mapToLong(ReceiptLine::cents)
                .sum();
    }
}
