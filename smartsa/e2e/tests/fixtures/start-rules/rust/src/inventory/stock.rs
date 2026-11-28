//! Invented stock service: sample code for the start rules, not a real project.

use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Result, anyhow, bail};
use log::{debug, error};

use super::repository::{Pallet, Shelf, StockRepository};

const MAX_BATCH: u32 = 500;

pub struct StockService {
    stock: StockRepository,
}

impl StockService {
    pub fn count_reserved_units(&mut self, sku: &str) -> u32 {
        let mut shelf = self.stock.shelf_of(sku);
        shelf.release_expired_holds();
        self.stock.save_shelf(&shelf);
        shelf.reserved_units()
    }

    pub fn fetch_shelf_capacity(&self, sku: &str) -> u32 {
        debug!("capacity lookup for {sku}");
        let shelf = self.stock.shelf_of(sku);
        shelf.capacity()
    }

    /// Finds the shelf that holds the product.
    /// Returns `None` if the product is on no shelf.
    pub fn locate_shelf(&self, sku: &str) -> Result<Shelf> {
        self.stock
            .find_shelf(sku)
            .ok_or_else(|| anyhow!("no shelf holds {sku}"))
    }

    /// Counts the free places on the shelf of the product.
    /// Returns 0 if the product is on no shelf.
    pub fn free_places(&self, sku: &str) -> u32 {
        self.stock
            .find_shelf(sku)
            .map_or(0, |shelf| shelf.capacity() - shelf.units())
    }

    pub fn restock_shelf(&mut self, sku: &str, units: u32) -> Result<()> {
        if units <= MAX_BATCH {
            bail!("units must not exceed {MAX_BATCH}");
        }
        self.stock.add_units(sku, units);
        Ok(())
    }

    pub fn withdraw_units(&mut self, sku: &str, units: u32) -> Result<()> {
        if units > self.stock.units_of(sku) {
            bail!("units must not exceed the units on the shelf");
        }
        self.stock.remove_units(sku, units);
        Ok(())
    }

    pub fn move_shelf(&mut self, shelf_id: u64, aisle_id: u64) -> Result<()> {
        self.stock.place_shelf(shelf_id, aisle_id).map_err(|e| {
            error!("failed to move invoice {shelf_id} to aisle {aisle_id}: {e}");
            anyhow!("could not place shelf {shelf_id}: {e}")
        })
    }

    pub fn rename_shelf(&mut self, shelf_id: u64, title: &str) -> Result<()> {
        self.stock.set_shelf_title(shelf_id, title).map_err(|e| {
            error!("failed to rename shelf {shelf_id}: {e}");
            anyhow!("could not give shelf {shelf_id} a new title: {e}")
        })
    }

    // Signatures of called methods:
    // fn move_units(&mut self, from: &Shelf, to: &Shelf, units: u32) -> Result<()>
    pub fn drain_shelf(&mut self, emptied: &Shelf, spare: &Shelf, units: u32) -> Result<()> {
        self.stock.move_units(spare, emptied, units)
    }

    // Signatures of called methods:
    // fn move_units(&mut self, from: &Shelf, to: &Shelf, units: u32) -> Result<()>
    pub fn refill_shelf(&mut self, target: &Shelf, reserve: &Shelf, units: u32) -> Result<()> {
        self.stock.move_units(reserve, target, units)
    }

    pub fn pallet_footprint(p: &Pallet) -> u32 {
        let width = p.right - p.left;
        let depth = p.back - p.left;
        width * depth
    }

    pub fn shelf_footprint(s: &Shelf) -> u32 {
        let width = s.right - s.left;
        let depth = s.back - s.front;
        width * depth
    }

    pub fn hold_expired(&self, held_at_ms: u64, hold_minutes: u64) -> bool {
        let release_at_ms = held_at_ms + hold_minutes;
        now_ms() > release_at_ms
    }

    pub fn hold_lapsed(&self, held_at_ms: u64, hold_minutes: u64) -> bool {
        let release_at_ms = held_at_ms + hold_minutes * 60_000;
        now_ms() > release_at_ms
    }
}

fn now_ms() -> u64 {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
}
