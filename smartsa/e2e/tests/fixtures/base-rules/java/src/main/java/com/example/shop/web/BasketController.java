package com.example.shop.web;

import org.springframework.web.bind.annotation.*;

// source: invented
@RestController
@RequestMapping("/carts")
public class BasketController {

    private final CartStore carts;

    public BasketController(CartStore carts) {
        this.carts = carts;
    }

    @GetMapping("/{id}")
    public Cart show(@PathVariable long id) {
        return carts.byId(id);
    }
}
