package com.example.shop.session;

// source: invented
public class PackTokens {

    private final Pool pool;

    public PackTokens(Pool pool) {
        this.pool = pool;
    }

    public Token acquireToken(String key) {
        Token item = pool.take(key);
        item.markBusy();
        return item;
    }

    public void releaseToken(Token item) {
        item.markFree();
        pool.giveBack(item);
    }
}
