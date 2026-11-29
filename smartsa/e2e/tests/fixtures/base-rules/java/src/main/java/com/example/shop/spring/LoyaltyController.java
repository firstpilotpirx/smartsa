package com.example.shop.spring;

import org.springframework.transaction.annotation.Transactional;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.PutMapping;
import org.springframework.web.bind.annotation.RestController;

/** Samples of the Spring rule J13. */
@RestController
public class LoyaltyController {

    private final LoyaltyStore loyalty;

    public LoyaltyController(LoyaltyStore loyalty) {
        this.loyalty = loyalty;
    }

    // source: invented
    @GetMapping("/members/{memberId}/points/reset")
    public void clearPoints(@PathVariable long memberId) {
        LoyaltyAccount account = loyalty.account(memberId);
        account.resetPoints();
        loyalty.store(account);
    }

    // source: invented
    @PostMapping("/members/{memberId}/badges/reset")
    public void clearBadges(@PathVariable long memberId) {
        LoyaltyAccount account = loyalty.account(memberId);
        account.resetBadges();
        loyalty.store(account);
    }

    // source: invented
    @Transactional(readOnly = true)
    public void awardBonus(long memberId, int points) {
        LoyaltyAccount account = loyalty.account(memberId);
        account.addPoints(points);
        loyalty.store(account);
    }

    // source: invented
    @Transactional
    public void grantBonus(long memberId, int points) {
        LoyaltyAccount account = loyalty.account(memberId);
        account.addPoints(points);
        loyalty.store(account);
    }

    // source: invented
    @PutMapping("/members/{memberId}/summary")
    public MemberSummary memberSummary(@PathVariable long memberId) {
        LoyaltyAccount account = loyalty.account(memberId);
        return new MemberSummary(account.points(), account.badges());
    }

    // source: invented
    @GetMapping("/members/{memberId}/history")
    public MemberHistory memberHistory(@PathVariable long memberId) {
        LoyaltyAccount account = loyalty.account(memberId);
        return new MemberHistory(account.events());
    }
}
