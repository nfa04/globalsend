import 'package:flutter/material.dart';
import 'package:localsend_app/gen/strings.g.dart';
import 'package:localsend_app/model/persistence/my_device.dart';
import 'package:localsend_app/provider/my_devices/my_devices_provider.dart';
import 'package:refena_flutter/refena_flutter.dart';
import 'package:routerino/routerino.dart';

class MyDevicesEditDialog extends StatefulWidget {
  final MyDevice device;

  const MyDevicesEditDialog({required this.device});

  @override
  State<MyDevicesEditDialog> createState() => _MyDevicesEditDialogState();
}

class _MyDevicesEditDialogState extends State<MyDevicesEditDialog> with Refena {
  late final _controller = TextEditingController(text: widget.device.name);
  late bool _autoAccept = widget.device.autoAccept;

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    final name = _controller.text.trim();
    await ref
        .notifier(myDevicesProvider)
        .updateDevice(widget.device.copyWith(name: name.isEmpty ? widget.device.name : name, autoAccept: _autoAccept));
    if (mounted) {
      context.pop();
    }
  }

  Future<void> _remove() async {
    await ref.notifier(myDevicesProvider).removeDevice(widget.device.id);
    if (mounted) {
      context.pop();
    }
  }

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: Text(t.general.edit),
      scrollable: true,
      content: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          TextField(controller: _controller, onSubmitted: (_) async => _save()),
          const SizedBox(height: 10),
          SwitchListTile(
            contentPadding: EdgeInsets.zero,
            title: Text(t.myDevicesTab.autoAccept),
            value: _autoAccept,
            onChanged: (value) => setState(() => _autoAccept = value),
          ),
        ],
      ),
      actions: [
        TextButton(onPressed: _remove, child: Text(t.general.delete)),
        TextButton(onPressed: () => context.pop(), child: Text(t.general.cancel)),
        FilledButton(onPressed: _save, child: Text(t.general.save)),
      ],
    );
  }
}
