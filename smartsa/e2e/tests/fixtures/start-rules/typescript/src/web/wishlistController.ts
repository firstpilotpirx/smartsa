import { Body, Controller, Delete, Param, Put, Req } from "@nestjs/common";
import { AuthenticatedRequest } from "./request";
import { WishlistRepository } from "./wishlistRepository";

@Controller("wishlists")
export class WishlistController {
  constructor(private readonly wishlists: WishlistRepository) {}

  @Delete(":wishlistId/items/:itemId")
  async removeWishlistItem(@Param("wishlistId") wishlistId: string, @Param("itemId") itemId: string): Promise<void> {
    const wishlist = await this.wishlists.findById(wishlistId);
    wishlist.dropItem(itemId);
    await this.wishlists.save(wishlist);
  }

  @Put(":wishlistId/title")
  async changeWishlistTitle(
    @Param("wishlistId") wishlistId: string,
    @Body("title") title: string,
    @Req() request: AuthenticatedRequest,
  ): Promise<void> {
    const wishlist = await this.wishlists.findByIdAndOwnerId(wishlistId, request.user.id);
    wishlist.rename(title);
    await this.wishlists.save(wishlist);
  }
}
