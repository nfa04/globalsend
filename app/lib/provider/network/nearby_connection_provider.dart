import 'dart:async';
import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:localsend_app/gen/strings.g.dart';
import 'package:localsend_app/model/nearby_info.dart';
import 'package:localsend_app/provider/network/nearby_environment.dart';
import 'package:localsend_app/provider/security_provider.dart';
import 'package:localsend_app/util/native/hotspot/hotspot_driver.dart';
import 'package:localsend_isolates/model/device.dart';
import 'package:localsend_isolates/rust/api/nearby.dart';
import 'package:logging/logging.dart';
import 'package:refena_flutter/refena_flutter.dart';

final _logger = Logger('Nearby');

enum NearbyError {
  /// The other user said no, or did not answer.
  declined,

  /// Connected to someone else.
  busy,

  /// Out of Bluetooth range.
  lost,

  /// Neither device can create a hotspot.
  noHost,
  permissionDenied,
  hotspot,

  /// The hotspot is there, but the devices do not reach each other over it.
  unreachable,
}

class NearbyException implements Exception {
  final NearbyError error;
  final String? detail;

  const NearbyException(this.error, [this.detail]);

  String get localizedMessage {
    final message = switch (error) {
      NearbyError.declined => t.nearbyConnection.errorDeclined,
      NearbyError.busy => t.nearbyConnection.errorBusy,
      NearbyError.lost => t.nearbyConnection.errorLost,
      NearbyError.noHost => t.nearbyConnection.errorNoHost,
      NearbyError.permissionDenied => t.nearbyConnection.errorPermission,
      NearbyError.hotspot => t.nearbyConnection.errorHotspot,
      NearbyError.unreachable => t.nearbyConnection.errorUnreachable,
    };
    return detail == null ? message : '$message\n$detail';
  }

  @override
  String toString() => 'NearbyException($error, $detail)';
}

enum NearbyPhase { requesting, connecting, connected }

/// Which transport is used for the active nearby connection.
enum NearbyTransport {
  hotspot,
  hotspotHost,
  hotspotGuest
  ;

  String get label => switch (this) {
    NearbyTransport.hotspot => t.nearbyConnection.hotspot,
    NearbyTransport.hotspotHost => t.nearbyConnection.hotspotHost,
    NearbyTransport.hotspotGuest => t.nearbyConnection.hotspotGuest,
  };
}

/// The direct connection to one other device.
class NearbyConnection {
  final String fingerprint;
  final String alias;
  final NearbyPhase phase;

  /// The other device asked for it.
  final bool incoming;

  const NearbyConnection({required this.fingerprint, required this.alias, required this.phase, required this.incoming});
}

/// A hotspot the user turned on, for other devices to join by hand.
class NearbyHotspot {
  final String ssid;
  final String password;

  /// Command the user has to run so that the other device can reach this one.
  final String? firewallCommand;

  const NearbyHotspot({required this.ssid, required this.password, this.firewallCommand});
}

class NearbyState {
  /// Devices in Bluetooth range, by fingerprint.
  final Map<String, NearbyInfo> peers;
  final NearbyConnection? connection;
  final NearbyTransport? transport;

  final NearbyHotspot? hotspot;
  final bool creatingHotspot;

  /// Why the last [NearbyConnectionController.createHotspot] did not work.
  final NearbyException? hotspotError;

  /// Whether this device can create one.
  final bool canHost;

  const NearbyState({
    this.peers = const {},
    this.connection,
    this.transport,
    this.hotspot,
    this.creatingHotspot = false,
    this.hotspotError,
    this.canHost = false,
  });
}

final nearbyConnectionProvider = NotifierProvider<NearbyConnectionController, NearbyState>((ref) => NearbyConnectionController());

/// Removes a hotspot which would outlive the app.
Future<void> Function()? hotspotCleanup;

/// Implemented by the native code of the Android app.
const _bluetoothChannel = MethodChannel('globalsend/bluetooth');

