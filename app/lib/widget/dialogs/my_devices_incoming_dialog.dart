import 'package:flutter/material.dart';
import 'package:localsend_app/gen/strings.g.dart';
import 'package:localsend_app/provider/my_devices/my_devices_provider.dart';
import 'package:localsend_app/provider/my_devices/my_devices_state.dart';
import 'package:localsend_isolates/util/file_size_helper.dart';
import 'package:refena_flutter/refena_flutter.dart';
import 'package:routerino/routerino.dart';

/// Asks whether to accept files from a device without auto-accept.
class MyDevicesIncomingDialog extends StatefulWidget {
  final String sessionId;

  const MyDevicesIncomingDialog({required this.sessionId});

  static void open(String sessionId) {
    // ignore: discarded_futures, use_build_context_synchronously
    showDialog(
      context: Routerino.context,
      barrierDismissible: false,
      builder: (_) => MyDevicesIncomingDialog(sessionId: sessionId),
    );
  }

  @override
  State<MyDevicesIncomingDialog> createState() => _MyDevicesIncomingDialogState();
}

class _MyDevicesIncomingDialogState extends State<MyDevicesIncomingDialog> {
  bool _closed = false;
  bool _answering = false;

  void _close() {
    if (!_closed) {
      _closed = true;
      final route = ModalRoute.of(context);
      if (route != null && route.isActive) {
        Navigator.of(context).removeRoute(route);
      }
    }
  }

  Future<void> _decline() async {
    if (_answering) {
      return;
    }
    setState(() => _answering = true);
    await context.ref.notifier(myDevicesProvider).decline(widget.sessionId);
  }

  Future<void> _accept() async {
    if (_answering) {
      return;
    }
    setState(() => _answering = true);
    await context.ref.notifier(myDevicesProvider).accept(widget.sessionId);
  }

  @override
  Widget build(BuildContext context) {
    final transfer = context.watch(myDevicesProvider.select((s) => s.transfer(widget.sessionId)));

    // Answered, or the sender is gone.
    if (transfer == null || transfer.status != DeviceTransferStatus.waiting) {
      WidgetsBinding.instance.addPostFrameCallback((_) => mounted ? _close() : null);
      return const SizedBox.shrink();
    }

    return PopScope(
      canPop: false,
      child: AlertDialog(
        title: Text(t.myDevicesTab.incoming(name: transfer.peerName)),
        content: SizedBox(
          width: 300,
          child: ListView(
            shrinkWrap: true,
            children: [
              for (final file in transfer.files.values) Text('${file.file.fileName} (${file.file.size.asReadableFileSize})'),
            ],
          ),
        ),
        actions: [
          TextButton(
            onPressed: _answering ? null : _decline,
            child: Text(t.general.decline),
          ),
          FilledButton(
            onPressed: _answering ? null : _accept,
            child: Text(t.general.accept),
          ),
        ],
      ),
    );
  }
}
