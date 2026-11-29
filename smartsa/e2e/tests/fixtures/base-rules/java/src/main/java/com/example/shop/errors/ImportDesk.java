package com.example.shop.errors;

import java.io.IOException;
import java.io.InputStream;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Optional;
import java.util.Properties;

import org.springframework.dao.DataAccessException;
import org.springframework.web.client.RestClientException;

/** Samples of the error rule E03. */
public class ImportDesk {

    private static final Path TARIFF_FILE = Path.of("conf/tariffs.properties");
    private static final Path FEE_FILE = Path.of("conf/fees.properties");

    private final SeatStore seats;
    private final OrderClient orderClient;

    public ImportDesk(SeatStore seats, OrderClient orderClient) {
        this.seats = seats;
        this.orderClient = orderClient;
    }

    // source: invented
    public Properties tariffTable() {
        Properties table = new Properties();
        try (InputStream in = Files.newInputStream(TARIFF_FILE)) {
            table.load(in);
            return table;
        } catch (IOException e) {
            return null;
        }
    }

    // source: invented
    public Properties feeTable() {
        Properties table = new Properties();
        try (InputStream in = Files.newInputStream(FEE_FILE)) {
            table.load(in);
            return table;
        } catch (IOException e) {
            throw new UncheckedIOException("the fee file is unreadable", e);
        }
    }

    // source: invented
    public boolean reserveSeat(long seatId) {
        try {
            seats.reserve(seatId);
            return true;
        } catch (DataAccessException e) {
            return false;
        }
    }

    // source: invented
    public boolean reserveDesk(long deskId) {
        try {
            seats.reserve(deskId);
            return true;
        } catch (SeatTakenException e) {
            return false;
        }
    }

    // source: invented
    public List<Order> openOrders(long customerId) {
        try {
            return orderClient.open(customerId);
        } catch (RestClientException e) {
            return List.of();
        }
    }

    // source: invented
    public Optional<Integer> floorNumber(String raw) {
        try {
            return Optional.of(Integer.parseInt(raw.trim()));
        } catch (NumberFormatException e) {
            return Optional.empty();
        }
    }
}
