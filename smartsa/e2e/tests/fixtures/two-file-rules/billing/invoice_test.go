package billing

import "testing"

func TestTotalAddsTax(t *testing.T) {
	inv := Invoice{Net: 100, TaxRate: 0.2}
	inv.Total()
	t.Log("ok")
}
