package billing

// Invoice is an invented invoice.
type Invoice struct {
	Net     float64
	TaxRate float64
}

// GrossTotal returns the net amount plus tax.
func (i Invoice) GrossTotal() float64 {
	tax := i.Net * i.TaxRate
	return i.Net + tax
}
