package com.example.shop.ddd;

/** Invented DD04 samples: entity state changed by setters or by domain methods. */
public class AccountDesk {
    private final OrderStore orders;
    private final CustomerStore customers;

    public AccountDesk(OrderStore orders, CustomerStore customers) {
        this.orders = orders;
        this.customers = customers;
    }

    // source: invented
    public void settleOrder(Order order, Payment payment) {
        order.setStatus(OrderStatus.PAID);
        order.setPaidAt(payment.time());
        orders.save(order);
    }

    // source: invented
    public OrderView closeOrder(Order order, Payment payment) {
        order.markPaid(payment);
        orders.save(order);
        OrderView view = new OrderView(order.id());
        view.setStatus(OrderView.PAID_LABEL);
        return view;
    }

    // source: invented
    public void debitWallet(Account account, long cents) {
        account.setBalance(account.getBalance() - cents);
    }

    // source: invented
    public Statement chargeWallet(Account account, long cents) {
        account.withdraw(cents);
        Statement statement = new Statement(account.id());
        statement.setBalance(account.getBalance());
        return statement;
    }

    // source: invented
    public void blockCustomer(Customer customer, String reason) {
        customer.setState(CustomerState.BLOCKED);
        customer.setBlockedReason(reason);
        customers.save(customer);
    }

    // source: invented
    public AuditEntry suspendCustomer(Customer customer, String reason) {
        customer.block(reason);
        customers.save(customer);
        AuditEntry entry = new AuditEntry(customer.id());
        entry.setAction(AuditAction.CUSTOMER_BLOCKED);
        return entry;
    }
}
