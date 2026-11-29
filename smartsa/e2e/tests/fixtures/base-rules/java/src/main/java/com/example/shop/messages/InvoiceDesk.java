package com.example.shop.messages;

import java.util.NoSuchElementException;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;

/** Samples of the message rules L05 and L06. */
public class InvoiceDesk {

    private static final Logger log = LoggerFactory.getLogger(InvoiceDesk.class);

    private final InvoiceStore invoices;
    private final ArchiveGateway archive;
    private final VoidingService voiding;

    public InvoiceDesk(InvoiceStore invoices, ArchiveGateway archive, VoidingService voiding) {
        this.invoices = invoices;
        this.archive = archive;
        this.voiding = voiding;
    }

    // ---- L05: the text of an error or a log does not match the code

    // source: https://github.com/spring-projects/spring-boot/commit/46470934d7a9eafe57b5de83da8e9bfd29d68cad
    public void archiveInvoice(long invoiceId) {
        try {
            archive.store(invoices.byId(invoiceId));
        } catch (ArchiveFailure e) {
            log.warn("Failed to archive receipt {}", invoiceId, e);
        }
    }

    // source: https://github.com/spring-projects/spring-boot/commit/46470934d7a9eafe57b5de83da8e9bfd29d68cad
    public void archiveCreditNote(long noteId) {
        try {
            archive.store(invoices.creditNote(noteId));
        } catch (ArchiveFailure e) {
            log.warn("Failed to archive credit note {}", noteId, e);
        }
    }

    // source: https://github.com/spring-projects/spring-framework/commit/201827cb0ba3a853e34b824845ddfe0b7f41d0c7
    public Invoice mergedInvoice(String number) {
        Invoice found = invoices.byNumber(number);
        if (found == null) {
            throw new NoSuchElementException("No customer found with number " + number);
        }
        return found.merged();
    }

    // source: https://github.com/spring-projects/spring-framework/commit/201827cb0ba3a853e34b824845ddfe0b7f41d0c7
    public Quote mergedQuote(String number) {
        Quote found = invoices.quoteByNumber(number);
        if (found == null) {
            throw new NoSuchElementException("No quote found with number " + number);
        }
        return found.merged();
    }

    // source: invented
    public void settleInvoice(long customerId, long invoiceId) {
        invoices.markPaid(invoiceId);
        log.info("Customer {} paid invoice {}", invoiceId, customerId);
    }

    // source: invented
    public void settleBill(long customerId, long billId) {
        invoices.markPaid(billId);
        log.info("Customer {} paid bill {}", customerId, billId);
    }

    // ---- L06: the exception type or the HTTP status names another cause

    // source: https://github.com/spring-projects/spring-framework/commit/e4fcad9f936ba492f28ec5f0421eea4b3f76f8aa
    public Invoice invoiceForPrint(long id) {
        Invoice invoice = invoices.byId(id);
        if (invoice == null) {
            throw new IllegalArgumentException("no invoice " + id);
        }
        return invoice;
    }

    // source: https://github.com/spring-projects/spring-framework/commit/e4fcad9f936ba492f28ec5f0421eea4b3f76f8aa
    public Invoice invoiceForMail(long id) {
        Invoice invoice = invoices.byId(id);
        if (invoice == null) {
            throw new InvoiceNotFoundException(id);
        }
        return invoice;
    }

    // source: invented
    public ResponseEntity<Object> voidInvoice(long id) {
        VoidResult result = voiding.voidOne(id);
        if (!result.done()) {
            return ResponseEntity.ok(result.error());
        }
        return ResponseEntity.ok(result.invoice());
    }

    // source: invented
    public ResponseEntity<Object> cancelInvoice(long id) {
        VoidResult result = voiding.cancelOne(id);
        if (!result.done()) {
            return ResponseEntity.badRequest().body(result.error());
        }
        return ResponseEntity.ok(result.invoice());
    }

    // source: invented
    public ResponseEntity<String> renameInvoice(long id, String title) {
        if (title == null || title.isBlank()) {
            return new ResponseEntity<>("title is empty", HttpStatus.INTERNAL_SERVER_ERROR);
        }
        invoices.rename(id, title);
        return ResponseEntity.ok(title);
    }

    // source: invented
    public ResponseEntity<String> retitleQuote(long id, String title) {
        if (title == null || title.isBlank()) {
            return new ResponseEntity<>("title is empty", HttpStatus.BAD_REQUEST);
        }
        invoices.retitle(id, title);
        return ResponseEntity.ok(title);
    }
}
