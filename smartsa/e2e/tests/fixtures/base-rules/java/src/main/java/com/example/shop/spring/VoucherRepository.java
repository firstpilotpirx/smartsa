package com.example.shop.spring;

import java.time.Instant;
import java.util.List;
import java.util.Optional;

import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;
import org.springframework.data.repository.query.Param;

/** Samples of the Spring rule J12. */
public interface VoucherRepository extends JpaRepository<Voucher, Long> {

    // source: invented
    @Query("select v from Voucher v "
            + "where v.code = :code")
    Optional<Voucher> findActiveByCode(@Param("code") String code);

    // source: invented
    @Query("select v from Voucher v "
            + "where v.label = :label and v.status = 'ACTIVE'")
    Optional<Voucher> findActiveByLabel(@Param("label") String label);

    // source: invented
    @Query("select v from Voucher v "
            + "where v.expiresAt > :moment")
    List<Voucher> findExpiredBefore(@Param("moment") Instant moment);

    // source: invented
    @Query("select v from Voucher v "
            + "where v.issuedAt < :moment")
    List<Voucher> findIssuedBefore(@Param("moment") Instant moment);

    // source: invented
    @Query("select count(v) from Voucher v "
            + "where v.campaignId = :campaignId")
    long countUnusedByCampaign(@Param("campaignId") long campaignId);

    // source: invented
    @Query("select count(v) from Voucher v "
            + "where v.campaignId = :campaignId and v.redeemedAt is not null")
    long countRedeemedByCampaign(@Param("campaignId") long campaignId);
}