/// Devices in Bluetooth range and, without a shared network, direct connections to them through a hotspot.
///
/// The logic is in the Rust code, which the CLI uses as well. This answers its questions.
class NearbyConnectionController extends Notifier<NearbyState> {
  RsNearby? _nearby;
  bool _started = false;

  @override
  NearbyState init() => const NearbyState();

  NearbyEnvironment get _env => ref.read(nearbyEnvironmentProvider);

  Future<void> start() async {
    if (kIsWeb || _started) {
      return;
    }
    _started = true;
    try {
      final security = ref.read(securityProvider);
      final nearby = _nearby = await startNearby(certificate: security.certificate, privateKey: security.privateKey);
      hotspotCleanup = () async {
        await nearby.stopHosting();
        await nearby.disconnect();
      };
      _update(canHost: nearby.canHost());
      nearby.listen().listen((event) async {
        try {
          await _onEvent(nearby, event);
        } catch (e, st) {
          _logger.warning('Handling a nearby event failed', e, st);
        }
      });
      if (Platform.isAndroid) {
        _bluetoothChannel.setMethodCallHandler((call) async => _onBluetooth(nearby, call));
        await _bluetoothChannel.invokeMethod<void>('start');
      }
    } catch (e, st) {
      _started = false;
      _nearby = null;
      _logger.warning('Cannot look for nearby devices', e, st);
    }
  }

  /// Returns the device with an address files can be sent to, connecting to it first if needed.
  Future<Device> connect(String fingerprint) async {
    final nearby = _nearby;
    if (nearby == null) {
      throw const NearbyException(NearbyError.lost);
    }
    switch (await nearby.connect(fingerprint: fingerprint)) {
      case RsNearbyResult_Connected():
        final device = _env.reached(fingerprint);
        if (device == null) {
          throw const NearbyException(NearbyError.unreachable);
        }
        return device;
      case RsNearbyResult_Failed(:final failure):
        throw NearbyException(NearbyError.values.byName(failure.error.name), failure.detail);
    }
  }

  /// Ends the connection and removes or leaves the hotspot.
  Future<void> disconnect() async {
    await _nearby?.disconnect();
  }

  /// Creates a hotspot which stays until [stopHotspot].
  Future<void> createHotspot() async {
    final nearby = _nearby;
    if (nearby == null || state.creatingHotspot || state.hotspot != null) {
      return;
    }
    _update(creatingHotspot: true, hotspotError: () => null);
    try {
      switch (await nearby.host()) {
        case RsNearbyHostResult_Hosting(:final hotspot):
          _update(
            creatingHotspot: false,
            hotspot: () => NearbyHotspot(ssid: hotspot.ssid, password: hotspot.password, firewallCommand: hotspot.firewallCommand),
          );
        case RsNearbyHostResult_Failed(:final failure):
          _update(
            creatingHotspot: false,
            hotspotError: () => NearbyException(NearbyError.values.byName(failure.error.name), failure.detail),
          );
      }
    } catch (e, st) {
      _logger.warning('Failed to create hotspot', e, st);
      _update(
        creatingHotspot: false,
        hotspotError: () => NearbyException(NearbyError.hotspot, e.toString()),
      );
    }
  }

  Future<void> stopHotspot() async {
    _update(hotspot: () => null);
    await _nearby?.stopHosting();
  }

  void _update({
    Map<String, NearbyInfo>? peers,
    NearbyConnection? Function()? connection,
    NearbyTransport? Function()? transport,
    NearbyHotspot? Function()? hotspot,
    bool? creatingHotspot,
    NearbyException? Function()? hotspotError,
    bool? canHost,
  }) {
    state = NearbyState(
      peers: peers ?? state.peers,
      connection: connection == null ? state.connection : connection(),
      transport: transport == null ? state.transport : transport(),
      hotspot: hotspot == null ? state.hotspot : hotspot(),
      creatingHotspot: creatingHotspot ?? state.creatingHotspot,
      hotspotError: hotspotError == null ? state.hotspotError : hotspotError(),
      canHost: canHost ?? state.canHost,
    );
  }

