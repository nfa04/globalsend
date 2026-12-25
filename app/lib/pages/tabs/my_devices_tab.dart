import 'package:flutter/material.dart';
import 'package:localsend_app/config/theme.dart';
import 'package:localsend_app/gen/strings.g.dart';
import 'package:localsend_app/model/persistence/my_device.dart';
import 'package:localsend_app/pages/tabs/send_tab.dart';
import 'package:localsend_app/provider/my_devices/my_devices_provider.dart';
import 'package:localsend_app/provider/my_devices/my_devices_state.dart';
import 'package:localsend_app/provider/network/nearby_connection_provider.dart';
import 'package:localsend_app/provider/network/nearby_devices_provider.dart';
import 'package:localsend_app/provider/network/send_provider.dart';
import 'package:localsend_app/provider/selection/selected_sending_files_provider.dart';
import 'package:localsend_app/util/my_devices_lan.dart';
import 'package:localsend_app/util/ui/snackbar.dart';
import 'package:localsend_app/widget/custom_progress_bar.dart';
import 'package:localsend_app/widget/dialogs/add_file_dialog.dart';
import 'package:localsend_app/widget/dialogs/my_devices_config_dialog.dart';
import 'package:localsend_app/widget/dialogs/my_devices_edit_dialog.dart';
import 'package:localsend_app/widget/dialogs/my_devices_invite_dialog.dart';
import 'package:localsend_app/widget/dialogs/my_devices_join_dialog.dart';
import 'package:localsend_app/widget/responsive_list_view.dart';
import 'package:localsend_app/widget/selected_files_card.dart';
import 'package:localsend_isolates/model/device.dart';
import 'package:localsend_isolates/util/file_size_helper.dart';
import 'package:refena_flutter/refena_flutter.dart';

class MyDevicesTab extends StatelessWidget {
  const MyDevicesTab();

  Future<void> _sendTo(BuildContext context, MyDevice device) async {
    final ref = context.ref;
    if (ref.read(selectedSendingFilesProvider).isEmpty) {
      await AddFileDialog.open(context: context, options: pickerOptions);
    }

    final files = ref.read(selectedSendingFilesProvider);
    final activeNearby = ref.read(nearbyConnectionProvider).connection;
    final connectingNearby =
        activeNearby != null &&
        activeNearby.fingerprint == device.id &&
        (activeNearby.phase == NearbyPhase.requesting || activeNearby.phase == NearbyPhase.connecting);
    if (files.isEmpty || ref.read(myDevicesProvider).searching.contains(device.id) || connectingNearby) {
      return;
    }

    final service = ref.notifier(myDevicesProvider);
    final localDevice = await service.findOnLocalNetwork(device.id);
    if (localDevice != null) {
      await ref.notifier(sendProvider).startSession(target: localDevice, files: files, background: false);
      return;
    }

    Device? nearbyDevice;
    NearbyException? nearbyError;
    // Without HTTPS nothing would prove that the files reach the coupled device.
    if (ref.read(nearbyConnectionProvider).peers[device.id]?.https ?? false) {
      try {
        final connected = await ref.notifier(nearbyConnectionProvider).connect(device.id);
        nearbyDevice = connected.https ? connected : null;
      } on NearbyException catch (e) {
        nearbyError = e;
      }
    }

    if (nearbyDevice != null) {
      await ref.notifier(sendProvider).startSession(target: nearbyDevice, files: files, background: false);
    } else if (ref.read(myDevicesProvider).online.contains(device.id)) {
      await service.send(device, files);
    } else if (nearbyError != null) {
      if (context.mounted) {
        context.showSnackBar(nearbyError.localizedMessage);
      }
    } else if (context.mounted) {
      context.showSnackBar(t.myDevicesTab.deviceOffline(name: device.name));
    }
  }

