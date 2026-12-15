import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:localsend_app/config/theme.dart';
import 'package:localsend_app/gen/strings.g.dart';
import 'package:localsend_app/provider/my_devices/my_devices_provider.dart';
import 'package:localsend_isolates/rust/api/cancel.dart';
import 'package:localsend_isolates/rust/api/my_devices.dart';
import 'package:localsend_isolates/util/rust.dart';
import 'package:pretty_qr_code/pretty_qr_code.dart';
import 'package:refena_flutter/refena_flutter.dart';
import 'package:routerino/routerino.dart';

/// Shows a code for another device, then asks to confirm the device which used it.
class MyDevicesInviteDialog extends StatefulWidget {
  const MyDevicesInviteDialog();

  @override
  State<MyDevicesInviteDialog> createState() => _MyDevicesInviteDialogState();
}

class _MyDevicesInviteDialogState extends State<MyDevicesInviteDialog> with Refena {
  final _cancelToken = createCancellationToken();
  String? _code;
  String? _error;
  RsJoinRequest? _request;
  bool _answered = false;

  @override
  void initState() {
    super.initState();
    ensureRef((ref) async {
      try {
        final service = ref.notifier(myDevicesProvider);
        final invite = await createMyDevicesInvite(
          server: ref.read(myDevicesProvider).config.server,
          id: service.ownId,
          name: service.ownName,
        );
        if (!mounted) {
          return;
        }
        setState(() => _code = invite.code());
        final request = await invite.wait(cancelToken: _cancelToken);
        if (mounted) {
          setState(() => _request = request);
        } else {
          await request.decline();
        }
      } catch (e) {
        if (mounted) {
          setState(() => _error = e.humanErrorMessage);
        }
      }
    });
  }

  @override
  void dispose() {
    // Invalidates the code.
    _cancelToken.cancel();
    final request = _request;
    if (request != null && !_answered) {
      unawaited(request.decline());
    }
    super.dispose();
  }

  Future<void> _accept(RsJoinRequest request) async {
    setState(() {
      _answered = true;
      _error = null;
    });
    try {
      final peer = await request.accept();
      await ref.notifier(myDevicesProvider).addDevice(peer);
      if (mounted) {
        context.pop();
      }
    } catch (e) {
      if (mounted) {
        setState(() {
          _answered = false;
          _error = e.humanErrorMessage;
        });
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final request = _request;
    final code = _code;

    return AlertDialog(
      title: Text(t.myDevicesTab.addDevice),
      scrollable: true,
      content: SizedBox(
        width: 300,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (_error != null)
              Text(_error!, style: TextStyle(color: Theme.of(context).colorScheme.warning))
            else if (request != null)
              Text(t.myDevicesTab.confirmAdd(name: request.name()))
            else if (code == null)
              const CircularProgressIndicator()
            else ...[
              Text(t.myDevicesTab.showCodeHint),
              const SizedBox(height: 15),
              Container(
                width: 260,
                height: 260,
                padding: const EdgeInsets.all(10),
                color: Colors.white,
                child: PrettyQrView.data(
                  data: code,
                  decoration: const PrettyQrDecoration(shape: PrettyQrSmoothSymbol(roundFactor: 0, color: Colors.black)),
                ),
              ),
              const SizedBox(height: 10),
              TextButton.icon(
                onPressed: () async {
                  await Clipboard.setData(ClipboardData(text: code));
                },
                icon: const Icon(Icons.copy),
                label: Text(t.general.copy),
              ),
            ],
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => context.pop(),
          child: Text(request != null ? t.general.decline : t.general.cancel),
        ),
        if (request != null && !_answered)
          FilledButton(
            onPressed: () async => _accept(request),
            child: Text(t.general.add),
          ),
      ],
    );
  }
}
