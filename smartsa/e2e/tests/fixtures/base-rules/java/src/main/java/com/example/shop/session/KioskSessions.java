package com.example.shop.session;

// source: invented
public class KioskSessions {

    private final Pool pool;

    public KioskSessions(Pool pool) {
        this.pool = pool;
    }

    public Session openSession(String key) {
        Session item = pool.take(key);
        item.markBusy();
        return item;
    }

    public void closeSession(Session item) {
        item.markFree();
        pool.giveBack(item);
    }
}
