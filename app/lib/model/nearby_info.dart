import 'package:localsend_isolates/model/device.dart';

/// What two devices tell each other over Bluetooth.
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

  Map<String, Object?> toJson() => {
    'fingerprint': fingerprint,
    'alias': alias,
    'model': deviceModel,
    'type': deviceType.name,
    'port': port,
    'https': https,
    'canHost': canHost,
    'ips': ips,
  };

  /// Returns `null` for data that is not usable.
  static NearbyInfo? tryFromJson(Map<String, Object?> json) {
    if (json case {
      'fingerprint': final String fingerprint,
      'alias': final String alias,
      'port': final int port,
      'https': final bool https,
      'canHost': final bool canHost,
    } when fingerprint.isNotEmpty) {
      return NearbyInfo(
        fingerprint: fingerprint,
        alias: alias,
        deviceModel: json['model'] is String ? json['model'] as String : null,
        deviceType: DeviceType.values.asNameMap()[json['type']] ?? DeviceType.desktop,
        port: port,
        https: https,
        canHost: canHost,
        ips: stringList(json['ips']),
      );
    }
    return null;
  }

  static List<String> stringList(Object? value) => value is List ? value.whereType<String>().toList() : const [];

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
