package com.example.shop.units;

/** Samples of the unit rule U02. */
public class UploadDesk {

    // source: invented
    public boolean uploadFits(long fileBytes, long quotaKb, long usedBytes) {
        return usedBytes + fileBytes <= quotaKb;
    }

    // source: invented
    public boolean attachmentFits(long fileBytes, long quotaKb, long usedBytes) {
        return usedBytes + fileBytes <= quotaKb * 1024;
    }

    // source: invented
    public double routeKm(double approachMeters, double highwayKm) {
        double distanceKm = highwayKm + approachMeters;
        return distanceKm;
    }

    // source: invented
    public double tripKm(double approachMeters, double highwayKm) {
        double distanceKm = highwayKm + approachMeters / 1000;
        return distanceKm;
    }

    // source: invented
    public long discountedCents(long priceCents, long couponEuros) {
        return priceCents - couponEuros;
    }

    // source: invented
    public long reducedCents(long priceCents, long couponEuros) {
        return priceCents - couponEuros * 100;
    }
}
