package com.example.shop.ordering;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import org.springframework.context.ApplicationEventPublisher;

/** Samples of the order rules P08 and P03. */
public class DispatchDesk {

    private final ApplicationEventPublisher events;
    private final BookingStore bookings;
    private final RentalStore rentals;
    private final ImportRunStore runs;
    private final ReportMailer mailer;
    private final RowLoader loader;
    private final RowWriter writer;
    private final SubscriptionStore subscriptions;
    private final NoticeQueue queue;
    private final ProductRepository productRepository;
    private final RatesClient ratesClient;
    private final OrderRepository orderRepository;

    public DispatchDesk(ApplicationEventPublisher events, BookingStore bookings, RentalStore rentals,
                        ImportRunStore runs, ReportMailer mailer, RowLoader loader, RowWriter writer,
                        SubscriptionStore subscriptions, NoticeQueue queue,
                        ProductRepository productRepository, RatesClient ratesClient,
                        OrderRepository orderRepository) {
        this.events = events;
        this.bookings = bookings;
        this.rentals = rentals;
        this.runs = runs;
        this.mailer = mailer;
        this.loader = loader;
        this.writer = writer;
        this.subscriptions = subscriptions;
        this.queue = queue;
        this.productRepository = productRepository;
        this.ratesClient = ratesClient;
        this.orderRepository = orderRepository;
    }

    // P08 -------------------------------------------------------------

    // source: invented
    public void confirmBooking(Booking booking) {
        booking.confirm();
        events.publishEvent(new BookingConfirmed(booking.id()));
        bookings.save(booking);
    }

    // source: invented
    public void confirmRental(Rental rental) {
        rental.confirm();
        rentals.save(rental);
        events.publishEvent(new RentalConfirmed(rental.id()));
    }

    // source: invented
    public void finishImport(ImportRun run) {
        run.markCompleted();
        runs.save(run);
        mailer.sendReport(run.id());
        loader.loadRows(run.file());
    }

    // source: invented
    public void finishExport(ImportRun run) {
        writer.writeRows(run.file());
        run.markCompleted();
        runs.save(run);
        mailer.sendReport(run.id());
    }

    // source: invented
    public void pauseSubscription(Subscription sub) {
        sub.pause();
        queue.sendPaused(sub.id());
        subscriptions.save(sub);
    }

    // source: invented
    public void resumeSubscription(Subscription sub) {
        sub.resume();
        subscriptions.save(sub);
        queue.sendResumed(sub.id());
    }

    // P03 -------------------------------------------------------------

    // source: invented
    public List<Product> priceLines(List<Long> productIds) {
        List<Product> products = new ArrayList<>();
        for (Long productId : productIds) {
            products.add(productRepository.findById(productId).orElseThrow());
        }
        return products;
    }

    // source: invented
    public List<Product> stockLines(List<Long> productIds) {
        Map<Long, Product> byId = new HashMap<>();
        productRepository.findAllById(productIds).forEach(product -> byId.put(product.id(), product));
        return productIds.stream().map(byId::get).toList();
    }

    // source: invented
    public List<Integer> courierRates(List<Parcel> parcels) {
        List<Integer> rates = new ArrayList<>();
        for (Parcel parcel : parcels) {
            rates.add(ratesClient.quote(parcel.weightGrams()));
        }
        return rates;
    }

    // source: invented
    public List<Integer> courierQuotes(List<Parcel> parcels) {
        List<Integer> weights = new ArrayList<>();
        for (Parcel parcel : parcels) {
            weights.add(parcel.weightGrams());
        }
        return ratesClient.quoteAll(weights);
    }

    // source: invented
    public Map<Long, Integer> orderLineCounts(long customerId) {
        List<Order> orders = orderRepository.findByCustomerId(customerId);
        Map<Long, Integer> counts = new HashMap<>();
        orders.forEach(order -> counts.put(order.getId(), order.getLines().size()));
        return counts;
    }

    // source: invented
    public Map<Long, Integer> lineCountsFetched(long customerId) {
        List<Order> orders = orderRepository.findWithLinesByCustomerId(customerId);
        Map<Long, Integer> counts = new HashMap<>();
        orders.forEach(order -> counts.put(order.getId(), order.getLines().size()));
        return counts;
    }
}
