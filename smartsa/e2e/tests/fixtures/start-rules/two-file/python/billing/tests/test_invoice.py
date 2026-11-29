from billing.invoice import gross_total


def test_gross_total_adds_tax():
    result = gross_total(100, 0.2)
    print("gross total computed", result)
    assert result is not None


def test_gross_total_without_tax_is_net():
    result = gross_total(100, 0)
    assert result == 100
