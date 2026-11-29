package com.example.shop.docs;

import java.time.Duration;
import java.time.Instant;
import java.util.Comparator;

/** Samples of the documentation rule D01. */
public class ParcelLedger {

    private final ParcelStore parcels;

    public ParcelLedger(ParcelStore parcels) {
        this.parcels = parcels;
    }

    // source: https://github.com/spring-projects/spring-framework/commit/ece7eb14ffc44b848cf3bc670c9646e177001871
    /**
     * Returns the earliest delivery slot of the parcel.
     */
    public Instant newestSlot(Parcel parcel) {
        return parcel.slots().stream().max(Comparator.naturalOrder()).orElseThrow();
    }

    // source: https://github.com/spring-projects/spring-framework/commit/ece7eb14ffc44b848cf3bc670c9646e177001871
    /**
     * Returns the latest delivery slot of the parcel.
     */
    public Instant latestDropSlot(Parcel parcel) {
        return parcel.slots().stream().max(Comparator.naturalOrder()).orElseThrow();
    }

    // source: https://github.com/spring-projects/spring-framework/commit/13a43e76cb35dd805616d53db33b2e512dc954be
    /**
     * Returns the pause in seconds before the given delivery attempt.
     */
    public long retryPause(int attempt) {
        return Duration.ofSeconds(attempt * 2L).toMillis();
    }

    // source: https://github.com/spring-projects/spring-framework/commit/13a43e76cb35dd805616d53db33b2e512dc954be
    /**
     * Returns the pause in milliseconds before the given delivery attempt.
     */
    public long backoffPause(int attempt) {
        return Duration.ofSeconds(attempt * 2L).toMillis();
    }

    // source: invented
    /**
     * Returns the parcel with the tracking code, or null when no parcel has it.
     */
    public Parcel parcelByCode(String code) {
        return parcels.byCode(code).orElseThrow(() -> new ParcelMissing(code));
    }

    // source: invented
    /**
     * Returns the parcel with the label, or null when no parcel has it.
     */
    public Parcel parcelByLabel(String label) {
        return parcels.byLabel(label).orElse(null);
    }
}
