import 'dart:io';
import 'dart:math';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:localsend_app/model/hotspot_credentials.dart';
import 'package:localsend_app/util/native/hotspot/linux_hotspot_driver.dart';
import 'package:localsend_app/util/native/hotspot/windows_hotspot_driver.dart';

enum HotspotError {
  permissionDenied,

  /// The system or the Wi-Fi adapter cannot do this.
  unsupported,
  failed,
}

class HotspotException implements Exception {
  final HotspotError error;
  final String? detail;

  const HotspotException(this.error, [this.detail]);

  @override
  String toString() => 'HotspotException($error, $detail)';
}

class HostedHotspot {
  final HotspotCredentials credentials;

  /// Command the user has to run so that the other device can reach this one.
  final String? firewallCommand;

  const HostedHotspot(this.credentials, {this.firewallCommand});
}

/// Creates and joins hotspots with the means of the operating system.
abstract class HotspotDriver {
  /// Whether the app can create a hotspot. Otherwise the user has to do it in the system settings.
  bool get canHost;

  /// Whether the app can join a hotspot. Otherwise the user has to do it in the system settings.
  bool get canJoin;

  /// [port] is the port of the server, which the other device needs to reach.
  Future<HostedHotspot> start({required int port});

  Future<void> stop();

  Future<void> join(HotspotCredentials credentials);

  Future<void> leave();

  static HotspotDriver forThisPlatform() {
    if (kIsWeb) {
      return const ChannelHotspotDriver(canHost: false, canJoin: false);
    }
    if (Platform.isLinux) {
      return LinuxHotspotDriver();
    }
    if (Platform.isWindows) {
      return WindowsHotspotDriver();
    }
    // Apple does not let apps create a hotspot.
    return ChannelHotspotDriver(canHost: Platform.isAndroid, canJoin: Platform.isAndroid || Platform.isIOS || Platform.isMacOS);
  }
}

const hotspotChannel = MethodChannel('globalsend/hotspot');

/// Implemented by the native code of the app.
class ChannelHotspotDriver implements HotspotDriver {
  @override
  final bool canHost;

  @override
  final bool canJoin;

  const ChannelHotspotDriver({required this.canHost, required this.canJoin});

  @override
  Future<HostedHotspot> start({required int port}) async {
    // Android replaces these with its own where it has to.
    final suggested = generateHotspotCredentials();
    final result = await _invoke<Map<Object?, Object?>>('start', {'ssid': suggested.ssid, 'password': suggested.password});
    return HostedHotspot(HotspotCredentials(ssid: result!['ssid'] as String, password: result['password'] as String));
  }

  @override
  Future<void> stop() => _invoke<void>('stop');

  @override
  Future<void> join(HotspotCredentials credentials) => _invoke<void>('join', {'ssid': credentials.ssid, 'password': credentials.password});

  @override
  Future<void> leave() => _invoke<void>('leave');

  Future<T?> _invoke<T>(String method, [Map<String, String>? arguments]) async {
    try {
      return await hotspotChannel.invokeMethod<T>(method, arguments);
    } on PlatformException catch (e) {
      throw HotspotException(
        switch (e.code) {
          'PERMISSION_DENIED' => HotspotError.permissionDenied,
          'UNSUPPORTED' => HotspotError.unsupported,
          _ => HotspotError.failed,
        },
        e.message,
      );
    }
  }
}

HotspotCredentials generateHotspotCredentials([Random? random]) {
  // Without characters that look alike, the password may have to be typed.
  const alphabet = 'abcdefghjkmnpqrstuvwxyz23456789';
  final rng = random ?? Random.secure();
  String randomString(int length) => List.generate(length, (_) => alphabet[rng.nextInt(alphabet.length)]).join();
  return HotspotCredentials(ssid: 'GlobalSend-${randomString(4)}', password: randomString(12));
}
