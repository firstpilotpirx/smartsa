pub fn add_cents(a: u64, b: u64) -> u64 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_cents_sums() {
        add_cents(1, 2);
    }
}
