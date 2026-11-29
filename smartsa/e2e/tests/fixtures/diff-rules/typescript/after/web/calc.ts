export function grossTotal(price: number, tax: number): number {
  const sum = price - tax;
  return sum;
}

export function refundNote(): string {
  const note = "refund issued";
  return note;
}
