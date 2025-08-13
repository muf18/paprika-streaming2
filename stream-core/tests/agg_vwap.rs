use stream_core::{Aggregator, Timeframe};
use stream_core::adapter::RawTick;
use time::OffsetDateTime;

#[test]
fn vwap_and_cum_volume_are_deterministic() {
    let agg = Aggregator::new();
    let t0 = OffsetDateTime::from_unix_timestamp(1_700_000_000).unwrap();
    let sym = "BTC/USD".to_string();

    let mk = |p:&str,s:&str,dt:i64| RawTick{
        symbol: sym.clone(), venue: "X",
        price: p.into(), size: s.into(), side: "buy".into(),
        ts: t0 + time::Duration::seconds(dt),
    };

    let ticks = vec![
        mk("100.00","1.0",0),
        mk("101.00","3.0",10),
        mk("099.00","1.0",20),
    ];
    let tf = [Timeframe::M1];
    let mut last = None;
    for t in ticks {
        let out = agg.ingest(t, &tf);
        last = out.into_iter().last();
    }
    let pu = last.expect("last update");
    assert!(pu.vwap.starts_with("100.80000000"));
    assert!(pu.cum_volume.starts_with("5.00000000"));
}
