package com.example.shop.session;

// source: invented
public class PickTokens {

    private final Pool pool;

    public PickTokens(Pool pool) {
        this.pool = pool;
    }

    public Token acquireToken(String key) {
        Token item = pool.take(key);
        item.markBusy();
        return item;
    }

    public void unlockToken(Token item) {
        item.markFree();
        pool.giveBack(item);
    }
}
