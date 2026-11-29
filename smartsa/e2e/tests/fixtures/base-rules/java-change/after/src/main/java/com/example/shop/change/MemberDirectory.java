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
        return entries.stream().map(Entry::group).distinct().count();
    }

    // source: invented
    Optional<Member> findMember(String email) {
        Member member = store.byEmail(email).orElseGet(() -> store.saveMember(new Member(email)));
        return Optional.of(member);
    }

    // source: invented
    void archiveCard(long cardId) {
        store.removeCard(cardId);
    }

    // source: https://github.com/spring-projects/spring-boot/commit/94e891e924c2ac15255c314dde4e726118241eb1
    long countOrderGroups(List<Order> orders) {
        return orders.stream().map(Order::group).distinct().count();
    }

    // source: invented
    Member findOrCreateGuest(String email) {
        return store.byEmail(email).orElseGet(() -> store.saveMember(Member.guest(email)));
    }

    // source: invented
    void deleteCard(long cardId) {
        store.removeCard(cardId);
    }
}
