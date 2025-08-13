use crate::fixed::Fp;
use crate::adapter::RawTick;
use dashmap::DashMap;
use std::collections::VecDeque;
use time::{Duration, OffsetDateTime};
use parking_lot::Mutex;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Timeframe { M1, M5, M15, M30, H1, H4, D1, W1 }
impl Timeframe {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "1m" => Some(Self::M1), "5m"=>Some(Self::M5), "15m"=>Some(Self::M15), "30m"=>Some(Self::M30),
            "1h"=>Some(Self::H1), "4h"=>Some(Self::H4), "1d"=>Some(Self::D1), "1w"=>Some(Self::W1),
            _=>None
        }
    }
    pub fn dur(self) -> Duration {
        use Timeframe::*;
        match self { M1=>Duration::minutes(1), M5=>Duration::minutes(5), M15=>Duration::minutes(15),
            M30=>Duration::minutes(30), H1=>Duration::hours(1), H4=>Duration::hours(4), D1=>Duration::days(1),
            W1=>Duration::weeks(1)}
    }
}

/// Single timeframe rolling window over multi-venue ticks.
struct Window {
    tf: Timeframe,
    q: VecDeque<(OffsetDateTime, Fp, Fp)>, // (ts, price, vol)
    sum_pv: Fp,
    sum_v: Fp,
    cum_v: Fp,
}
impl Window {
    fn new(tf: Timeframe) -> Self {
        Self { tf, q: VecDeque::with_capacity(4096), sum_pv: Fp::zero(), sum_v: Fp::zero(), cum_v: Fp::zero() }
    }
    fn push(&mut self, ts: OffsetDateTime, price: Fp, vol: Fp) {
        let pv = price.mul(vol);
        self.q.push_back((ts, price, vol));
        self.sum_pv = self.sum_pv.add(pv);
        self.sum_v = self.sum_v.add(vol);
        self.cum_v = self.cum_v.add(vol);
        self.evict(ts);
    }
    fn evict(&mut self, now: OffsetDateTime) {
        let horizon = now - self.tf.dur();
        while let Some((ts,p,v)) = self.q.front().cloned() {
            if ts < horizon {
                // Remove from sums
                self.sum_pv = self.sum_pv.sub(p.mul(v));
                self.sum_v = self.sum_v.sub(v);
                self.q.pop_front();
                // recompute cum_volume within window
                self.cum_v = self.q.iter().fold(Fp::zero(), |acc,(_,_,vv)| acc.add(*vv));
            } else { break; }
        }
    }
    fn vwap(&self) -> Option<Fp> {
        if self.sum_v.is_zero() { None } else {
            // integer division at fixed scale (sum_pv / sum_v)
            Some(Fp(((self.sum_pv.0 as i128) / (self.sum_v.0 as i128)) as i64))
        }
    }
    fn cum_volume(&self) -> Fp { self.cum_v }
}

/// Per-symbol aggregation across multiple venues, per timeframe
pub struct Aggregator {
    tf_windows: DashMap<(String, Timeframe), Arc<Mutex<Window>>>,
    seq: DashMap<String, i64>,
}
pub type AggHandle = Aggregator;

impl Aggregator {
    pub fn new() -> Self {
        Self { tf_windows: DashMap::new(), seq: DashMap::new() }
    }
    fn get_win(&self, sym: &str, tf: Timeframe) -> Arc<Mutex<Window>> {
        self.tf_windows.entry((sym.to_string(), tf))
            .or_insert_with(|| Arc::new(Mutex::new(Window::new(tf)))).clone()
    }
    pub fn ingest(&self, tick: RawTick, tfs: &[Timeframe]) -> Vec<proto::paprika::stream::PriceUpdate> {
        let now = tick.ts;
        let price = Fp::from_str(&tick.price).unwrap_or(Fp::zero());
        let vol   = Fp::from_str(&tick.size).unwrap_or(Fp::zero());
        let mut out = Vec::with_capacity(tfs.len());

        let seq_val = {
            let mut entry = self.seq.entry(tick.symbol.clone()).or_insert(0);
            *entry += 1;
            *entry
        };

        for tf in tfs {
            let win = self.get_win(&tick.symbol, *tf);
            let (vwap_str, cumv_str);
            {
                let mut w = win.lock();
                w.push(now, price, vol);
                let vwap = w.vwap().unwrap_or(price);
                let cumv = w.cum_volume();
                vwap_str = vwap.to_string();
                cumv_str = cumv.to_string();
            }
            let mut msg = proto::paprika::stream::PriceUpdate::default();
            msg.symbol = tick.symbol.clone();
            msg.venue = tick.venue.to_string();
            msg.sequence_number = seq_val;
            msg.price = price.to_string();
            msg.size = vol.to_string();
            msg.side = tick.side.clone();
            msg.best_bid = "".into();
            msg.best_ask = "".into();
            msg.vwap = vwap_str;
            msg.cum_volume = cumv_str;
            msg.timeframe = match tf {
                Timeframe::M1=>"1m",Timeframe::M5=>"5m",Timeframe::M15=>"15m",Timeframe::M30=>"30m",
                Timeframe::H1=>"1h",Timeframe::H4=>"4h",Timeframe::D1=>"1d",Timeframe::W1=>"1w",
            }.into();
            msg.server_time = now.format(&time::format_description::well_known::Rfc3339).unwrap();
            out.push(msg);
        }
        out
    }
}
