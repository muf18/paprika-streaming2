import 'package:flutter/material.dart';

class PairSelector extends StatelessWidget {
  final List<String> pairs;       // fetched dynamically per exchange
  final Map<String,int> venues;   // symbol -> count of venues
  final void Function(String) onPick;
  const PairSelector({super.key, required this.pairs, required this.venues, required this.onPick});
  @override Widget build(BuildContext context) {
    final ctrl = TextEditingController();
    var filtered = pairs;
    return StatefulBuilder(
      builder: (context, setState) => Dialog(
        child: Column(children: [
          Padding(padding: const EdgeInsets.all(8), child:
            TextField(
              controller: ctrl,
              decoration: const InputDecoration(hintText: 'Search pairs...'),
              onChanged: (q) {
                setState(() {
                  filtered = pairs.where((e)=> e.toLowerCase().contains(q.toLowerCase())).toList();
                });
              },
            ),
          ),
          Expanded(child: ListView.builder(
            itemCount: filtered.length,
            itemBuilder: (ctx,i){
              final s = filtered[i];
              final single = (venues[s] ?? 1) == 1;
              return ListTile(
                title: Row(children:[
                  Text(s),
                  if (single) Padding(
                    padding: const EdgeInsets.only(left:8),
                    child: Chip(label: const Text('Single Source')),
                  ),
                ]),
                onTap: () => onPick(s),
              );
            },
          ))
        ]),
      ),
    );
  }
}
