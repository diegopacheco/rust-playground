use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const CUSTOMERS: [&str; 4] = ["ana", "bob", "carl", "dora"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Order {
    pub id: u64,
    pub customer: String,
    pub cents: u64,
}

pub fn generate(count: u64) -> impl Iterator<Item = Order> {
    (1..=count)
        .zip(CUSTOMERS.iter().cycle())
        .map(|(id, customer)| Order {
            id,
            customer: (*customer).to_owned(),
            cents: id * 100,
        })
}

#[derive(Debug, Default, PartialEq)]
pub struct Ledger {
    pub orders: u64,
    pub rejected: u64,
    pub cents_by_customer: BTreeMap<String, u64>,
}

impl Ledger {
    pub fn accept(&mut self, order: Order) {
        self.orders += 1;
        *self.cents_by_customer.entry(order.customer).or_default() += order.cents;
    }

    pub fn reject(&mut self) {
        self.rejected += 1;
    }
}
