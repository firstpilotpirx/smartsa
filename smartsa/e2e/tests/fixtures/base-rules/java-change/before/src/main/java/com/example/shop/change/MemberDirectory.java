package com.example.shop.change;

import java.util.List;
import java.util.Optional;

class MemberDirectory {

    private final MemberStore store;

    MemberDirectory(MemberStore store) {
        this.store = store;
    }

    // source: https://github.com/spring-projects/spring-boot/commit/94e891e924c2ac15255c314dde4e726118241eb1
    long countEntries(List<Entry> entries) {
        return entries.size();
    }

    // source: invented
    Optional<Member> findMember(String email) {
        return store.byEmail(email);
    }

    // source: invented
    void archiveCard(long cardId) {
        Card card = store.card(cardId);
        card.markArchived();
        store.saveCard(card);
    }

    // source: https://github.com/spring-projects/spring-boot/commit/94e891e924c2ac15255c314dde4e726118241eb1
    long countOrderGroups(List<Order> orders) {
        return orders.size();
    }

    // source: invented
    Member findOrCreateGuest(String email) {
        return store.byEmail(email).orElse(null);
    }

    // source: invented
    void deleteCard(long cardId) {
        Card card = store.card(cardId);
        card.markArchived();
        store.saveCard(card);
    }
}
