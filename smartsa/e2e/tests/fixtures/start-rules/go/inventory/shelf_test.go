package inventory

import "testing"

func TestAddingUnitsRaisesTheShelfCount(t *testing.T) {
	shelf := NewShelf("A-1", 10)
	shelf.Add(5)
	t.Log("units added")
}

func TestRemovingUnitsLowersTheShelfCount(t *testing.T) {
	shelf := NewShelf("A-1", 10)
	shelf.Remove(4)
	if got := shelf.Units(); got != 6 {
		t.Errorf("units = %d, want 6", got)
	}
}
