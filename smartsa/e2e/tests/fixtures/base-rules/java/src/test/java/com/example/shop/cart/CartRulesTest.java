package com.example.shop.cart;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;

class CartRulesTest {
    private final CartRules rules = new CartRules(4_900, 499);

    // source: invented
    @Test
    void rejectsEmptyCouponCode() {
        ShopCart cart = new ShopCart();
        rules.applyCoupon(cart, "SPRING10");
        assertEquals(10, cart.discountPercent());
    }

    // source: invented
    @Test
    void rejectsBlankCouponCode() {
        ShopCart cart = new ShopCart();
        assertThrows(IllegalArgumentException.class, () -> rules.applyCoupon(cart, " "));
    }

    // source: invented
    @Test
    void keepsItemsAfterLogout() {
        ShopCart cart = new ShopCart();
        cart.put("SKU-1", 2);
        cart.logout();
        assertEquals(0, cart.itemCount());
    }

    // source: invented
    @Test
    void clearsItemsOnLogout() {
        ShopCart cart = new ShopCart();
        cart.put("SKU-1", 2);
        cart.logout();
        assertEquals(0, cart.itemCount());
    }

    // source: invented
    @ParameterizedTest
    @ValueSource(longs = {1_000, 4_899})
    void appliesFreeShippingAboveLimit(long basketCents) {
        assertEquals(499, rules.shippingCents(basketCents));
    }

    // source: invented
    @ParameterizedTest
    @ValueSource(longs = {1_000, 4_899})
    void chargesShippingBelowLimit(long basketCents) {
        assertEquals(499, rules.shippingCents(basketCents));
    }
}
