import 'dart:async';

import 'package:flutter/material.dart';
import 'package:localsend_app/gen/strings.g.dart';
import 'package:localsend_app/model/nearby_info.dart';
import 'package:localsend_app/provider/device_info_provider.dart';
import 'package:localsend_app/provider/favorites_provider.dart';
import 'package:localsend_app/provider/local_ip_provider.dart';
import 'package:localsend_app/provider/my_devices/my_devices_provider.dart';
import 'package:localsend_app/provider/network/nearby_connection_provider.dart';
import 'package:localsend_app/provider/network/nearby_devices_provider.dart';
import 'package:localsend_app/provider/network/scan_facade.dart';
import 'package:localsend_app/provider/network/send_provider.dart';
import 'package:localsend_app/provider/network/server/server_provider.dart';
import 'package:localsend_app/provider/security_provider.dart';
import 'package:localsend_app/provider/settings_provider.dart';
import 'package:localsend_app/util/my_devices_lan.dart';
import 'package:localsend_app/util/native/platform_check.dart';
import 'package:localsend_app/util/native/tray_helper.dart';
import 'package:localsend_isolates/isolate.dart';
import 'package:localsend_isolates/model/device.dart';
import 'package:localsend_isolates/model/session_status.dart';
import 'package:refena_flutter/refena_flutter.dart';
import 'package:routerino/routerino.dart';

final nearbyEnvironmentProvider = Provider<NearbyEnvironment>((ref) => _AppNearbyEnvironment(ref));

/// What connecting to a nearby device needs from the rest of the app.
abstract class NearbyEnvironment {
  Future<NearbyInfo> self();

  Future<List<String>> localIps();

  /// Tries once to reach [peer] on one of [ips].
  Future<Device?> probe(NearbyInfo peer, List<String> ips);

  /// The device a successful [probe] found.
  Device? reached(String fingerprint);

  /// Asks the user whether [peer] may connect.
  Future<bool> confirm(NearbyInfo peer);

  bool transferActive(String fingerprint);

  /// A hotspot was removed or left.
  Future<void> networkChanged();
}

class _AppNearbyEnvironment extends NearbyEnvironment {
  final Ref _ref;

  /// The devices reached by [probe], by fingerprint.
  final Map<String, Device> _reached = {};
  bool _confirming = false;

  _AppNearbyEnvironment(this._ref);

  @override
  Future<NearbyInfo> self() async {
    final settings = _ref.read(settingsProvider);
    final server = _ref.read(serverProvider);
    final info = _ref.read(deviceInfoProvider);
    return NearbyInfo(
      fingerprint: _ref.read(securityProvider).certificateHash,
      alias: server?.alias ?? settings.alias,
      deviceModel: info.deviceModel,
      deviceType: info.deviceType,
      port: server?.port ?? settings.port,
      https: server?.https ?? settings.https,
      // Filled in by the Rust code.
      canHost: false,
      ips: await localIps(),
    );
  }

  @override
  Future<List<String>> localIps() async {
    await _ref.redux(localIpProvider).dispatchAsync(FetchLocalIpAction());
    return _ref.read(localIpProvider).localIps;
  }

  @override
  Future<Device?> probe(NearbyInfo peer, List<String> ips) async {
    _reached.remove(peer.fingerprint);
    if (ips.isEmpty) {
      return null;
    }
    // An entry of an earlier network must not count.
    _ref.redux(nearbyDevicesProvider).dispatch(RemoveFoundDeviceAction(peer.fingerprint));
    await _ref
        .redux(parentIsolateProvider)
        .dispatchTakeResult(
          IsolateDiscoveryStagedScanAction(
            favorites: [for (final ip in ips) (ip, peer.port)],
            networkInterfaces: const [],
            port: peer.port,
            https: peer.https,
            grace: Duration.zero,
          ),
        )
        .drain<void>();
    // The found device arrives on another stream; poll briefly until it registers.
    for (var i = 0; i < 20; i++) {
      final device = _ref.read(nearbyDevicesProvider).devices[peer.fingerprint];
      if (device != null && isProbedDevice(device, peerHttps: peer.https, ips: ips)) {
        return _reached[peer.fingerprint] = device;
      }
      await Future.delayed(const Duration(milliseconds: 50));
    }
    return null;
  }

