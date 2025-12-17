use serde::{Deserialize, Serialize};
use pricelevel::{MatchResult, Side};
use uuid::Uuid;

#[derive(Debug, Deserialize, Clone, Copy)]
pub enum OrderType {
    Limit,
    Market,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize, Clone)]
pub struct OrderRequest {
    pub symbol: String,
    pub side: Side,
    pub order_type: OrderType,
    pub price: u64,
    pub quantity: u32,
    pub owner_id: Uuid, // New field: Identity
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum IncomingMessage {
    PlaceOrder(OrderRequest),
}

#[derive(Debug, Serialize, Clone)]
pub struct Level {
    pub price: u64,
    pub quantity: u32,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OrderBookState {
    pub symbol: String,
    pub bids: Vec<Level>,
    pub asks: Vec<Level>,
    pub last_price: Option<u64>,
    pub mid_price: Option<f64>,
}

impl From<&orderbook_rs::EnrichedSnapshot> for OrderBookState {
    fn from(snapshot: &orderbook_rs::EnrichedSnapshot) -> Self {
        OrderBookState {
            symbol: snapshot.symbol.clone(),
            bids: snapshot
                .bids
                .iter()
                .take(10)
                .map(|l| Level {
                    price: l.price,
                    quantity: l.total_quantity() as u32,
                })
                .collect(),
            asks: snapshot
                .asks
                .iter()
                .take(10)
                .map(|l| Level {
                    price: l.price,
                    quantity: l.total_quantity() as u32,
                })
                .collect(),
            last_price: None,
            mid_price: Some(snapshot.mid_price.unwrap_or(0.0)),
        }
    }
}

#[derive(Serialize, Clone)]
pub struct TradeDto {
    pub symbol: String,
    pub match_result: MatchResult,
}


#[derive(Serialize)]
#[serde(tag = "type", content = "payload")]
pub enum MarketEvent {
    Snapshot(OrderBookState),
    Trade(TradeDto), 
}
#[allow(unused)]
#[derive(Debug, Clone)]
pub enum OrderAction {
    Placed,
    Cancelled,
}

#[derive(Debug, Clone)]
pub struct OrderEventDto {
    pub order_id: uuid::Uuid,
    pub symbol: String,
    pub side: pricelevel::Side,
    pub price: u64,
    pub quantity: u32,
    pub order_type: OrderType,
    pub action: OrderAction,
    pub agent_id: uuid::Uuid,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}