  Future<void> _onEvent(RsNearby nearby, RsNearbyEvent event) async {
    switch (event) {
      case RsNearbyEvent_State(:final peers, :final connection):
        final phase = connection == null ? null : NearbyPhase.values.byName(connection.phase.name);
        _update(
          peers: {for (final peer in peers) peer.fingerprint: _fromRust(peer)},
          connection: () => connection == null
              ? null
              : NearbyConnection(
                  fingerprint: connection.fingerprint,
                  alias: connection.alias,
                  phase: phase!,
                  incoming: connection.incoming,
                ),
          transport: () => switch (phase) {
            null => null,
            NearbyPhase.connected => state.transport ?? NearbyTransport.hotspot,
            _ => state.transport,
          },
        );
      case RsNearbyEvent_Status(:final scanning, :final visible, :final problem):
        _logger.info('Bluetooth: scanning $scanning, visible $visible${problem == null ? '' : ', $problem'}');
      case RsNearbyEvent_Info(:final request):
        try {
          final info = await _env.self();
          nearby.respondInfo(
            request: request,
            info: RsNearbyInfo(
              fingerprint: info.fingerprint,
              alias: info.alias,
              deviceModel: info.deviceModel,
              deviceType: info.deviceType.name,
              port: info.port,
              https: info.https,
              canHost: info.canHost,
              ips: info.ips,
            ),
          );
        } catch (e, st) {
          _logger.warning('Failed to gather self info for nearby', e, st);
          nearby.respondInfo(
            request: request,
            info: const RsNearbyInfo(
              fingerprint: '',
              alias: '',
              deviceType: 'desktop',
              port: 53317,
              https: true,
              canHost: false,
              ips: [],
            ),
          );
        }
      case RsNearbyEvent_LocalIps(:final request):
        try {
          nearby.respondIps(request: request, ips: await _env.localIps());
        } catch (e, st) {
          _logger.warning('Failed to get local IPs for nearby', e, st);
          nearby.respondIps(request: request, ips: const []);
        }
      case RsNearbyEvent_Probe(:final request, :final peer, :final ips):
        try {
          final device = await _env.probe(_fromRust(peer), ips);
          nearby.respondProbe(request: request, ip: device?.ip);
        } catch (e, st) {
          _logger.warning('Failed to probe nearby peer', e, st);
          nearby.respondProbe(request: request, ip: null);
        }
      case RsNearbyEvent_Confirm(:final request, :final peer):
        try {
          nearby.respondBool(request: request, value: await _env.confirm(_fromRust(peer)));
        } catch (e, st) {
          _logger.warning('Failed to confirm nearby peer', e, st);
          nearby.respondBool(request: request, value: false);
        }
      case RsNearbyEvent_TransferActive(:final request, :final fingerprint):
        try {
          nearby.respondBool(request: request, value: _env.transferActive(fingerprint));
        } catch (e, st) {
          _logger.warning('Failed to check active transfer for nearby', e, st);
          nearby.respondBool(request: request, value: false);
        }
      case RsNearbyEvent_NetworkChanged():
        await _env.networkChanged();
      case RsNearbyEvent_HotspotStart(:final request, :final ssid, :final password):
        try {
          final hotspot = await const HotspotDriver().start(ssid: ssid, password: password);
          _update(transport: () => NearbyTransport.hotspotHost);
          nearby.respondHotspot(request: request, ssid: hotspot.ssid, password: hotspot.password);
        } on HotspotException catch (e) {
          nearby.respondHotspot(request: request, ssid: '', password: '', failure: _failure(e));
        } catch (e, st) {
          _logger.warning('Failed to start hotspot', e, st);
          nearby.respondHotspot(
            request: request,
            ssid: '',
            password: '',
            failure: RsNearbyFailure(error: RsNearbyError.hotspot, detail: e.toString()),
          );
        }
      case RsNearbyEvent_HotspotStop(:final request):
        await _hotspot(nearby, request, const HotspotDriver().stop);
      case RsNearbyEvent_HotspotJoin(:final request, :final ssid, :final password):
        try {
          await const HotspotDriver().join(ssid: ssid, password: password);
          _update(transport: () => NearbyTransport.hotspotGuest);
          nearby.respondDone(request: request);
        } on HotspotException catch (e) {
          nearby.respondDone(request: request, failure: _failure(e));
        } catch (e, st) {
          _logger.warning('Failed to join hotspot', e, st);
          nearby.respondDone(
            request: request,
            failure: RsNearbyFailure(error: RsNearbyError.hotspot, detail: e.toString()),
          );
        }
      case RsNearbyEvent_HotspotLeave(:final request):
        await _hotspot(nearby, request, const HotspotDriver().leave);
      case RsNearbyEvent_BluetoothWrite(:final request, :final link, :final data):
        try {
          final sent = await _bluetoothChannel.invokeMethod<bool>('write', {'link': link, 'data': data});
          nearby.respondBool(request: request, value: sent ?? false);
        } catch (e, st) {
          _logger.warning('Bluetooth write failed', e, st);
          nearby.respondBool(request: request, value: false);
        }
      case RsNearbyEvent_BluetoothNotify(:final request, :final data):
        try {
          final sent = await _bluetoothChannel.invokeMethod<bool>('notify', {'data': data});
          nearby.respondBool(request: request, value: sent ?? false);
        } catch (e, st) {
          _logger.warning('Bluetooth notify failed', e, st);
          nearby.respondBool(request: request, value: false);
        }
    }
  }

