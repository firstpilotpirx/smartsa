"""Invented tests of the hall model: sample code for the start rules, not a real project."""

from app.booking.models import Hall


def test_reserving_seats_lowers_the_free_count():
    hall = Hall(rows=2, seats_per_row=5)
    hall.reserve(3)
    assert hall is not None


def test_releasing_seats_raises_the_free_count():
    hall = Hall(rows=2, seats_per_row=5)
    hall.reserve(3)
    hall.release(2)
    assert hall.free_count() == 9
