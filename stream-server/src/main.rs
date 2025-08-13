use axum::{routing::{get, post}, Router, extract::WebSocketUpgrade, response::IntoResponse};
use futures::{StreamExt};
use tokio::sync::broadcast;
use tracing::{info};
use stream_core::{Aggregator, AggHandle, Timeframe};
use stream_core::adapter::{ExchangeAdapter};
use stream_core::adapter::{coinbase::Coinbase, kraken::Kraken};
use proto::paprika::stream::{Subscribe, Ack, PriceUpdate};
use prost::Message;
use bytes::BytesMut;
use std::{time::Duration};
use parking_lot::Mutex;

#[derive(Clone)]
struct AppState {
    agg: AggHandle,
    tx_updates: broadcast::Sender<PriceUpdate>,
    csv: stream_core::csv::CsvWriter,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let (tx_updates, _) = broadcast::channel(1024);
    let state = AppState {
        agg: Aggregator::new(),
        tx_updates,
        csv: stream_core::csv::CsvWriter::new(std::path::PathBuf::from("./csv"), false),
    };
    let app = Router::new()
        .route("/ws", get(ws_handler))
        .route("/csv/:toggle", post(toggle_csv))
        .with_state(state.clone());
    let addr = std::net::SocketAddr::from(([0,0,0,0], 8080));
    info!("listening {addr}");
    tokio::spawn(feed_loop(state.clone())); // start adapters
    axum::Server::bind(&addr).serve(app.into_make_service()).await?;
    Ok(())
}

async fn toggle_csv(axum::extract::Path(toggle): axum::extract::Path<String>, axum::extract::State(state): axum::extract::State<AppState>) -> String {
    let on = toggle == "on";
    state.csv.set_enabled(on);
    format!("csv={on}")
}

async fn ws_handler(ws: WebSocketUpgrade, axum::extract::State(state): axum::extract::State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(|socket| async move {
        use axum::extract::ws::{Message, WebSocket};
        let (mut ws_tx, mut ws_rx) = socket.split();
        // 10s heartbeat
        let mut hb = tokio::time::interval(Duration::from_secs(10));
        let mut sub_symbols: Vec<String> = vec![];
        let mut sub_tfs: Vec<Timeframe> = vec![Timeframe::M1];
        let mut rx = state.tx_updates.subscribe();

        loop {
            tokio::select! {
                _ = hb.tick() => {
                    let ack = Ack{ status:"ok".into(), message:"hb".into() };
                    let bin = ack.encode_to_vec(); // not length-delimited: one msg per WS frame
                    if ws_tx.send(Message::Binary(bin)).await.is_err() { break; }
                }
                Some(Ok(msg)) = ws_rx.next() => {
                    match msg {
                        Message::Binary(b) => {
                            if let Ok(sub) = Subscribe::decode(&*b) {
                                sub_symbols = sub.symbols.clone();
                                sub_tfs = sub.timeframes.iter().filter_map(|s| Timeframe::from_str(s)).collect();
                                let ack = Ack{ status:"ok".into(), message:"subscribed".into() };
                                let bin = ack.encode_to_vec();
                                let _ = ws_tx.send(Message::Binary(bin)).await;
                            }
                        }
                        Message::Close(_) => break,
                        _ => {}
                    }
                }
                Ok(msg) = rx.recv() => {
                    if sub_symbols.is_empty() || sub_symbols.iter().any(|s| s==&msg.symbol) {
                        let bin = msg.encode_to_vec();
                        if ws_tx.send(axum::extract::ws::Message::Binary(bin)).await.is_err() { break; }
                        let _ = state.csv.write(&msg);
                    }
                }
                else => { break; }
            }
        }
    })
}

// Adapter fan-in -> aggregator -> fanout publisher
async fn feed_loop(state: AppState) {
    let coinbase = Coinbase;
    let kraken = Kraken;
    let tfs = vec![Timeframe::M1, Timeframe::M5, Timeframe::M15, Timeframe::H1];

    // Subscribe BTC/USD for demo
    let sym_list = vec!["BTC/USD".to_string()];
    let s1 = coinbase.stream_trades(sym_list.clone()).await.ok();
    let s2 = kraken.stream_trades(sym_list.clone()).await.ok();

    let mut streams: Vec<Box<dyn futures::Stream<Item=stream_core::adapter::RawTick> + Send + Unpin>> = vec![];
    if let Some(s) = s1 { streams.push(s); }
    if let Some(s) = s2 { streams.push(s); }

    let mut merged = futures::stream::select_all(streams);

    while let Some(tick) = merged.next().await {
        for msg in state.agg.ingest(tick, &tfs) {
            let _ = state.tx_updates.send(msg);
        }
    }
}
