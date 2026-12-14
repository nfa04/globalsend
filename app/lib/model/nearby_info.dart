import 'package:localsend_isolates/model/device.dart';

/// What a device in Bluetooth range tells about itself.
class NearbyInfo {
  final String fingerprint;
  final String alias;
  final String? deviceModel;
  final DeviceType deviceType;
  final int port;
  final bool https;

  /// Whether this device can create a hotspot.
  final bool canHost;

  /// The addresses on the networks the device is currently connected to.
  final List<String> ips;

  const NearbyInfo({
    required this.fingerprint,
    required this.alias,
    required this.deviceModel,
    required this.deviceType,
    required this.port,
    required this.https,
    required this.canHost,
    required this.ips,
  });

  /// For the list of devices. There is no address until they are connected.
  Device toDevice() => Device(
    signalingId: null,
    ip: null,
    version: '',
    port: port,
    https: https,
    fingerprint: fingerprint,
    alias: alias,
    deviceModel: deviceModel,
    deviceType: deviceType,
    download: false,
    channels: const [],
  );
}
