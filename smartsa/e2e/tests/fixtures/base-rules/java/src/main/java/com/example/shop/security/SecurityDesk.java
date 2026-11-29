package com.example.shop.security;

import java.util.Optional;

import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.security.access.AccessDeniedException;
import org.springframework.security.access.prepost.PreAuthorize;
import org.springframework.security.core.annotation.AuthenticationPrincipal;
import org.springframework.web.bind.annotation.DeleteMapping;
import org.springframework.web.bind.annotation.PatchMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.PutMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RestController;

/** Samples of the security rules S01, S03 and S10. */
@RestController
public class SecurityDesk {

    private static final org.slf4j.Logger log = org.slf4j.LoggerFactory.getLogger(SecurityDesk.class);

    private final MemberStore members;
    private final ApiKeyStore apiKeys;
    private final AddressRepository addresses;
    private final CardRepository cards;
    private final ParcelRepository parcels;
    private final PalletRepository pallets;
    private final ReviewRepository reviews;
    private final CommentRepository comments;
    private final ShopperStore shoppers;
    private final PasswordEncoder encoder;
    private final TokenIssuer tokens;
    private final ResetMailer mails;

    public SecurityDesk(MemberStore members, ApiKeyStore apiKeys, AddressRepository addresses,
                        CardRepository cards, ParcelRepository parcels, PalletRepository pallets,
                        ReviewRepository reviews, CommentRepository comments, ShopperStore shoppers,
                        PasswordEncoder encoder, TokenIssuer tokens, ResetMailer mails) {
        this.members = members;
        this.apiKeys = apiKeys;
        this.addresses = addresses;
        this.cards = cards;
        this.parcels = parcels;
        this.pallets = pallets;
        this.reviews = reviews;
        this.comments = comments;
        this.shoppers = shoppers;
        this.encoder = encoder;
        this.tokens = tokens;
        this.mails = mails;
    }

    // S01 -------------------------------------------------------------

    // source: invented
    public long enrolMember(SignupForm form) {
        log.info("new member signup {}", form);
        Member member = members.create(form.email(), encoder.encode(form.password()));
        return member.id();
    }

    // source: invented
    public long enrolPartner(SignupForm form) {
        Member partner = members.create(form.email(), encoder.encode(form.password()));
        log.info("new partner {} signed up", partner.id());
        return partner.id();
    }

    // source: invented
    public void rotateApiKey(long clientId) {
        String oldKey = apiKeys.current(clientId);
        if (apiKeys.inUse(oldKey)) {
            throw new IllegalStateException("key " + oldKey + " is still in use");
        }
        apiKeys.replace(clientId);
    }

    // source: invented
    public void rotateWebhookKey(long clientId) {
        String oldKey = apiKeys.current(clientId);
        if (apiKeys.inUse(oldKey)) {
            throw new IllegalStateException("the key of client " + clientId + " is still in use");
        }
        apiKeys.replace(clientId);
    }

    // source: invented
    public void admitVisitor(VisitorPass pass) {
        if (!pass.valid()) {
            throw new AccessDeniedException("visitor pass rejected: " + pass);
        }
        members.markVisit(pass.badgeNumber());
    }

    // source: invented
    public void admitCourier(VisitorPass pass) {
        if (!pass.valid()) {
            throw new AccessDeniedException("visitor pass rejected for badge " + pass.badgeNumber());
        }
        members.markVisit(pass.badgeNumber());
    }

    // S03 -------------------------------------------------------------

    // source: invented
    @DeleteMapping("/addresses/{addressId}")
    public void dropAddress(@PathVariable long addressId, @AuthenticationPrincipal Customer customer) {
        log.debug("customer {} drops an address", customer.id());
        addresses.deleteById(addressId);
    }

