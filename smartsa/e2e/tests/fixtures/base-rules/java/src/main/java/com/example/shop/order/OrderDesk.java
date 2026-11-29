package com.example.shop.order;

import java.math.BigDecimal;
import java.time.Clock;
import java.util.List;
import java.util.Optional;
import java.util.Set;

/** Samples of the naming rules N01, N03, N04, N06, N12 and N14. */
public class OrderDesk {

    private final CartStore carts;
    private final CouponStore coupons;
    private final StockStore stock;
    private final MailGateway mail;
    private final DeskProperties props;
    private final Clock clock;

    public OrderDesk(CartStore carts, CouponStore coupons, StockStore stock, MailGateway mail,
            DeskProperties props, Clock clock) {
        this.carts = carts;
        this.coupons = coupons;
        this.stock = stock;
        this.mail = mail;
        this.props = props;
        this.clock = clock;
    }

    // ---- N01: the name promises only a read or a check

    // source: invented
    public BigDecimal getCartTotal(long cartId) {
        Cart cart = carts.byId(cartId);
        cart.setLastViewedAt(clock.instant());
        carts.save(cart);
        return cart.total();
    }

    // source: invented
    public BigDecimal getBasketTotal(long cartId) {
        Cart cart = carts.byId(cartId);
        log("basket total read for " + cartId);
        return cart.total();
    }

    // source: invented
    public boolean isCouponValid(String code) {
        Coupon coupon = coupons.byCode(code);
        boolean valid = coupon != null && !coupon.expired(clock.instant());
        if (valid) {
            coupon.markUsed();
            coupons.save(coupon);
        }
        return valid;
    }

    // source: invented
    public boolean isVoucherValid(String code) {
        Coupon coupon = coupons.byCode(code);
        boolean valid = coupon != null && !coupon.expired(clock.instant());
        log("voucher " + code + " valid: " + valid);
        return valid;
    }

    // source: invented
    public boolean checkStockLevel(String sku) {
        int units = stock.unitsOf(sku);
        boolean low = units < props.reorderLevel();
        if (low) {
            mail.send("purchasing@example.test", "Reorder " + sku);
        }
        return !low;
    }

    // source: invented
    public boolean checkPalletLevel(String sku) {
        int units = stock.unitsOf(sku);
        boolean low = units < props.reorderLevel();
        log("pallet level of " + sku + " low: " + low);
        return !low;
    }

    // ---- N03: a boolean name, but the method throws instead of answering false

    // source: invented
    public boolean isRefundAllowed(Order order) {
        if (order == null) {
            throw new IllegalArgumentException("order is required");
        }
        if (order.ageDays() > props.refundDays()) {
            throw new IllegalStateException("refund window closed for " + order.number());
        }
        return true;
    }

    // source: invented
    public boolean isReturnAllowed(Order order) {
        if (order == null) {
            throw new IllegalArgumentException("order is required");
        }
        return order.ageDays() <= props.refundDays();
    }

    // source: invented
    public boolean hasCreditLeft(Account account, BigDecimal amount) {
        if (account.balance().compareTo(amount) < 0) {
            throw new IllegalStateException("not enough credit on " + account.number());
        }
        return true;
    }

    // source: invented
    public boolean hasBudgetLeft(Account account, BigDecimal amount) {
        if (amount.signum() < 0) {
            throw new IllegalArgumentException("amount must not be negative");
        }
        return account.balance().compareTo(amount) >= 0;
    }

    // source: invented
    public boolean canShipTo(String country) {
        Set<String> served = props.servedCountries();
        if (!served.contains(country)) {
            throw new UnsupportedOperationException("no shipping to " + country);
        }
        return true;
    }

    // source: invented
    public boolean canDeliverTo(String country) {
        if (country == null) {
            throw new NullPointerException("country");
        }
        return props.servedCountries().contains(country);
    }

    // ---- N04: the name does not say what the method does

    // source: https://github.com/spring-projects/spring-boot/commit/288aa962c4c182ada49cd4a3a88fed8397a56c43
    public Listener createListener(int port) {
        Listener listener = new Listener(port);
        listener.setTls(props.managementTls());
        listener.setAllowedRoles(List.of("ADMIN"));
        listener.setPath("/manage");
        return listener;
    }

    // source: https://github.com/spring-projects/spring-boot/commit/288aa962c4c182ada49cd4a3a88fed8397a56c43
    public Listener createManagementListener(int port) {
        Listener listener = new Listener(port);
        listener.setTls(props.managementTls());
        listener.setAllowedRoles(List.of("ADMIN"));
        listener.setPath("/manage");
        return listener;
    }

    // source: invented
    public void saveDraft(Order order) {
        order.setStatus(OrderStatus.DRAFT);
        carts.saveOrder(order);
        order.setStatus(OrderStatus.SUBMITTED);
        carts.chargeCard(order);
    }

    // source: invented
    public void submitOrder(Order order) {
        order.setStatus(OrderStatus.DRAFT);
        carts.saveOrder(order);
        order.setStatus(OrderStatus.SUBMITTED);
        carts.chargeCard(order);
    }