  @override
  Device? reached(String fingerprint) => _reached[fingerprint];

  bool _isTrustedPeer(String fingerprint) {
    final settings = _ref.read(settingsProvider);
    // Quick save alone must not skip the dialog: it accepts files from anyone on the
    // local network, but here a stranger in Bluetooth range would control our Wi-Fi.
    if (settings.quickSaveFromFavorites && _ref.read(favoritesProvider).any((e) => e.fingerprint == fingerprint)) {
      return true;
    }
    return _ref.read(myDevicesProvider).devices.any((d) => d.id == fingerprint && d.autoAccept);
  }

  @override
  Future<bool> confirm(NearbyInfo peer) async {
    if (_isTrustedPeer(peer.fingerprint)) {
      return true;
    }
    if (_confirming) {
      return false;
    }
    _confirming = true;
    try {
      if (checkPlatformIsDesktop()) {
        await showFromTray();
      }
      final context = Routerino.context;
      if (!context.mounted) {
        return false;
      }
      final accepted = await showDialog<bool>(
        context: context,
        barrierDismissible: false,
        builder: (_) => _NearbyConfirmDialog(peer: peer),
      );
      return accepted ?? false;
    } finally {
      _confirming = false;
    }
  }

  @override
  bool transferActive(String fingerprint) {
    // A failed transfer can still be retried.
    bool active(SessionStatus status) =>
        status == SessionStatus.waiting || status == SessionStatus.sending || status == SessionStatus.finishedWithErrors;

    final receiving = _ref.read(serverProvider)?.session;
    return _ref.read(sendProvider).values.any((s) => s.target.fingerprint == fingerprint && active(s.status)) ||
        (receiving != null && receiving.sender.fingerprint == fingerprint && active(receiving.status));
  }

  @override
  Future<void> networkChanged() async {
    _reached.clear();
    _ref.redux(nearbyDevicesProvider).dispatch(ClearFoundDevicesAction());
    await localIps();
    // Not awaited, the next connection must not wait for the scan.
    unawaited(_ref.global.dispatchAsync(StartSmartScan()));
  }
}

class _NearbyConfirmDialog extends StatefulWidget {
  final NearbyInfo peer;

  const _NearbyConfirmDialog({required this.peer});

  @override
  State<_NearbyConfirmDialog> createState() => _NearbyConfirmDialogState();
}

class _NearbyConfirmDialogState extends State<_NearbyConfirmDialog> {
  bool _closed = false;
  bool _sawRequesting = false;

  void _close(bool result) {
    if (!_closed) {
      _closed = true;
      final route = ModalRoute.of(context);
      if (route != null && route.isActive) {
        Navigator.of(context).pop(result);
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final connection = context.watch(nearbyConnectionProvider.select((s) => s.connection));
    final matchesRequesting = connection != null && connection.fingerprint == widget.peer.fingerprint && connection.phase == NearbyPhase.requesting;
    if (matchesRequesting) {
      _sawRequesting = true;
    } else if (_sawRequesting || connection != null) {
      WidgetsBinding.instance.addPostFrameCallback((_) => mounted ? _close(false) : null);
      return const SizedBox.shrink();
    }

    return AlertDialog(
      title: Text(t.nearbyConnection.requestTitle(name: widget.peer.alias)),
      content: Text(t.nearbyConnection.requestContent),
      actions: [
        TextButton(onPressed: () => _close(false), child: Text(t.general.decline)),
        FilledButton(onPressed: () => _close(true), child: Text(t.general.accept)),
      ],
    );
  }
}
