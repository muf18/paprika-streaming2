import 'dart:async';
import 'dart:typed_data';
import 'package:web_socket_channel/web_socket_channel.dart';
import '../proto/stream.pb.dart' as pb;

class StreamClient {
  final Uri uri;
  WebSocketChannel? _ch;
  final _updates = StreamController<pb.PriceUpdate>.broadcast();

  Stream<pb.PriceUpdate> get updates => _updates.stream;

  Future<void> connect() async {
    _ch = WebSocketChannel.connect(uri);
    _ch!.stream.listen((event) {
      if (event is Uint8List) {
        try {
          final msg = pb.PriceUpdate.fromBuffer(event);
          _updates.add(msg);
        } catch (_) {
          // ignore non-PriceUpdate frames (Ack heartbeats etc.)
        }
      }
    }, onDone: _reconnect, onError: (_) => _reconnect());
  }

  void subscribe(List<String> symbols, List<String> tfs, {bool includeCandles=false}) {
    if (_ch == null) return;
    final s = pb.Subscribe()
      ..symbols.addAll(symbols)
      ..timeframes.addAll(tfs)
      ..includeCandles = includeCandles;
    final data = s.writeToBuffer();
    _ch!.sink.add(data);
  }

  void _reconnect() async {
    await Future.delayed(const Duration(milliseconds: 1100));
    await connect();
  }

  Future<void> close() async { await _ch?.sink.close(); await _updates.close(); }
}
