import 'package:dart_mappable/dart_mappable.dart';

part 'my_device.mapper.dart';

/// A coupled device.
@MappableClass()
class MyDevice with MyDeviceMappable {
  final String id;
  final String name;

  /// The secret shared with this device.
  final String key;

  /// Whether files from this device are saved without asking.
  final bool autoAccept;

  const MyDevice({
    required this.id,
    required this.name,
    required this.key,
    this.autoAccept = true,
  });

  static const fromJson = MyDeviceMapper.fromJson;

  /// Custom toString() to keep the key out of logs.
  @override
  String toString() => 'MyDevice(id: $id, name: $name, autoAccept: $autoAccept)';
}

/// How "My devices" reach each other.
@MappableClass()
class MyDevicesConfig with MyDevicesConfigMappable {
  /// Rendezvous server, e.g. `wss://example.com`. Empty disables "My devices".
  final String server;

  final String stunUrl;

  /// Optional relay for networks which do not allow direct connections.
  final String turnUrl;
  final String turnUsername;
  final String turnPassword;

  /// Whether a device on the same network is sent to directly instead of over WebRTC.
  final bool useLocalNetwork;

  const MyDevicesConfig({
    this.server = '',
    this.stunUrl = 'stun:stun.localsend.org:3478',
    this.turnUrl = '',
    this.turnUsername = '',
    this.turnPassword = '',
    this.useLocalNetwork = true,
  });

  static const fromJson = MyDevicesConfigMapper.fromJson;

  @override
  String toString() => 'MyDevicesConfig(server: $server, stunUrl: $stunUrl, turnUrl: $turnUrl, useLocalNetwork: $useLocalNetwork)';
}