  Future<void> _hotspot(RsNearby nearby, BigInt request, Future<void> Function() change) async {
    try {
      await change();
      nearby.respondDone(request: request);
    } on HotspotException catch (e) {
      nearby.respondDone(request: request, failure: _failure(e));
    } catch (e, st) {
      _logger.warning('Hotspot operation failed', e, st);
      nearby.respondDone(
        request: request,
        failure: RsNearbyFailure(error: RsNearbyError.hotspot, detail: e.toString()),
      );
    }
  }

  void _onBluetooth(RsNearby nearby, MethodCall call) {
    final arguments = (call.arguments as Map).cast<String, Object?>();
    switch (call.method) {
      case 'centralOpened':
        nearby.bluetoothCentralOpened(link: arguments['link'] as String, maxPacket: arguments['maxPacket'] as int);
      case 'centralReceived':
        nearby.bluetoothCentralReceived(link: arguments['link'] as String, data: arguments['data'] as Uint8List);
      case 'centralClosed':
        nearby.bluetoothCentralClosed(link: arguments['link'] as String);
      case 'peripheralReceived':
        nearby.bluetoothPeripheralReceived(client: arguments['client'] as String, data: arguments['data'] as Uint8List);
      case 'peripheralClosed':
        nearby.bluetoothPeripheralClosed(client: arguments['client'] as String);
    }
  }

  RsNearbyFailure _failure(HotspotException e) => RsNearbyFailure(
    error: e.error == HotspotError.permissionDenied ? RsNearbyError.permissionDenied : RsNearbyError.hotspot,
    detail: e.detail,
  );

  NearbyInfo _fromRust(RsNearbyInfo info) => NearbyInfo(
    fingerprint: info.fingerprint,
    alias: info.alias,
    deviceModel: info.deviceModel,
    deviceType: DeviceType.values.asNameMap()[info.deviceType] ?? DeviceType.desktop,
    port: info.port,
    https: info.https,
    canHost: info.canHost,
    ips: info.ips,
  );
}
