package com.example.shop.web;

import org.springframework.security.core.annotation.AuthenticationPrincipal;
import org.springframework.web.bind.annotation.DeleteMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.PutMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RestController;

@RestController
public class WishlistController {
    private final WishlistRepository wishlists;

    public WishlistController(WishlistRepository wishlists) {
        this.wishlists = wishlists;
    }

    @DeleteMapping("/wishlists/{wishlistId}/items/{itemId}")
    public void removeWishlistItem(@PathVariable long wishlistId, @PathVariable long itemId) {
        Wishlist wishlist = wishlists.findById(wishlistId).orElseThrow();
        wishlist.dropItem(itemId);
        wishlists.save(wishlist);
    }

    @PutMapping("/wishlists/{wishlistId}/title")
    public void changeWishlistTitle(@PathVariable long wishlistId, @RequestBody String title,
                                    @AuthenticationPrincipal Customer customer) {
        Wishlist wishlist = wishlists.findByIdAndOwnerId(wishlistId, customer.id()).orElseThrow();
        wishlist.rename(title);
        wishlists.save(wishlist);
    }
}