    // source: invented
    @DeleteMapping("/cards/{cardId}")
    public void dropCard(@PathVariable long cardId, @AuthenticationPrincipal Customer customer) {
        PaymentCard card = cards.findByIdAndOwnerId(cardId, customer.id()).orElseThrow();
        cards.delete(card);
    }

    // source: invented
    @PatchMapping("/parcels/{parcelId}/label")
    public void relabelParcel(@PathVariable long parcelId, @RequestBody String label,
                              @AuthenticationPrincipal Customer customer) {
        Parcel parcel = parcels.findById(parcelId).orElseThrow();
        parcel.relabel(label);
        parcels.save(parcel);
    }

    // source: invented
    @PatchMapping("/pallets/{palletId}/label")
    public void relabelPallet(@PathVariable long palletId, @RequestBody String label,
                              @AuthenticationPrincipal Customer customer) {
        Pallet pallet = pallets.findById(palletId).orElseThrow();
        if (pallet.ownerId() != customer.id()) {
            throw new AccessDeniedException("pallet " + palletId + " belongs to another customer");
        }
        pallet.relabel(label);
        pallets.save(pallet);
    }

    // source: invented
    @PutMapping("/reviews/{reviewId}")
    public void updateReview(@PathVariable long reviewId, @RequestBody ReviewText body) {
        String text = body.text().strip();
        reviews.updateText(reviewId, text);
    }

    // source: invented
    @PutMapping("/comments/{commentId}")
    @PreAuthorize("@commentGuard.isAuthor(#commentId, authentication)")
    public void editComment(@PathVariable long commentId, @RequestBody ReviewText body) {
        String text = body.text().strip();
        comments.updateText(commentId, text);
    }

    // S10 -------------------------------------------------------------

    // source: https://github.com/keycloak/keycloak/commit/a46b9453ecfed096c5e979aa9682f90e025195bb
    public LoginStep usernameAuthStep(String username) {
        Optional<Shopper> shopper = shoppers.lookup(username);
        if (shopper.isEmpty()) {
            return LoginStep.error("This user does not exist");
        }
        return LoginStep.askPassword(username);
    }

    // source: https://github.com/keycloak/keycloak/commit/a46b9453ecfed096c5e979aa9682f90e025195bb
    public LoginStep emailAuthStep(String username) {
        Optional<Shopper> shopper = shoppers.lookup(username);
        log.debug("identity step, known user: {}", shopper.isPresent());
        return LoginStep.askPassword(username);
    }

    // source: https://github.com/keycloak/keycloak/commit/b03b390dd2475979d97f34891b96839a68cd7097
    public SignInResult signInShopper(String email, String password) {
        Shopper shopper = shoppers.byEmail(email);
        if (shopper == null) {
            return SignInResult.failed("No account uses this email");
        }
        if (!encoder.matches(password, shopper.passwordHash())) {
            return SignInResult.failed("Wrong password");
        }
        return SignInResult.ok(tokens.issue(shopper));
    }

    // source: https://github.com/keycloak/keycloak/commit/b03b390dd2475979d97f34891b96839a68cd7097
    public SignInResult signInClerk(String email, String password) {
        Shopper clerk = shoppers.byEmail(email);
        if (clerk == null || !encoder.matches(password, clerk.passwordHash())) {
            return SignInResult.failed("Invalid email or password");
        }
        return SignInResult.ok(tokens.issue(clerk));
    }

    // source: invented
    public ResponseEntity<Void> passwordResetRequest(String email) {
        Optional<Shopper> shopper = shoppers.lookup(email);
        if (shopper.isEmpty()) {
            return ResponseEntity.status(HttpStatus.NOT_FOUND).build();
        }
        mails.sendResetLink(shopper.get());
        return ResponseEntity.accepted().build();
    }

    // source: invented
    public ResponseEntity<Void> passwordResetMail(String email) {
        Optional<Shopper> shopper = shoppers.lookup(email);
        shopper.ifPresent(mails::sendResetLink);
        return ResponseEntity.accepted().build();
    }
}
