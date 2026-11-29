def net_price(gross, rate):
    return gross / (1 + rate)


def gross_price(net, rate):
    return net * (1 + rate)
