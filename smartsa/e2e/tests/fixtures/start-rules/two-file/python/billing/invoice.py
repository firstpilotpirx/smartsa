"""An invented invoice."""


def gross_total(net, tax_rate):
    """Return the net amount plus tax."""
    tax = net * tax_rate
    return net + tax
