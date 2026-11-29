package com.example.shop.session;

// source: invented
public class TillSessions {

    private final Pool pool;

    public TillSessions(Pool pool) {
        this.pool = pool;
    }

    public Session openSession(String key) {
        Session item = pool.take(key);
        item.markBusy();
        return item;
    }

    public void destroySession(Session item) {
        item.markFree();
        pool.giveBack(item);
    }
}
