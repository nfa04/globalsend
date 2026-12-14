import 'package:flutter/material.dart';
import 'package:localsend_app/gen/strings.g.dart';
import 'package:localsend_app/provider/my_devices/my_devices_provider.dart';
import 'package:refena_flutter/refena_flutter.dart';
import 'package:routerino/routerino.dart';

/// Edits the servers used by "My devices".
class MyDevicesConfigDialog extends StatefulWidget {
  const MyDevicesConfigDialog();

  @override
  State<MyDevicesConfigDialog> createState() => _MyDevicesConfigDialogState();
}

class _MyDevicesConfigDialogState extends State<MyDevicesConfigDialog> with Refena {
  final _server = TextEditingController();
  final _stunUrl = TextEditingController();
  final _turnUrl = TextEditingController();
  final _turnUsername = TextEditingController();
  final _turnPassword = TextEditingController();

  @override
  void initState() {
    super.initState();
    ensureRef((ref) {
      final config = ref.read(myDevicesProvider).config;
      _server.text = config.server;
      _stunUrl.text = config.stunUrl;
      _turnUrl.text = config.turnUrl;
      _turnUsername.text = config.turnUsername;
      _turnPassword.text = config.turnPassword;
    });
  }

  @override
  void dispose() {
    for (final controller in [_server, _stunUrl, _turnUrl, _turnUsername, _turnPassword]) {
      controller.dispose();
    }
    super.dispose();
  }

  Future<void> _save() async {
    final service = ref.notifier(myDevicesProvider);
    final config = ref
        .read(myDevicesProvider)
        .config
        .copyWith(
          server: _server.text.trim(),
          stunUrl: _stunUrl.text.trim(),
          turnUrl: _turnUrl.text.trim(),
          turnUsername: _turnUsername.text.trim(),
          turnPassword: _turnPassword.text,
        );
    context.pop();
    await service.setConfig(config);
  }

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: Text(t.myDevicesTab.connectionSettings),
      scrollable: true,
      content: SizedBox(
        width: 300,
        child: Column(
          children: [
            TextField(
              controller: _server,
              decoration: InputDecoration(labelText: t.myDevicesTab.server, hintText: 'wss://example.com'),
            ),
            const SizedBox(height: 10),
            TextField(
              controller: _stunUrl,
              decoration: const InputDecoration(labelText: 'STUN', hintText: 'stun:example.com:3478'),
            ),
            const SizedBox(height: 10),
            TextField(
              controller: _turnUrl,
              decoration: InputDecoration(labelText: t.myDevicesTab.turn, hintText: 'turn:example.com:3478'),
            ),
            const SizedBox(height: 10),
            TextField(
              controller: _turnUsername,
              decoration: InputDecoration(labelText: t.myDevicesTab.turnUsername),
            ),
            const SizedBox(height: 10),
            TextField(
              controller: _turnPassword,
              obscureText: true,
              decoration: InputDecoration(labelText: t.myDevicesTab.turnPassword),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(onPressed: () => context.pop(), child: Text(t.general.cancel)),
        FilledButton(onPressed: _save, child: Text(t.general.save)),
      ],
    );
  }
}
