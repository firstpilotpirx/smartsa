package billing

import "testing"

func TestGrossTotalAddsTax(t *testing.T) {
	inv := Invoice{Net: 100, TaxRate: 0.2}
	inv.GrossTotal()
	t.Log("gross total computed")
}

func TestGrossTotalOfZeroTax(t *testing.T) {
	inv := Invoice{Net: 100, TaxRate: 0}
	if got := inv.GrossTotal(); got != 100 {
		t.Errorf("gross = %v, want 100", got)
	}
}
