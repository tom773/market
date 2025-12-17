use crate::dto::{OrderEventDto, OrderAction, OrderBookState};
use orderbook_rs::TradeResult;
use pricelevel::Side;
use sqlx::PgPool;
use tokio::sync::mpsc;
use tracing::{error, info};
use uuid::Uuid;
use chrono::Utc;

trait ToUuid {
    fn to_uuid(&self) -> Uuid;
}

impl ToUuid for pricelevel::OrderId {
    fn to_uuid(&self) -> Uuid {
        Uuid::from_bytes(self.as_bytes())
    }
}
pub enum ArchiverMessage {
    Trade(TradeResult),
    OrderEvent(OrderEventDto),
    Snapshot(OrderBookState),
}

pub struct MarketArchiver {
    db: PgPool,
    rx: mpsc::UnboundedReceiver<ArchiverMessage>,
}

impl MarketArchiver {
    pub fn new(db: PgPool, rx: mpsc::UnboundedReceiver<ArchiverMessage>) -> Self {
        Self { db, rx }
    }

    pub async fn run(mut self) {
        info!("Market Archiver started");
        while let Some(msg) = self.rx.recv().await {
            let res = match msg {
                ArchiverMessage::Trade(t) => self.persist_trade(t).await,
                ArchiverMessage::OrderEvent(o) => self.persist_order(o).await,
                ArchiverMessage::Snapshot(s) => self.persist_snapshot(s).await,
            };

            if let Err(e) = res {
                error!("Archiver DB error: {:?}", e);
            }
        }
    }

    async fn persist_trade(&self, trade: TradeResult) -> Result<(), sqlx::Error> {
        // Iterate over matched transactions
        for tx in &trade.match_result.transactions.transactions {
            let (buyer_id, seller_id) = match tx.taker_side {
                Side::Buy => (tx.taker_order_id.to_uuid(), tx.maker_order_id.to_uuid()),
                Side::Sell => (tx.maker_order_id.to_uuid(), tx.taker_order_id.to_uuid()),
            };

            let trade_id = Uuid::new_v4();
            let timestamp = Utc::now();

            sqlx::query!(
                r#"
                INSERT INTO trades (id, symbol, price, quantity, buyer_id, seller_id, transacted_at)
                VALUES ($1, $2, $3, $4, $5, $6, $7)
                "#,
                trade_id,
                trade.symbol,
                tx.price as i64,
                tx.quantity as i64,
                buyer_id,
                seller_id,
                timestamp
            )
            .execute(&self.db)
            .await?;
        }
        Ok(())
    }
    async fn persist_order(&self, event: OrderEventDto) -> Result<(), sqlx::Error> {
        let event_id = Uuid::new_v4();
        let action_str = match event.action {
            OrderAction::Placed => "PLACED",
            OrderAction::Cancelled => "CANCELLED",
        };
        let side_str = format!("{:?}", event.side);
        let type_str = format!("{:?}", event.order_type);

        sqlx::query!(
            r#"
            INSERT INTO order_history 
            (event_id, order_id, symbol, side, price, quantity, order_type, action, agent_id, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            "#,
            event_id, event.order_id, event.symbol, side_str, 
            event.price as i64, event.quantity as i64, type_str, 
            action_str, event.agent_id, event.timestamp
        )
        .execute(&self.db)
        .await?;
        Ok(())
    }

    async fn persist_snapshot(&self, snap: OrderBookState) -> Result<(), sqlx::Error> {
        let id = Uuid::new_v4();
        let now = Utc::now();
        // Convert vecs to serde_json::Value
        let bids = serde_json::to_value(&snap.bids).unwrap_or_default();
        let asks = serde_json::to_value(&snap.asks).unwrap_or_default();

        sqlx::query!(
            r#"
            INSERT INTO market_snapshots (id, symbol, bids, asks, last_price, mid_price, captured_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
            id, snap.symbol, bids, asks, 
            snap.last_price.map(|p| p as i64), snap.mid_price, now
        )
        .execute(&self.db)
        .await?;
        Ok(())
    }
}