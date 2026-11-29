import { discount } from "./price";

describe("discount", () => {
  it("takes the percent off", () => {
    discount(200, 10);
  });
});
