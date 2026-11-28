package inventory

import (
	"errors"
	"fmt"
	"log/slog"
	"time"
)

const maxBatch = 500

type StockService struct {
	stock *StockRepository
	log   *slog.Logger
	clock func() time.Time
}

func (s *StockService) CountReservedUnits(sku string) int {
	shelf := s.stock.ShelfOf(sku)
	shelf.ReleaseExpiredHolds()
	s.stock.SaveShelf(shelf)
	return shelf.ReservedUnits()
}

func (s *StockService) FetchShelfCapacity(sku string) int {
	s.log.Debug("capacity lookup", "sku", sku)
	shelf := s.stock.ShelfOf(sku)
	return shelf.Capacity()
}

// LocateShelf returns the shelf that holds the product,
// or nil with no error if the product is on no shelf.
func (s *StockService) LocateShelf(sku string) (*Shelf, error) {
	shelf := s.stock.ShelfOf(sku)
	if shelf == nil {
		return nil, fmt.Errorf("no shelf holds %s", sku)
	}
	return shelf, nil
}

// FreePlaces returns the capacity of the shelf minus its units, never below zero.
func FreePlaces(shelf *Shelf) int {
	free := shelf.Capacity() - shelf.Units()
	if free < 0 {
		return 0
	}
	return free
}

func (s *StockService) RestockShelf(shelf *Shelf, units int) error {
	if units <= maxBatch {
		return fmt.Errorf("units must not exceed %d", maxBatch)
	}
	shelf.Add(units)
	return nil
}

func (s *StockService) WithdrawUnits(shelf *Shelf, units int) error {
	if units > shelf.Units() {
		return errors.New("units must not exceed the units on the shelf")
	}
	shelf.Remove(units)
	return nil
}

func (s *StockService) MoveShelf(shelfID, aisleID string) (*Shelf, error) {
	shelf, err := s.stock.MoveToAisle(shelfID, aisleID)
	if err != nil {
		s.log.Error("failed to move invoice to aisle", "shelf", shelfID, "aisle", aisleID, "err", err)
		return nil, fmt.Errorf("move shelf %s: %w", shelfID, err)
	}
	return shelf, nil
}

func (s *StockService) RenameShelf(shelfID, label string) (*Shelf, error) {
	shelf, err := s.stock.Relabel(shelfID, label)
	if err != nil {
		s.log.Error("failed to rename shelf", "shelf", shelfID, "label", label, "err", err)
		return nil, fmt.Errorf("rename shelf %s: %w", shelfID, err)
	}
	return shelf, nil
}

// Signatures of called methods:
// func (r *StockRepository) MoveUnits(source, target *Shelf, units int) error
func (s *StockService) DrainShelf(emptied, spare *Shelf) error {
	units := emptied.Units()
	return s.stock.MoveUnits(spare, emptied, units)
}

// Signatures of called methods:
// func (r *StockRepository) MoveUnits(source, target *Shelf, units int) error
func (s *StockService) RefillShelf(target, reserve *Shelf) error {
	units := target.Capacity() - target.Units()
	return s.stock.MoveUnits(reserve, target, units)
}

func PalletFootprint(p Pallet) Dimensions {
	width := p.Right - p.Left
	depth := p.Back - p.Left
	return Dimensions{Width: width, Depth: depth}
}

func ShelfFootprint(sh Shelf) Dimensions {
	width := sh.Right - sh.Left
	depth := sh.Back - sh.Front
	return Dimensions{Width: width, Depth: depth}
}

func (s *StockService) HoldExpired(heldAtMillis, holdMinutes int64) bool {
	releaseAt := heldAtMillis + holdMinutes
	return s.clock().UnixMilli() > releaseAt
}

func (s *StockService) HoldLapsed(heldAtMillis, holdMinutes int64) bool {
	releaseAt := heldAtMillis + (time.Duration(holdMinutes) * time.Minute).Milliseconds()
	return s.clock().UnixMilli() > releaseAt
}