  @override
  Widget build(BuildContext context) {
    final state = context.watch(myDevicesProvider);
    final selectedFiles = context.watch(selectedSendingFilesProvider);
    final nearby = context.watch(nearbyDevicesProvider.select((state) => state.devices));
    final nearbyConnection = context.watch(nearbyConnectionProvider);
    final theme = Theme.of(context);

    return ResponsiveListView(
      padding: const EdgeInsets.symmetric(horizontal: 15, vertical: 40),
      children: [
        Text(t.myDevicesTab.title, style: theme.textTheme.titleLarge, textAlign: TextAlign.center),
        const SizedBox(height: 10),
        Text(
          switch (state) {
            _ when state.config.server.isEmpty => t.myDevicesTab.noServer,
            _ when state.serverConnected => t.general.online,
            _ => state.serverError ?? t.myDevicesTab.connecting,
          },
          textAlign: TextAlign.center,
          style: TextStyle(color: state.serverError != null ? theme.colorScheme.warning : theme.colorScheme.onSurfaceVariant),
        ),
        const SizedBox(height: 20),
        Wrap(
          alignment: WrapAlignment.center,
          spacing: 10,
          runSpacing: 10,
          children: [
            FilledButton.icon(
              onPressed: state.config.server.isEmpty
                  ? null
                  : () async => showDialog(context: context, barrierDismissible: false, builder: (_) => const MyDevicesInviteDialog()),
              icon: const Icon(Icons.qr_code),
              label: Text(t.myDevicesTab.addDevice),
            ),
            OutlinedButton.icon(
              onPressed: () async => showDialog(context: context, barrierDismissible: false, builder: (_) => const MyDevicesJoinDialog()),
              icon: const Icon(Icons.keyboard),
              label: Text(t.myDevicesTab.enterCode),
            ),
            IconButton(
              tooltip: t.myDevicesTab.connectionSettings,
              onPressed: () async => showDialog(context: context, builder: (_) => const MyDevicesConfigDialog()),
              icon: const Icon(Icons.tune),
            ),
          ],
        ),
        const SizedBox(height: 10),
        SwitchListTile(
          title: Text(t.myDevicesTab.useLocalNetwork),
          subtitle: Text(t.myDevicesTab.useLocalNetworkHint),
          value: state.config.useLocalNetwork,
          onChanged: (value) async => context.ref.notifier(myDevicesProvider).setUseLocalNetwork(value),
        ),
        const SizedBox(height: 10),
        if (selectedFiles.isNotEmpty)
          SelectedFilesCard(files: selectedFiles, pickerOptions: pickerOptions, margin: const EdgeInsets.only(bottom: 10)),
        if (state.devices.isEmpty)
          Text(t.myDevicesTab.empty, textAlign: TextAlign.center)
        else
          Text(
            selectedFiles.isEmpty ? t.myDevicesTab.tapToPick : t.myDevicesTab.tapToSend(n: selectedFiles.length),
            textAlign: TextAlign.center,
            style: theme.textTheme.bodySmall,
          ),
        const SizedBox(height: 10),
        for (final device in state.devices)
          _DeviceTile(
            device: device,
            local: state.config.useLocalNetwork && findLocalDevice(nearby, device.id) != null,
            bluetooth: nearbyConnection.peers.containsKey(device.id),
            nearbyPhase: nearbyConnection.connection?.fingerprint == device.id ? nearbyConnection.connection?.phase : null,
            nearbyTransport: nearbyConnection.connection?.fingerprint == device.id ? nearbyConnection.transport : null,
            online: state.online.contains(device.id),
            searching: state.searching.contains(device.id),
            onTap: () async => _sendTo(context, device),
          ),
        if (nearbyConnection.connection != null) ...[
          const SizedBox(height: 10),
          Center(
            child: TextButton.icon(
              onPressed: () async => await context.ref.notifier(nearbyConnectionProvider).disconnect(),
              icon: Icon(nearbyConnection.connection!.phase == NearbyPhase.connected ? Icons.link_off : Icons.cancel),
              label: Text(
                nearbyConnection.connection!.phase == NearbyPhase.connected
                    ? '${t.nearbyConnection.disconnect(name: nearbyConnection.connection!.alias)} (${(nearbyConnection.transport ?? NearbyTransport.hotspot).label})'
                    : '${t.general.cancel} (${nearbyConnection.connection!.alias})',
              ),
            ),
          ),
        ],
        if (state.transfers.isNotEmpty) const SizedBox(height: 20),
        for (final transfer in state.transfers) _TransferCard(transfer: transfer),
      ],
    );
  }
}

