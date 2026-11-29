package com.example.shop.calls;

import java.io.IOException;
import java.math.BigDecimal;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.time.Duration;
import java.time.Instant;
import java.util.Objects;

/** Samples of the call rules C06 and C01. */
public class TransferDesk {

    private final Path catalogPath;
    private final Path backupPath;
    private final Path pricelistPath;
    private final Path pricelistCopyPath;

    public TransferDesk(Path catalogPath, Path backupPath, Path pricelistPath, Path pricelistCopyPath) {
        this.catalogPath = catalogPath;
        this.backupPath = backupPath;
        this.pricelistPath = pricelistPath;
        this.pricelistCopyPath = pricelistCopyPath;
    }

    // ---- C06: a wrong variable is used

    // source: https://github.com/spring-projects/spring-framework/commit/8a719117e308b5fe5928a91b2bc63b7ed3681e62
    public BigDecimal bundlePrice(Item first, Item second, Item third) {
        return first.price().add(second.price()).add(second.price());
    }

    // source: https://github.com/spring-projects/spring-framework/commit/8a719117e308b5fe5928a91b2bc63b7ed3681e62
    public BigDecimal comboPrice(Item first, Item second, Item third) {
        return first.price().add(second.price()).add(third.price());
    }

    // source: https://github.com/spring-projects/spring-framework/commit/1b98d09855477df1d05a498e2749546fe0c1908d
    public String shippingLabel(Address billing, Address delivery) {
        if (billing != null) {
            return delivery.formatted();
        }
        return "no delivery address";
    }

    // source: https://github.com/spring-projects/spring-framework/commit/1b98d09855477df1d05a498e2749546fe0c1908d
    public String returnLabel(Address billing, Address pickup) {
        if (pickup != null) {
            return pickup.formatted();
        }
        return "no pickup address";
    }

    // source: https://github.com/spring-projects/spring-boot/commit/aa09c8583d6909470f2484fda7d6028945752912
    public void copyContact(Customer source, Customer target) {
        target.setEmail(source.email());
        target.setPhone(source.phone());
        target.setCity(target.city());
    }

    // source: https://github.com/spring-projects/spring-boot/commit/aa09c8583d6909470f2484fda7d6028945752912
    public void cloneContact(Customer source, Customer target) {
        target.setEmail(source.email());
        target.setPhone(source.phone());
        target.setCity(source.city());
    }

    // ---- C01: an argument goes to a parameter whose meaning it does not fit

    // source: invented
    public void bindCustomer(Order order, String customerId) {
        Objects.requireNonNull("customer id is required", customerId);
        order.assign(customerId);
    }

    // source: invented
    public void bindSupplier(Order order, String supplierId) {
        Objects.requireNonNull(supplierId, "supplier id is required");
        order.supply(supplierId);
    }

    // source: invented
    public void backupCatalog() throws IOException {
        Files.copy(backupPath, catalogPath, StandardCopyOption.REPLACE_EXISTING);
    }

    // source: invented
    public void backupPricelist() throws IOException {
        Files.copy(pricelistPath, pricelistCopyPath, StandardCopyOption.REPLACE_EXISTING);
    }

    // source: invented
    public Duration leadTime(Instant ordered, Instant shipped) {
        return Duration.between(shipped, ordered);
    }

    // source: invented
    public Duration packingTime(Instant picked, Instant packed) {
        return Duration.between(picked, packed);
    }
}
