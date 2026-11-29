/** An invented invoice. */
export function grossTotal(net: number, taxRate: number): number {
  const tax = net * taxRate;
  return net + tax;
}
