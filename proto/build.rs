fn main() {
    prost_build::Config::new()
        .compile_protos(&["proto/stream.proto"], &["proto"])
        .unwrap();
}
