package web

import (
	"net/http"

	"example.com/shop/auth"
)

type WishlistHandler struct {
	wishlist *WishlistStore
}

func (h *WishlistHandler) RemoveWishlistItem(w http.ResponseWriter, r *http.Request) {
	itemID := r.PathValue("item_id")
	h.wishlist.DropItem(r.Context(), itemID)
	w.WriteHeader(http.StatusNoContent)
}

func (h *WishlistHandler) ChangeWishlistTitle(w http.ResponseWriter, r *http.Request) {
	user := auth.UserFrom(r.Context())
	title := r.FormValue("title")
	h.wishlist.Rename(r.Context(), user.ID, title)
	w.WriteHeader(http.StatusNoContent)
}
