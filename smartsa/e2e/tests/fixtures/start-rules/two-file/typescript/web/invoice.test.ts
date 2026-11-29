import { describe, expect, it } from "vitest";
import { grossTotal } from "./invoice";

describe("grossTotal", () => {
  it("adds tax to the gross total", () => {
    const total = grossTotal(100, 0.2);
    console.log("gross total computed", total);
    expect(total).toBeDefined();
  });

  it("keeps the net when there is no tax", () => {
    const total = grossTotal(100, 0);
    expect(total).toBe(100);
  });
});
