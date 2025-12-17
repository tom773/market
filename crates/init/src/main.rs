use anyhow::Result;
use axum::{
    Router,
    extract::{
        State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    response::IntoResponse,
    routing::get,
};
use futures_util::{sink::SinkExt, stream::StreamExt};
use std::{fs::File, io::Read, net::SocketAddr, sync::Arc, time::Duration};
use tokio::sync::{broadcast, mpsc};
use tower_http::cors::CorsLayer;
use tracing::{info, warn};
use uuid::Uuid;

mod agents;
mod dto;
mod goods;
mod market;
mod settlement;

use crate::{agents::*, dto::*, goods::*, market::*, settlement::*};
use shared::prelude::*;

use orderbook_rs::TradeResult;
use pricelevel::{OrderId, TimeInForce, setup_logger};

struct AppState {
    tx_market_data: broadcast::Sender<Vec<u8>>, // Outbound (Data Feed)
    tx_order_entry: mpsc::Sender<IncomingMessage>, // Inbound (Order Entry)
}

#[tokio::main]
async fn main() -> Result<()> {
    setup_logger();

    let pool = get_db().await?;
    sqlx::query!("TRUNCATE TABLE trades RESTART IDENTITY")
        .execute(&pool)
        .await?;
    sqlx::query!("TRUNCATE TABLE order_history RESTART IDENTITY")
        .execute(&pool)
        .await?;
    sqlx::query!("TRUNCATE TABLE market_snapshots RESTART IDENTITY")
        .execute(&pool)
        .await?;

    let config = crate::load_config("base/goods.ron").expect("Failed to load config");

    let symbols: Vec<String> = config
        .goods
        .iter()
        .map(|g| g.name.name().to_string())
        .collect();

    let mut agents: Vec<agents::NoiseTrader> = (0..10)
        .map(|x| agents::NoiseTrader::new(&format!("Agent {}", x), symbols.clone()))
        .collect();

    info!("Initialized {} agents", agents.len());

    let (tx_data, _rx_data) = broadcast::channel(100);
    let (tx_orders, mut rx_orders) = mpsc::channel::<IncomingMessage>(1000);
    let (tx_trades, mut rx_trades) = mpsc::unbounded_channel::<TradeResult>();
    let (tx_archive, rx_archive) = mpsc::unbounded_channel::<settlement::ArchiverMessage>();

    tokio::spawn(async move {
        let archiver = MarketArchiver::new(pool, rx_archive);
        archiver.run().await;
    });

    let mut exchange = Exchange::new(config.goods, tx_trades);
    let tx_data_actor = tx_data.clone();
    let tx_orders_actor = tx_orders.clone(); // Clone for agents to use inside the loop

    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_millis(200));
        let mut archive_interval = tokio::time::interval(Duration::from_secs(5));
        let mut _tick = 0u64;

        loop {
            tokio::select! {
                Some(msg) = rx_orders.recv() => {
                    match msg {
                        IncomingMessage::PlaceOrder(req) => {
                            if let Some(book) = exchange.get_book(&req.symbol) {
                                let internal_order_id = OrderId::new();

                                let _ = book.add_limit_order(
                                    internal_order_id,
                                    req.price,
                                    req.quantity as u64,
                                    req.side,
                                    TimeInForce::Gtc,
                                    None
                                );

                                let event = OrderEventDto {
                                    order_id: Uuid::new_v4(),
                                    symbol: req.symbol.clone(),
                                    side: req.side,
                                    price: req.price,
                                    quantity: req.quantity,
                                    order_type: req.order_type,
                                    action: dto::OrderAction::Placed,
                                    agent_id: req.owner_id,
                                    timestamp: chrono::Utc::now(),
                                };
                                let _ = tx_archive.send(settlement::ArchiverMessage::OrderEvent(event));
                            }
                        }
                    }
                }

                Some(trade) = rx_trades.recv() => {
                    let _ = tx_archive.send(settlement::ArchiverMessage::Trade(trade.clone()));

                    let trade_dto = crate::dto::TradeDto {
                        symbol: trade.symbol.clone(),
                        match_result: trade.match_result.clone(),
                    };
                    let event = MarketEvent::Trade(trade_dto);

                    if let Ok(binary) = rmp_serde::to_vec_named(&event) {
                        let _ = tx_data_actor.send(binary);
                    }
                }

                _ = interval.tick() => {
                    let snapshot = exchange.enriched_snapshot();
                    for (_symbol, (book_snap, _)) in snapshot {
                        let state = OrderBookState::from(&book_snap);

                        let event = MarketEvent::Snapshot(state);
                        if let Ok(binary) = rmp_serde::to_vec_named(&event) {
                                let _ = tx_data_actor.send(binary);
                        }
                    }

                    for agent in &mut agents {
                        agent.act(&tx_orders_actor);
                    }
                    if _tick == 500 {
                        std::process::exit(0);
                    }
                        _tick += 1;
                    }
                _ = archive_interval.tick() => {
                    let snapshot = exchange.enriched_snapshot();
                    for (_symbol, (book_snap, _)) in snapshot {
                        let state = OrderBookState::from(&book_snap);
                        // Only send to archiver here!
                        let _ = tx_archive.send(settlement::ArchiverMessage::Snapshot(state));
                    }
                    info!("Archived market snapshot");
                }
            }
        }
    });

    let app_state = Arc::new(AppState {
        tx_market_data: tx_data,
        tx_order_entry: tx_orders,
    });

    let app = Router::new()
        .route("/ws", get(ws_handler))
        .layer(CorsLayer::permissive())
        .with_state(app_state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    info!("Market Server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<Arc<AppState>>) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();

    let mut rx_market_data = state.tx_market_data.subscribe();
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg_bytes) = rx_market_data.recv().await {
            if sender
                .send(Message::Binary(msg_bytes.into()))
                .await
                .is_err()
            {
                break;
            }
        }
    });

    let tx_order_entry = state.tx_order_entry.clone();
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if let Message::Text(text) = msg {
                match serde_json::from_str::<IncomingMessage>(&text) {
                    Ok(action) => {
                        if tx_order_entry.send(action).await.is_err() {
                            break;
                        }
                    }
                    Err(e) => warn!("Failed to parse user order: {}", e),
                }
            }
        }
    });

    tokio::select! {
        _ = (&mut send_task) => recv_task.abort(),
        _ = (&mut recv_task) => send_task.abort(),
    };
}

pub fn load_config(path: &str) -> Result<Goods> {
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let config: Goods = ron::from_str(&contents)?;

    info!("Loaded {} goods from config", config.goods.len());
    Ok(config)
}
