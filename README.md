# Paprika Streaming (Rust + Flutter)

## Build (Server)
```bash
cargo build -p stream-server --release
./target/release/stream-server
```

## Build (Flutter client)
Generate Dart protobufs (requires `protoc` and the Dart plugin):
```bash
# from repo root
protoc --dart_out=paprika_client/lib proto/proto/stream.proto
cd paprika_client
flutter pub get
flutter run -d linux   # or macos/ios/android
```

## WebSocket endpoint
`ws://localhost:8080/ws`

## CSV toggle
```bash
curl -XPOST http://localhost:8080/csv/on
curl -XPOST http://localhost:8080/csv/off
```
