package com.example.shop.coupon;

// source: invented
public class CouponValidator {

    private final CouponStore coupons;
    private final MailGateway mail;

    public CouponValidator(CouponStore coupons, MailGateway mail) {
        this.coupons = coupons;
        this.mail = mail;
    }

    public void grantWelcomeCoupon(Customer customer) {
        Coupon coupon = Coupon.welcome(customer.number());
        coupons.save(coupon);
        mail.send(customer.email(), "Your welcome code: " + coupon.code());
    }
}
