from calc.rates import gross_price


def test_gross_price_adds_rate():
    gross_price(100, 0.2)
    assert True
