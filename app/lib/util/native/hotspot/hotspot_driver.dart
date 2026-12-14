import 'package:flutter/services.dart';

enum HotspotError {
  permissionDenied,
  failed,
}

class HotspotException implements Exception {
  final HotspotError error;
  final String? detail;

  const HotspotException(this.error, [this.detail]);

  @override
  String toString() => 'HotspotException($error, $detail)';
}

/// The hotspot of Android and iOS, which only the native code of the app can change.
/// On computers the Rust code does it itself.
class HotspotDriver {
  static const _channel = MethodChannel('globalsend/hotspot');

  const HotspotDriver();

  /// Returns the name and password of the hotspot, which may differ from the suggested ones.
  Future<({String ssid, String password})> start({required String ssid, required String password}) async {
    final result = await _invoke<Map<Object?, Object?>>('start', {'ssid': ssid, 'password': password});
    return (ssid: result!['ssid'] as String, password: result['password'] as String);
  }

  Future<void> stop() => _invoke<void>('stop');

  Future<void> join({required String ssid, required String password}) => _invoke<void>('join', {'ssid': ssid, 'password': password});

  Future<void> leave() => _invoke<void>('leave');

  Future<T?> _invoke<T>(String method, [Map<String, String>? arguments]) async {
    try {
      return await _channel.invokeMethod<T>(method, arguments);
    } on PlatformException catch (e) {
      throw HotspotException(e.code == 'PERMISSION_DENIED' ? HotspotError.permissionDenied : HotspotError.failed, e.message);
    }
  }
}
