import 'dart:convert';
import 'dart:io';

import 'package:localsend_app/model/hotspot_credentials.dart';
import 'package:localsend_app/util/native/hotspot/hotspot_driver.dart';

/// Creates the hotspot with Wi-Fi Direct in the native code, joins with `netsh`.
class WindowsHotspotDriver extends ChannelHotspotDriver {
  /// A profile of its own, so that no saved network of the user is overwritten or deleted.
  static const profileName = 'GlobalSend direct';

  WindowsHotspotDriver() : super(canHost: true, canJoin: true);

  @override
  Future<void> join(HotspotCredentials credentials) async {
    final directory = await Directory.systemTemp.createTemp('globalsend');
    try {
      final profile = File('${directory.path}\\profile.xml');
      await profile.writeAsString(buildWlanProfile(credentials));
      await _netsh(['wlan', 'add', 'profile', 'filename=${profile.path}', 'user=current']);
    } finally {
      // It contains the password.
      await directory.delete(recursive: true);
    }
    await _netsh(['wlan', 'connect', 'name=$profileName']);
  }

  @override
  Future<void> leave() async {
    await Process.run('netsh', ['wlan', 'delete', 'profile', 'name=$profileName']);
  }

  Future<void> _netsh(List<String> arguments) async {
    final result = await Process.run('netsh', arguments);
    if (result.exitCode != 0) {
      throw HotspotException(HotspotError.failed, '${result.stdout}'.trim());
    }
  }
}

String buildWlanProfile(HotspotCredentials credentials) {
  const escape = HtmlEscape(HtmlEscapeMode.element);
  final security = credentials.password.isEmpty
      ? '<authEncryption><authentication>open</authentication><encryption>none</encryption><useOneX>false</useOneX></authEncryption>'
      : '<authEncryption><authentication>WPA2PSK</authentication><encryption>AES</encryption><useOneX>false</useOneX></authEncryption>'
            '<sharedKey><keyType>passPhrase</keyType><protected>false</protected><keyMaterial>${escape.convert(credentials.password)}</keyMaterial></sharedKey>';
  return '<?xml version="1.0"?>'
      '<WLANProfile xmlns="http://www.microsoft.com/networking/WLAN/profile/v1">'
      '<name>${WindowsHotspotDriver.profileName}</name>'
      '<SSIDConfig><SSID><name>${escape.convert(credentials.ssid)}</name></SSID></SSIDConfig>'
      '<connectionType>ESS</connectionType>'
      '<connectionMode>manual</connectionMode>'
      '<MSM><security>$security</security></MSM>'
      '</WLANProfile>';
}
