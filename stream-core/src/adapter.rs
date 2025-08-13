use futures::{Stream, StreamExt};
use serde::Deserialize;
use time::OffsetDateTime;

#[derive(Debug, Clone)]
pub struct RawTick {
    pub symbol: String,       // normalized BASE/QUOTE
    pub venue: &'static str,  // adapter name
    pub price: String,        // string decimal
    pub size: String,         // string decimal
    pub side: String,         // "buy"/"sell"
    pub ts: OffsetDateTime,   // arrival time
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VenueHealth { Healthy, Stale }

#[async_trait::async_trait]
pub trait ExchangeAdapter: Send + Sync {
    fn venue_name(&self) -> &'static str;
    /// Connect & subscribe to a set of normalized symbols (e.g., ["BTC/USD"]).
    async fn stream_trades(&self, symbols: Vec<String>) -> anyhow::Result<
        Box<dyn Stream<Item=RawTick> + Send + Unpin>
    >;
    /// Health signal for exclusion on staleness.
    fn health(&self) -> VenueHealth { VenueHealth::Healthy }
}

// --- Sample adapters (Coinbase, Kraken) ---
pub mod coinbase {
    use super::*;
    use futures::StreamExt;
    use tokio_tungstenite::connect_async;
    use tungstenite::Message;
    use serde_json::json;

    pub struct Coinbase;
    #[async_trait::async_trait]
    impl ExchangeAdapter for Coinbase {
        fn venue_name(&self) -> &'static str { "Coinbase Exchange" }
        async fn stream_trades(&self, symbols: Vec<String>) -> anyhow::Result<
            Box<dyn Stream<Item=RawTick> + Send + Unpin>
        > {
            let url = url::Url::parse("wss://ws-feed.exchange.coinbase.com")?;
            let (ws, _) = connect_async(url).await?;
            let (mut write, read) = ws.split();

            // Map "BTC/USD" -> "BTC-USD" for Coinbase
            let channels: Vec<_> = symbols.iter().map(|s| s.replace('/', "-")).collect();
            let sub = json!({
              "type": "subscribe",
              "channels": [{"name":"matches","product_ids": channels}],
            });
            write.send(Message::Text(sub.to_string())).await?;

            let stream = read.filter_map(|msg| async move {
                let msg = msg.ok()?;
                let txt = match msg {
                    Message::Text(t) => t,
                    Message::Binary(b) => String::from_utf8(b).ok()?,
                    _ => return None,
                };
                #[derive(Deserialize)]
                struct M { #[serde(rename="type")] t: String, product_id: Option<String>,
                           price: Option<String>, size: Option<String>, side: Option<String>, time: Option<String> }
                let m: M = serde_json::from_str(&txt).ok()?;
                if m.t != "match" { return None; }
                let sym = m.product_id?;
                let symbol = sym.replace('-', "/");
                let ts = m.time.and_then(|s| time::OffsetDateTime::parse(&s, &time::format_description::well_known::Rfc3339).ok())?;
                Some(RawTick{
                    symbol, venue: "Coinbase Exchange",
                    price: m.price?, size: m.size?, side: m.side.unwrap_or_else(|| "buy".into()),
                    ts,
                })
            });
            Ok(Box::new(stream))
        }
    }
}

pub mod kraken {
    use super::*;
    use futures::StreamExt;
    use tokio_tungstenite::connect_async;
    use tungstenite::Message;
    use serde_json::Value;

    pub struct Kraken;
    #[async_trait::async_trait]
    impl ExchangeAdapter for Kraken {
        fn venue_name(&self) -> &'static str { "Kraken" }
        async fn stream_trades(&self, symbols: Vec<String>) -> anyhow::Result<
            Box<dyn Stream<Item=RawTick> + Send + Unpin>
        > {
            let url = url::Url::parse("wss://ws.kraken.com")?;
            let (ws, _) = connect_async(url).await?;
            let (mut write, read) = ws.split();

            // Kraken expects "XBT/USD" etc. Map a few common pairs.
            fn map(s: &str) -> String {
                if s.to_uppercase() == "BTC/USD" { "XBT/USD".into() } else { s.into() }
            }
            let pairs: Vec<_> = symbols.iter().map(|s| map(s)).collect();
            let sub = serde_json::json!({"event":"subscribe","pair":pairs,"subscription":{"name":"trade"}});
            write.send(Message::Text(sub.to_string())).await?;

            let stream = read.filter_map(|msg| async move {
                let msg = msg.ok()?;
                let txt = match msg {
                    Message::Text(t) => t,
                    Message::Binary(b) => String::from_utf8(b).ok()?,
                    _ => return None,
                };
                let v: Value = serde_json::from_str(&txt).ok()?;
                // Trade frames are arrays: [channelID, [ ["price","size","side","..."], ...], "trade", "pair" ]
                if !v.is_array() { return None; }
                let arr = v.as_array()?;
                if arr.len() < 4 { return None; }
                if arr[2] != "trade" { return None; }
                let pair = arr[3].as_str()?.to_string().replace("XBT","BTC");
                let trades = arr[1].as_array()?;
                let last = trades.last()?.as_array()?;
                let price = last.get(0)?.as_str()?.to_string();
                let size  = last.get(1)?.as_str()?.to_string();
                let side_c  = last.get(3).and_then(|s| s.as_str()).unwrap_or("b").chars().next().unwrap_or('b');
                let side = if side_c=='b' { "buy" } else { "sell" }.to_string();
                let ts = time::OffsetDateTime::now_utc();
                Some(RawTick{ symbol: pair.replace('-','/'), venue: "Kraken", price, size, side, ts })
            });
            Ok(Box::new(stream))
        }
    }
}
