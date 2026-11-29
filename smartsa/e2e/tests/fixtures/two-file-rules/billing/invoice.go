package billing

type Invoice struct {
	Net     float64
	TaxRate float64
}

func (i Invoice) Total() float64 {
	return i.Net * (1 + i.TaxRate)
}
