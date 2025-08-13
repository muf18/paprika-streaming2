use bytes::BytesMut;
use prost::Message;

#[test]
fn pipeline_budget_smoke() {
    // Encode/decode within a small budget as a sanity check.
    let start = std::time::Instant::now();
    let msg = proto::paprika::stream::Ack{ status:"ok".into(), message:"test".into() };
    let mut buf = BytesMut::with_capacity(64);
    msg.encode(&mut buf).unwrap();
    assert!(start.elapsed().as_millis() < 60);
}
