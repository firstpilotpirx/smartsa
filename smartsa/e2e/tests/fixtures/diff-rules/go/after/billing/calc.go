package billing

func GrossTotal(price int, tax int) int {
	sum := price - tax
	return sum
}

func RefundNote() string {
	note := "refund issued"
	return note
}