class _DeviceTile extends StatelessWidget {
  final MyDevice device;

  /// Discovered on the local network.
  final bool local;

  /// In Bluetooth range for nearby hotspot activation.
  final bool bluetooth;

  final NearbyPhase? nearbyPhase;
  final NearbyTransport? nearbyTransport;

  /// Connected to the server.
  final bool online;

  final bool searching;
  final VoidCallback onTap;

  const _DeviceTile({
    required this.device,
    required this.local,
    required this.bluetooth,
    required this.nearbyPhase,
    required this.nearbyTransport,
    required this.online,
    required this.searching,
    required this.onTap,
  });

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Card(
      child: ListTile(
        leading: Icon(Icons.devices, color: local || bluetooth || online ? theme.colorScheme.primary : theme.disabledColor),
        title: Text(device.name),
        subtitle: Text(switch (null) {
          _ when searching => t.myDevicesTab.connecting,
          _ when nearbyPhase == NearbyPhase.requesting => t.nearbyConnection.waiting,
          _ when nearbyPhase == NearbyPhase.connecting => t.nearbyConnection.connecting,
          _ when nearbyPhase == NearbyPhase.connected => (nearbyTransport ?? NearbyTransport.hotspot).label,
          _ when local => t.myDevicesTab.localNetwork,
          _ when bluetooth => 'Bluetooth',
          _ when online => t.general.online,
          _ => t.general.offline,
        }),
        // An offline device is still looked for on the local network.
        onTap: onTap,
        trailing: IconButton(
          tooltip: t.general.edit,
          onPressed: () async => showDialog(
            context: context,
            builder: (_) => MyDevicesEditDialog(device: device),
          ),
          icon: const Icon(Icons.more_vert),
        ),
      ),
    );
  }
}

class _TransferCard extends StatelessWidget {
  final DeviceTransfer transfer;

  const _TransferCard({required this.transfer});

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final total = transfer.totalBytes;
    final failed = transfer.failedCount;
    final status = switch (transfer.status) {
      DeviceTransferStatus.waiting => t.myDevicesTab.status.waiting,
      DeviceTransferStatus.transferring => '${transfer.transferredBytes.asReadableFileSize} / ${total.asReadableFileSize}',
      DeviceTransferStatus.finished => failed == 0 ? t.general.finished : t.myDevicesTab.status.finishedWithErrors(n: failed),
      DeviceTransferStatus.declined => t.myDevicesTab.status.declined,
      DeviceTransferStatus.cancelled => t.myDevicesTab.status.cancelled,
      DeviceTransferStatus.failed => transfer.error ?? t.general.error,
    };
    final names = transfer.files.values.map((f) => f.file.fileName).join(', ');

    return Card(
      child: ListTile(
        leading: Icon(transfer.incoming ? Icons.download : Icons.upload),
        title: Text(transfer.peerName),
        subtitle: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(names, maxLines: 2, overflow: TextOverflow.ellipsis),
            if (transfer.status == DeviceTransferStatus.transferring)
              Padding(
                padding: const EdgeInsets.symmetric(vertical: 5),
                child: CustomProgressBar(progress: total == 0 ? 0 : transfer.transferredBytes / total),
              ),
            Text(
              status,
              style: TextStyle(color: transfer.status == DeviceTransferStatus.failed || failed > 0 ? theme.colorScheme.warning : null),
            ),
          ],
        ),
        trailing: IconButton(
          tooltip: transfer.status.isActive ? t.general.cancel : t.general.close,
          onPressed: () async {
            final service = context.ref.notifier(myDevicesProvider);
            if (transfer.status.isActive) {
              await service.cancel(transfer.sessionId);
            } else {
              service.dismiss(transfer.sessionId);
            }
          },
          icon: Icon(transfer.status.isActive ? Icons.cancel : Icons.close),
        ),
      ),
    );
  }
}
