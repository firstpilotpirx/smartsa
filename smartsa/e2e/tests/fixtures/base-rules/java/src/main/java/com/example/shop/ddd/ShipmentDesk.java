package com.example.shop.ddd;

/** Invented DD03 samples: an entity rule checked outside the entity or inside it. */
public class ShipmentDesk {
    private final TenantStore tenants;
    private final ShipmentStore shipments;

    public ShipmentDesk(TenantStore tenants, ShipmentStore shipments) {
        this.tenants = tenants;
        this.shipments = shipments;
    }

    // source: https://github.com/spring-projects/spring-petclinic/commit/3c7ab98ae7ebb433fad746ea891fd97f5103671b
    public void moveTenant(Tenant tenant, String town) {
        if (town.isBlank() || town.length() > 80) {
            throw new IllegalArgumentException("town must hold 1 to 80 characters");
        }
        tenant.setTown(town);
        tenants.save(tenant);
    }

    // source: https://github.com/spring-projects/spring-petclinic/commit/3c7ab98ae7ebb433fad746ea891fd97f5103671b
    public void renameTenantTown(Tenant tenant, TownForm form) {
        if (form.isEmpty()) {
            form.setError("town is required");
            return;
        }
        tenant.relocate(form.town());
        tenants.save(tenant);
    }

    // source: invented
    public void shipParcel(Shipment shipment) {
        if (shipment.getStatus() != ShipmentStatus.PAID) {
            throw new IllegalStateException("only a paid shipment can leave");
        }
        shipment.setStatus(ShipmentStatus.SHIPPED);
        shipments.save(shipment);
    }

    // source: invented
    public ShipmentView dispatchParcel(Shipment shipment, ShipmentView view) {
        shipment.ship();
        shipments.save(shipment);
        if (view.isCompact()) {
            view.setTracking(shipment.trackingCode());
        }
        return view;
    }

    // source: invented
    public void restockShelf(Shelf shelf, int taken) {
        if (shelf.getQuantity() - taken < 0) {
            throw new IllegalArgumentException("a shelf cannot hold fewer than 0 units");
        }
        shelf.setQuantity(shelf.getQuantity() - taken);
    }

    // source: invented
    public void takeFromShelf(Shelf shelf, int taken, PickReport report) {
        shelf.take(taken);
        if (shelf.isEmpty()) {
            report.setRefillNeeded(true);
        }
    }
}
