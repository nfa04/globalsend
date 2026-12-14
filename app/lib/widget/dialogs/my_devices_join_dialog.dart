import 'package:flutter/material.dart';
import 'package:localsend_app/config/theme.dart';
import 'package:localsend_app/gen/strings.g.dart';
import 'package:localsend_app/pages/my_devices_scan_page.dart';
import 'package:localsend_app/provider/my_devices/my_devices_provider.dart';
import 'package:localsend_app/util/native/platform_check.dart';
import 'package:localsend_isolates/rust/api/cancel.dart';
import 'package:localsend_isolates/rust/api/my_devices.dart';
import 'package:localsend_isolates/util/rust.dart';
import 'package:refena_flutter/refena_flutter.dart';
import 'package:routerino/routerino.dart';

/// Uses the code shown by another device.
class MyDevicesJoinDialog extends StatefulWidget {
  const MyDevicesJoinDialog();

  @override
  State<MyDevicesJoinDialog> createState() => _MyDevicesJoinDialogState();
}

class _MyDevicesJoinDialogState extends State<MyDevicesJoinDialog> with Refena {
  final _controller = TextEditingController();
  RsCancellationToken? _cancelToken;
  String? _error;

  @override
  void dispose() {
    _cancelToken?.cancel();
    _controller.dispose();
    super.dispose();
  }

  Future<void> _scan() async {
    final code = await context.push<String, MyDevicesScanPage>(() => const MyDevicesScanPage());
    if (code != null && mounted) {
      _controller.text = code;
      await _join();
    }
  }

  Future<void> _join() async {
    final code = _controller.text.trim();
    if (code.isEmpty || _cancelToken != null) {
      return;
    }

    final service = ref.notifier(myDevicesProvider);
    final config = ref.read(myDevicesProvider).config;
    final cancelToken = createCancellationToken();
    setState(() {
      _cancelToken = cancelToken;
      _error = null;
    });

    try {
      final server = myDevicesServerOf(code: code);
      if (config.server.isNotEmpty && config.server != server) {
        throw t.myDevicesTab.otherServer(server: server);
      }

      final peer = await joinMyDevice(code: code, id: service.ownId, name: service.ownName, cancelToken: cancelToken);
      await service.addDevice(peer);
      if (config.server.isEmpty) {
        await service.setConfig(config.copyWith(server: server));
      }
      if (mounted) {
        context.pop();
      }
    } catch (e) {
      if (mounted) {
        setState(() {
          _cancelToken = null;
          _error = e.humanErrorMessage;
        });
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final waiting = _cancelToken != null;

    return AlertDialog(
      title: Text(t.myDevicesTab.enterCode),
      scrollable: true,
      content: SizedBox(
        width: 300,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (waiting) ...[
              const CircularProgressIndicator(),
              const SizedBox(height: 15),
              Text(t.myDevicesTab.waitingForConfirmation),
            ] else ...[
              TextField(
                controller: _controller,
                autofocus: !checkPlatform([TargetPlatform.android, TargetPlatform.iOS]),
                decoration: InputDecoration(hintText: t.myDevicesTab.codeHint),
                onSubmitted: (_) async => _join(),
              ),
              if (checkPlatform([TargetPlatform.android, TargetPlatform.iOS])) ...[
                const SizedBox(height: 10),
                OutlinedButton.icon(
                  onPressed: _scan,
                  icon: const Icon(Icons.qr_code_scanner),
                  label: Text(t.myDevicesTab.scanCode),
                ),
              ],
              if (_error != null)
                Padding(
                  padding: const EdgeInsets.only(top: 10),
                  child: Text(_error!, style: TextStyle(color: Theme.of(context).colorScheme.warning)),
                ),
            ],
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => context.pop(),
          child: Text(t.general.cancel),
        ),
        if (!waiting)
          FilledButton(
            onPressed: _join,
            child: Text(t.general.add),
          ),
      ],
    );
  }
}
