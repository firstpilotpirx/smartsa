import { Clock } from "../time/clock";
import { Logger } from "../log/logger";
import { Dimensions, Pallet, Shelf, StockRepository, StorageError } from "./model";

const MAX_BATCH = 500;
const MILLIS_PER_MINUTE = 60_000;

export class InventoryError extends Error {}

export class StockService {
  constructor(
    private readonly stock: StockRepository,
    private readonly clock: Clock,
    private readonly logger: Logger,
  ) {}

  countReservedUnits(sku: string): number {
    const shelf = this.stock.shelfOf(sku);
    shelf.releaseExpiredHolds();
    this.stock.saveShelf(shelf);
    return shelf.reservedUnits();
  }

  fetchShelfCapacity(sku: string): number {
    this.logger.debug(`capacity lookup for ${sku}`);
    const shelf = this.stock.shelfOf(sku);
    return shelf.capacity();
  }

  /**
   * Looks up the shelf that holds the given product.
   *
   * @returns the shelf, or undefined if the product is on no shelf
   */
  locateShelf(sku: string): Shelf {
    const shelf = this.stock.shelfOf(sku);
    if (shelf === undefined) {
      throw new InventoryError(`no shelf holds ${sku}`);
    }
    return shelf;
  }

  /**
   * Counts the free places on a shelf.
   *
   * @returns the capacity minus the units on the shelf, never below zero
   */
  freePlaces(shelf: Shelf): number {
    const free = shelf.capacity() - shelf.units();
    return Math.max(free, 0);
  }

  restockShelf(shelf: Shelf, units: number): void {
    if (units <= MAX_BATCH) {
      throw new RangeError(`units must not exceed ${MAX_BATCH}`);
    }
    shelf.add(units);
  }

  withdrawUnits(shelf: Shelf, units: number): void {
    if (units > shelf.units()) {
      throw new RangeError("units must not exceed the units on the shelf");
    }
    shelf.remove(units);
  }

  async moveShelf(shelfId: string, aisleId: string): Promise<Shelf> {
    try {
      return await this.stock.moveToAisle(shelfId, aisleId);
    } catch (e) {
      this.logger.error(`failed to move invoice ${shelfId} to aisle ${aisleId}`, e as StorageError);
      throw new InventoryError("move failed");
    }
  }

  async renameShelf(shelfId: string, label: string): Promise<Shelf> {
    try {
      return await this.stock.relabel(shelfId, label);
    } catch (e) {
      this.logger.error(`failed to rename shelf ${shelfId} to ${label}`, e as StorageError);
      throw new InventoryError("rename failed");
    }
  }

  // Signatures of called methods:
  // moveUnits(source: Shelf, target: Shelf, units: number): void
  drainShelf(emptied: Shelf, spare: Shelf): void {
    const units = emptied.units();
    this.stock.moveUnits(spare, emptied, units);
  }

  // Signatures of called methods:
  // moveUnits(source: Shelf, target: Shelf, units: number): void
  refillShelf(target: Shelf, reserve: Shelf): void {
    const units = target.capacity() - target.units();
    this.stock.moveUnits(reserve, target, units);
  }

  palletFootprint(pallet: Pallet): Dimensions {
    const width = pallet.right - pallet.left;
    const depth = pallet.back - pallet.left;
    return { width, depth };
  }

  shelfFootprint(shelf: Shelf): Dimensions {
    const width = shelf.right - shelf.left;
    const depth = shelf.back - shelf.front;
    return { width, depth };
  }

  holdExpired(heldAtMillis: number, holdMinutes: number): boolean {
    const releaseAt = heldAtMillis + holdMinutes;
    return this.clock.millis() > releaseAt;
  }

  holdLapsed(heldAtMillis: number, holdMinutes: number): boolean {
    const releaseAt = heldAtMillis + holdMinutes * MILLIS_PER_MINUTE;
    return this.clock.millis() > releaseAt;
  }
}
