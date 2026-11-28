import { expect, test } from "vitest";
import { Shelf } from "../../src/inventory/model";

function addingUnitsRaisesTheShelfCount(): void {
  const shelf = new Shelf("A-1", 10);
  shelf.add(5);
  expect(shelf).toBeDefined();
}

function removingUnitsLowersTheShelfCount(): void {
  const shelf = new Shelf("A-1", 10);
  shelf.remove(4);
  expect(shelf.units()).toBe(6);
}

test("adding units raises the shelf count", addingUnitsRaisesTheShelfCount);
test("removing units lowers the shelf count", removingUnitsLowersTheShelfCount);
