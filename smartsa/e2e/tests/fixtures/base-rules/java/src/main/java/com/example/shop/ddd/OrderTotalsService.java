package com.example.shop.ddd;

import java.time.Clock;

/** Invented DD01 samples: entity logic in a service method or in the entity. */
public class OrderTotalsService {
    private final BasketStore baskets;
    private final InvoiceNotifier notifier;
    private final Clock clock;

    public OrderTotalsService(BasketStore baskets, InvoiceNotifier notifier, Clock clock) {
        this.baskets = baskets;
        this.notifier = notifier;
        this.clock = clock;
    }

    // source: invented
    public void recalculateBasket(Basket basket) {
        long total = 0;
        for (BasketLine line : basket.getLines()) {
            total += line.getPriceCents() * line.getQuantity();
        }
        if (basket.getCoupon() != null) {
            total -= total * basket.getCoupon().getPercent() / 100;
        }
        basket.setTotalCents(total);
        baskets.save(basket);
    }

    // source: invented
    public BasketTotals refreshBasket(Basket basket) {
        basket.recalculateTotal();
        baskets.save(basket);
        return new BasketTotals(
                basket.getId(), basket.getTotalCents(), basket.getLineCount(), basket.isCouponApplied());
    }

    // source: invented
    public void markOrderReady(Order order) {
        if (order.getStatus() == OrderStatus.NEW && order.getTotalCents() > 0 && order.getAddress() != null) {
            order.setStatus(OrderStatus.READY);
            order.setReadyAt(clock.instant());
        }
    }

    // source: invented
    public OrderSummary prepareOrder(Order order) {
        order.markReady(clock.instant());
        return new OrderSummary(order.getId(), order.getStatus(), order.getTotalCents(), order.isGift());
    }

    // source: invented
    public void applyLoyaltyDiscount(Invoice invoice) {
        long net = invoice.getNetCents();
        if (invoice.getLines().size() > 10 || invoice.isRepeatOrder()) {
            net = net * 95 / 100;
        }
        invoice.setNetCents(net);
        invoice.setDiscounted(true);
    }

    // source: invented
    public void discountInvoice(Invoice invoice) {
        invoice.applyBulkDiscount();
        notifier.invoiceChanged(
                invoice.getId(), invoice.getNetCents(), invoice.getLineCount(), invoice.isDiscounted());
    }
}
