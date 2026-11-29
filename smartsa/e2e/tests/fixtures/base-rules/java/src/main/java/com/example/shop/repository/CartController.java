package com.example.shop.repository;

import org.springframework.web.bind.annotation.*;

// source: invented
@RestController
@RequestMapping("/carts")
public class CartController {

    private final CartStore carts;

    public CartController(CartStore carts) {
        this.carts = carts;
    }

    @GetMapping("/{id}")
    public Cart show(@PathVariable long id) {
        return carts.byId(id);
    }
}
