package com.example.shop.rewards;

/** An invented reward wallet of a shop customer; the T17 samples test it. */
public class RewardWallet {
    private final RewardRates rates;
    private int points;

    public RewardWallet(RewardRates rates, int points) {
        this.rates = rates;
        this.points = points;
    }

    public int earnForPurchase(long purchaseCents) {
        int earned = (int) (purchaseCents / 100) * rates.pointsPerEuro();
        points += earned;
        return earned;
    }

    public String tierLabel() {
        return rates.tierFor(points).toUpperCase();
    }

    public Voucher redeemVoucher(int cost) {
        if (cost > points) {
            throw new IllegalArgumentException("not enough points for a voucher of " + cost);
        }
        points -= cost;
        return new Voucher("RW-" + cost, cost);
    }

    public int pointsLeft() {
        return points;
    }
}
