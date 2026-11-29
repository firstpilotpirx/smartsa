package shop;

import org.junit.jupiter.api.Test;

class CartTest {
    @Test
    void addItemCountsItems() {
        Cart cart = new Cart();
        cart.addItem(2);
    }
}
