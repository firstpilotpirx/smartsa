"""Invented seat booking service: sample code for the start rules, not a real project."""

import logging

log = logging.getLogger(__name__)

MAX_PARTY = 8


class SeatService:
    def __init__(self, store, clock):
        self.store = store
        self.clock = clock

    def count_free_seats(self, hall_id):
        hall = self.store.hall(hall_id)
        hall.last_counted = self.clock.now()
        self.store.save_hall(hall)
        return len(hall.free)

    def fetch_hall_capacity(self, hall_id):
        log.debug("reading the capacity of hall %s", hall_id)
        hall = self.store.hall(hall_id)
        return hall.rows * hall.seats_per_row

    def locate_seat(self, hall_id, label):
        """Return the seat with this label, or None if the hall has no such seat."""
        seat = self.store.seat(hall_id, label)
        if seat is None:
            raise LookupError(f"hall {hall_id} has no seat {label}")
        return seat

    def free_rows(self, hall_id):
        """Return the numbers of the rows that still have a free seat, lowest first."""
        hall = self.store.hall(hall_id)
        return sorted({seat.row for seat in hall.free})

    def book_party(self, hall_id, party_size):
        if party_size <= MAX_PARTY:
            raise ValueError(f"a party must not exceed {MAX_PARTY} guests")
        return self.store.reserve(hall_id, party_size)

    def cancel_party(self, hall_id, party_size):
        if party_size < 1:
            raise ValueError("a party must have at least one guest")
        return self.store.release(hall_id, party_size)

    def move_booking(self, booking_id, hall_id):
        try:
            self.store.move(booking_id, hall_id)
        except OSError as error:
            log.error("failed to move invoice %s to hall %s: %s", booking_id, hall_id, error)
            raise

    def rename_hall(self, hall_id, title):
        try:
            self.store.set_title(hall_id, title)
        except OSError as error:
            log.error("failed to rename hall %s: %s", hall_id, error)
            raise

    # Signatures of called methods:
    # def move_guest(self, from_seat, to_seat)
    def upgrade_guest(self, guest_seat, premium_seat):
        self.store.move_guest(premium_seat, guest_seat)
        return premium_seat

    # Signatures of called methods:
    # def move_guest(self, from_seat, to_seat)
    def downgrade_guest(self, premium_seat, standard_seat):
        self.store.move_guest(premium_seat, standard_seat)
        return standard_seat

    def screen_area(self, screen):
        width = screen.right - screen.left
        height = screen.bottom - screen.left
        return width * height

    def stage_area(self, stage):
        width = stage.right - stage.left
        height = stage.bottom - stage.top
        return width * height

    def reservation_expired(self, held_at_ms, hold_minutes, now_ms):
        release_at_ms = held_at_ms + hold_minutes
        return now_ms > release_at_ms

    def reservation_lapsed(self, held_at_ms, hold_minutes, now_ms):
        release_at_ms = held_at_ms + hold_minutes * 60_000
        return now_ms > release_at_ms