    // source: invented
    public String sendReminder(Customer customer) {
        String text = "Dear " + customer.firstName() + ", your cart is waiting.";
        log("reminder ready for " + customer.number());
        return text;
    }

    // source: invented
    public String composeReminder(Customer customer) {
        String text = "Dear " + customer.firstName() + ", your cart is waiting.";
        log("reminder ready for " + customer.number());
        return text;
    }

    // ---- N06: a name states a type, quantity or unit its value contradicts

    // source: invented
    public Upstream openUpstream(String host) {
        long timeoutMillis = props.timeoutSeconds();
        Upstream upstream = new Upstream(host);
        upstream.setTimeout(timeoutMillis);
        return upstream;
    }

    // source: invented
    public Upstream openDownstream(String host) {
        long timeoutMillis = props.timeoutSeconds() * 1000L;
        Upstream upstream = new Upstream(host);
        upstream.setTimeout(timeoutMillis);
        return upstream;
    }

    // source: invented
    public List<String> buyersOfDay(List<Order> orders) {
        List<String> customerNames = orders.stream().map(Order::customerId).toList();
        log("buyers today: " + customerNames.size());
        return customerNames;
    }

    // source: invented
    public List<String> buyersOfWeek(List<Order> orders) {
        List<String> customerIds = orders.stream().map(Order::customerId).toList();
        log("buyers this week: " + customerIds.size());
        return customerIds;
    }

    // source: invented
    public BigDecimal grossOfLine(BigDecimal net) {
        double taxRatio = 19;
        BigDecimal tax = net.multiply(BigDecimal.valueOf(taxRatio));
        return net.add(tax);
    }

    // source: invented
    public BigDecimal grossOfRow(BigDecimal net) {
        double taxRatio = 0.19;
        BigDecimal tax = net.multiply(BigDecimal.valueOf(taxRatio));
        return net.add(tax);
    }

    // ---- N12: one local variable gets a second value with another meaning

    // source: invented
    public int priceOfCart(Cart cart, int unitPrice) {
        int amount = cart.items().size();
        log("items in cart: " + amount);
        amount = amount * unitPrice;
        return amount;
    }

    // source: invented
    public int priceOfBasket(Cart cart, int unitPrice) {
        int itemCount = cart.items().size();
        log("items in basket: " + itemCount);
        int amount = itemCount * unitPrice;
        return amount;
    }

    // source: invented
    public String contactState(long customerId) {
        String result = carts.customer(customerId).email();
        log("contact of " + customerId + ": " + result);
        result = result.isBlank() ? "missing" : "present";
        return result;
    }

    // source: invented
    public String contactAddress(long customerId) {
        String email = carts.customer(customerId).email();
        log("contact of " + customerId + ": " + email);
        email = email.trim().toLowerCase();
        return email;
    }

    // source: invented
    public void rebuildIndex() {
        long time = clock.millis();
        stock.reindex();
        time = clock.millis() - time;
        log("reindex took " + time);
    }

    // source: invented
    public void rebuildCatalog() {
        long startedAt = clock.millis();
        stock.recatalog();
        long elapsed = clock.millis() - startedAt;
        log("recatalog took " + elapsed);
    }

    // ---- N14: a compound name promises parts the method does not do

    // source: https://github.com/spring-projects/spring-boot/commit/638b4b8186c012c3c6ec7babd4d0004b7a832bc8
    public QuotaSettings validateAndCopyQuota(QuotaSettings settings) {
        if (settings.limit() < 0) {
            throw new IllegalArgumentException("limit must not be negative");
        }
        return settings;
    }

    // source: https://github.com/spring-projects/spring-boot/commit/638b4b8186c012c3c6ec7babd4d0004b7a832bc8
    public QuotaSettings validateAndCopyRates(QuotaSettings settings) {
        if (settings.limit() < 0) {
            throw new IllegalArgumentException("limit must not be negative");
        }
        return new QuotaSettings(settings.limit(), settings.window());
    }

    // source: invented
    public Cart loadOrCreateCart(long customerId) {
        Optional<Cart> found = carts.byCustomer(customerId);
        log("cart lookup for " + customerId);
        return found.orElse(null);
    }

    // source: invented
    public Cart loadOrCreateWallet(long customerId) {
        Optional<Cart> found = carts.byCustomer(customerId);
        log("wallet lookup for " + customerId);
        return found.orElseGet(() -> carts.save(new Cart(customerId)));
    }

    // source: invented
    public BigDecimal parseAndStoreRate(String text) {
        BigDecimal rate = new BigDecimal(text.trim());
        log("rate parsed: " + rate);
        return rate;
    }

    // source: invented
    public BigDecimal parseAndStoreFee(String text) {
        BigDecimal fee = new BigDecimal(text.trim());
        props.storeFee(fee);
        return fee;
    }

    private void log(String message) {
        System.out.println(message);
    }
}
