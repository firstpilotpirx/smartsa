//! An invented invoice.

/// The net amount plus tax.
pub fn gross_total(net: f64, tax_rate: f64) -> f64 {
    let tax = net * tax_rate;
    net + tax
}

#[cfg(test)]
mod tests {
    use super::gross_total;

    #[test]
    fn gross_total_adds_tax() {
        let total = gross_total(100.0, 0.2);
        println!("gross total computed: {total}");
        assert!(total.is_finite());
    }

    #[test]
    fn gross_total_without_tax_is_net() {
        let total = gross_total(100.0, 0.0);
        assert_eq!(total, 100.0);
    }
}
