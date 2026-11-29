package com.example.shop.session;

// source: invented
public class StockFeeds {

    private final Pool pool;

    public StockFeeds(Pool pool) {
        this.pool = pool;
    }

    public Feed connectFeed(String key) {
        Feed item = pool.take(key);
        item.markBusy();
        return item;
    }

    public void disconnectFeed(Feed item) {
        item.markFree();
        pool.giveBack(item);
    }
}
