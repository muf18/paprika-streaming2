import 'dart:math';
import 'package:flutter/material.dart';
import '../proto/stream.pb.dart' as pb;

class PriceChart extends StatefulWidget {
  final Stream<pb.PriceUpdate> stream;
  const PriceChart({super.key, required this.stream});
  @override State<PriceChart> createState() => _PriceChartState();
}

class _PriceChartState extends State<PriceChart> {
  final List<pb.PriceUpdate> _buf = [];
  double _scaleX = 1.0, _offsetX = 0.0;

  @override void initState() {
    super.initState();
    widget.stream.listen((u) {
      if (!mounted) return;
      setState(() {
        _buf.add(u);
        if (_buf.length > 5000) _buf.removeRange(0, _buf.length-5000);
      });
    });
  }

  @override Widget build(BuildContext ctx) {
    return GestureDetector(
      onScaleUpdate: (d) => setState(() { _scaleX = (_scaleX * d.scale).clamp(0.2, 10.0); _offsetX += d.focalPointDelta.dx; }),
      onDoubleTap: () => setState(() { _scaleX = 1; _offsetX = 0; }),
      child: CustomPaint(painter: _ChartPainter(_buf, _scaleX, _offsetX), willChange: true),
    );
  }
}

class _ChartPainter extends CustomPainter {
  final List<pb.PriceUpdate> data;
  final double sx, ox;
  _ChartPainter(this.data, this.sx, this.ox);

  @override void paint(Canvas c, Size s) {
    if (data.isEmpty) return;
    final p = Paint()..strokeWidth = 1.0..style = PaintingStyle.stroke;
    final vwap = Paint()..strokeWidth = 1.5..style = PaintingStyle.stroke;
    final volp = Paint()..style = PaintingStyle.fill;

    final view = data;
    final n = view.length;
    final w = s.width;
    final step = max(1.0, (w / n) / sx);
    double x = ox % w;

    // Find price range
    double minP = double.infinity, maxP = -double.infinity;
    for (final u in view) {
      final pr = double.tryParse(u.price) ?? 0.0;
      if (pr>maxP) maxP=pr; if (pr<minP) minP=pr;
    }
    final scaleY = s.height * 0.7 / max(0.0000001, (maxP-minP));

    // Price line & VWAP
    double prevX = x, prevY = s.height - ((double.parse(view.first.price)-minP)*scaleY) - s.height*0.3;
    double prevVX = x, prevVY = s.height - ((double.parse(view.first.vwap.isEmpty?view.first.price:view.first.vwap)-minP)*scaleY) - s.height*0.3;
    for (final u in view) {
      final py = s.height - ((double.parse(u.price)-minP)*scaleY) - s.height*0.3;
      final vy = s.height - ((double.parse(u.vwap.isEmpty?u.price:u.vwap)-minP)*scaleY) - s.height*0.3;
      c.drawLine(Offset(prevX, prevY), Offset(x, py), p); prevX=x; prevY=py;
      c.drawLine(Offset(prevVX, prevVY), Offset(x, vy), vwap); prevVX=x; prevVY=vy;
      x += step;
    }

    // Volume histogram (bottom)
    final baseY = s.height - 10;
    x = ox % w;
    for (final u in view) {
      final v = double.tryParse(u.cumVolume.isEmpty? "0": u.cumVolume) ?? 0;
      final h = min(100.0, log(1+v)*10);
      c.drawRect(Rect.fromLTWH(x, baseY-h, step*0.6, h), volp);
      x += step;
    }
  }
  @override bool shouldRepaint(covariant _ChartPainter old) => true;
}
