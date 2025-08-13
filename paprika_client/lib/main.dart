import 'package:flutter/material.dart';
import 'lib/net/ws_client.dart';
import 'lib/ui/chart_view.dart';
import 'lib/ui/pair_selector.dart';
import 'proto/stream.pb.dart' as pb;

void main() {
  runApp(const PaprikaApp());
}

class PaprikaApp extends StatefulWidget {
  const PaprikaApp({super.key});
  @override State<PaprikaApp> createState() => _PaprikaAppState();
}

class _PaprikaAppState extends State<PaprikaApp> {
  late final StreamClient client;
  String currentPair = "BTC/USD";
  final Map<String,int> venues = {"BTC/USD": 2};

  @override void initState() {
    super.initState();
    client = StreamClient(uri: Uri.parse("ws://localhost:8080/ws"));
    client.connect().then((_) {
      client.subscribe([currentPair], ["1m","5m","15m","1h"]);
    });
  }

  @override Widget build(BuildContext context) {
    return MaterialApp(
      home: Scaffold(
        appBar: AppBar(
          title: const Text("Paprika Streaming"),
          actions: [
            TextButton(
              onPressed: () async {
                await showDialog(context: context, builder: (_) => PairSelector(
                  pairs: ["BTC/USD","BTC/EUR","BTC/USDT"],
                  venues: venues,
                  onPick: (s) { setState((){ currentPair = s; }); client.subscribe([s], ["1m","5m","15m","1h"]); Navigator.pop(context); },
                ));
              },
              child: const Text("Select Pair", style: TextStyle(color: Colors.white)),
            )
          ],
        ),
        body: PriceChart(stream: client.updates),
      ),
    );
  }
}
