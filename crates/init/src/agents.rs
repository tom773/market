use crate::dto::{IncomingMessage, OrderRequest, OrderType};
use pricelevel::{Side}; // You might need to generate IDs or let the system do it
use rand::prelude::*;
use tokio::sync::mpsc;
use tracing::{info, warn};
use uuid::Uuid;

pub trait Agent: Send + Sync {
    fn act(&mut self, tx: &mpsc::Sender<IncomingMessage>);
}

#[derive(Debug)]
pub struct NoiseTrader {
    pub name: String,
    pub id: Uuid,
    pub valuation_factor: f64,
    pub activity_rate: f64,
    pub symbols: Vec<String>, // Agent needs to know what exists
}

impl NoiseTrader {
    pub fn new(name: &str, symbols: Vec<String>) -> Self {
        Self {
            name: name.to_string(),
            id: Uuid::new_v4(),
            valuation_factor: 0.05,
            activity_rate: 0.02,
            symbols,
        }
    }
}

impl Agent for NoiseTrader {
    fn act(&mut self, tx: &mpsc::Sender<IncomingMessage>) {
        let mut rng = rand::rng();
        
        for symbol in &self.symbols {
            if rng.random_bool(self.activity_rate) {
                let base_price = 10000.0; 
                
                let valuation = base_price * (1.0 + rng.random_range(-self.valuation_factor..self.valuation_factor));
                let side = if rng.random_bool(0.5) { Side::Buy } else { Side::Sell };
                let quantity = rng.random_range(1..10) as u32;

                let order = OrderRequest {
                    symbol: symbol.clone(),
                    side,
                    order_type: OrderType::Limit,
                    price: valuation as u64,
                    quantity,
                    owner_id: self.id, // Identify myself
                };

                let msg = IncomingMessage::PlaceOrder(order);
                
                if let Err(e) = tx.try_send(msg) {
                    warn!("{} failed to send order: {:?}", self.name, e);
                } else {
                    info!("{} sent {:?} order for {}", self.name, side, symbol);
                }
            }
        }
    }
}