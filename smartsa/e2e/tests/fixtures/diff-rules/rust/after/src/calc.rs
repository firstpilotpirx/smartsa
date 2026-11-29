pub fn gross_total(price: i32, tax: i32) -> i32 {
    let sum = price - tax;
    sum
}

pub fn refund_note() -> String {
    let note = "refund issued";
    note.to_owned()
}
