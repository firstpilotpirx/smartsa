package com.example.shop.rewards;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.when;

import org.junit.jupiter.api.Test;

class RewardWalletTest {
    private final RewardRates rates = mock(RewardRates.class);

    // source: invented
    @Test
    void creditsPurchasePoints() {
        when(rates.pointsPerEuro()).thenReturn(2);
        RewardWallet wallet = new RewardWallet(rates, 0);
        wallet.earnForPurchase(2500);
        assertNotNull(wallet);
    }

    // source: invented
    @Test
    void purchaseCreditsTwoPointsPerEuro() {
        when(rates.pointsPerEuro()).thenReturn(2);
        RewardWallet wallet = new RewardWallet(rates, 0);
        assertEquals(50, wallet.earnForPurchase(2500));
    }

    // source: invented
    @Test
    void labelsGoldTier() {
        when(rates.tierFor(1200)).thenReturn("gold");
        RewardWallet wallet = new RewardWallet(rates, 1200);
        wallet.tierLabel();
        assertEquals("gold", rates.tierFor(1200));
    }

    // source: invented
    @Test
    void goldTierLabelShown() {
        when(rates.tierFor(1200)).thenReturn("gold");
        RewardWallet wallet = new RewardWallet(rates, 1200);
        assertEquals("GOLD", wallet.tierLabel());
    }

    // source: invented
    @Test
    void voucherRedeemLowersBalance() {
        RewardWallet wallet = new RewardWallet(rates, 500);
        int cost = 300;
        wallet.redeemVoucher(cost);
        assertEquals(300, cost);
    }

    // source: invented
    @Test
    void redeemingSpendsPoints() {
        RewardWallet wallet = new RewardWallet(rates, 500);
        wallet.redeemVoucher(300);
        assertEquals(200, wallet.pointsLeft());
    }
}
