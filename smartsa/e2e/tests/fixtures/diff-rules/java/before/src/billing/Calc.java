package billing;

class Calc {
    int grossTotal(int price, int tax) {
        int sum = price + tax;
        return sum;
    }

    String refundNote() {
        String note = "refund isued";
        return note;
    }
}
