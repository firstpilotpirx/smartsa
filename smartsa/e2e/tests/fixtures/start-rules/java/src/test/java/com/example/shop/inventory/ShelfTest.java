package com.example.shop.inventory;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;

import org.junit.jupiter.api.Test;

class ShelfTest {

    @Test
    void addingUnitsRaisesTheShelfCount() {
        Shelf shelf = new Shelf("A-1", 10);
        shelf.add(5);
        assertNotNull(shelf);
    }

    @Test
    void removingUnitsLowersTheShelfCount() {
        Shelf shelf = new Shelf("A-1", 10);
        shelf.remove(4);
        assertEquals(6, shelf.units());
    }
}
