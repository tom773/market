use crate::{
    goods::*,
};
use orderbook_rs::{EnrichedSnapshot, OrderBook, TradeListener, TradeResult};
use pricelevel::{Side, TimeInForce};
use rand::prelude::*;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Serialize)]
pub struct Exchange {
    #[serde(skip)]
    pub goods: HashMap<Good, OrderBook<()>>,
}

impl Exchange {
    pub fn new(goods: Vec<Good>, tx_trade: tokio::sync::mpsc::UnboundedSender<TradeResult>) -> Self {
        let mut order_books = HashMap::new();

        for good in goods {
            let tx = tx_trade.clone();

            let listener: TradeListener = Arc::new(move |trade: &TradeResult| {
                let _ = tx.send(trade.clone());
            });

            let book = OrderBook::with_trade_listener(&good.name.name(), listener);
            order_books.insert(good.clone(), book);
        }

        Self { goods: order_books }
    }

    pub fn enriched_snapshot(&self) -> HashMap<String, (EnrichedSnapshot, u64)> {
        self.goods
            .iter()
            .map(|(good, book)| {
                (
                    good.name.name().to_string(),
                    (
                        book.enriched_snapshot(100),
                        book.last_trade_price().unwrap_or(0),
                    ),
                )
            })
            .collect()
    }
    pub fn get_book(&mut self, good_name: &str) -> Option<&mut OrderBook<()>> {
        for (good, book) in &mut self.goods {
            if good.name.name() == good_name {
                return Some(book);
            }
        }
        None
    }
}
#[allow(dead_code)]
pub fn seed_exchange(exchange: &mut Exchange) {
    for (good, book) in &mut exchange.goods {
        let base_price = good.base_price.0 as i64;
        let mut rng = rand::rng();

        for _ in 0..5 {
            let price = rng
                .random_range((base_price - 100)..(base_price - 1))
                .max(1) as u64;
            let quantity = rng.random_range(1..10) as u64;

            let _ = book.add_limit_order(
                pricelevel::OrderId::new(),
                price,
                quantity,
                Side::Buy,
                TimeInForce::Gtc,
                None,
            );

            let price = rng
                .random_range((base_price + 1)..(base_price + 100))
                .max(1) as u64;
            let quantity = rng.random_range(1..10) as u64;

            let _ = book.add_limit_order(
                pricelevel::OrderId::new(),
                price,
                quantity,
                Side::Sell,
                TimeInForce::Gtc,
                None,
            );
        }
    }
}
