import 'dart:io';

import 'package:localsend_app/model/hotspot_credentials.dart';
import 'package:localsend_app/util/native/hotspot/hotspot_driver.dart';
import 'package:localsend_app/util/native/hotspot/linux_hotspot_driver.dart';
import 'package:localsend_app/util/native/hotspot/windows_hotspot_driver.dart';
import 'package:test/test.dart';

/// Records the commands and answers them like NetworkManager and firewalld would.
class _FakeSystem {
  final commands = <String>[];
  final inputs = <String>[];
  String devices = 'wlp2s0:wifi\nlo:loopback\n';
  bool failActivation = false;
  bool denyFirewall = false;

  Future<ProcessResult> run(String executable, List<String> arguments, {String? input}) async {
    final command = '$executable ${arguments.join(' ')}';
    commands.add(command);
    if (input != null) {
      inputs.add(input);
    }
    var out = '';
    var code = 0;
    if (command.contains('DEVICE,TYPE')) {
      out = devices;
    } else if (command.contains('--active')) {
      out = 'home-uuid:wlp2s0:Home\nlo-uuid:lo:lo\n';
    } else if (command.contains('--wait') && failActivation) {
      code = 1;
    } else if (command.contains('--add-port') && denyFirewall) {
      code = 1;
    }
    return ProcessResult(0, code, out, code == 0 ? '' : 'Error: failed');
  }
}

void main() {
  group('LinuxHotspotDriver', () {
    test('creates the hotspot without the password in any argument, and restores the old connection', () async {
      final system = _FakeSystem();
      final driver = LinuxHotspotDriver(runner: system.run);

      final hotspot = await driver.start(port: 53317);
      final password = hotspot.credentials.password;

      expect(hotspot.firewallCommand, null);
      expect(system.commands.join('\n'), isNot(contains(password)));
      expect(system.inputs, ['802-11-wireless-security.psk:$password\n']);
      expect(
        system.commands,
        contains(
          'nmcli connection add type wifi ifname wlp2s0 con-name globalsend-direct autoconnect no ssid ${hotspot.credentials.ssid} '
          '802-11-wireless.mode ap ipv4.method shared wifi-sec.key-mgmt wpa-psk',
        ),
      );
      expect(system.commands.last, 'firewall-cmd --zone=nm-shared --add-port=53317/tcp --timeout=3600');

      system.commands.clear();
      await driver.stop();
      expect(system.commands, [
        'firewall-cmd --zone=nm-shared --remove-port=53317/tcp',
        'nmcli connection delete id globalsend-direct',
        'nmcli connection up uuid home-uuid',
      ]);
    });

    test('tells how to open the firewall if it is not allowed to', () async {
      final driver = LinuxHotspotDriver(runner: (_FakeSystem()..denyFirewall = true).run);
      final hotspot = await driver.start(port: 53317);
      expect(hotspot.firewallCommand, 'sudo firewall-cmd --zone=nm-shared --add-port=53317/tcp');
    });

    test('cleans up if the connection cannot be activated', () async {
      final system = _FakeSystem()..failActivation = true;
      final driver = LinuxHotspotDriver(runner: system.run);

      await expectLater(driver.join(const HotspotCredentials(ssid: 'Phone', password: 'password123')), throwsA(isA<HotspotException>()));
      expect(system.commands.sublist(system.commands.length - 2), [
        'nmcli connection delete id globalsend-direct',
        'nmcli connection up uuid home-uuid',
      ]);
    });

    test('reports a computer without Wi-Fi as unsupported', () async {
      final driver = LinuxHotspotDriver(runner: (_FakeSystem()..devices = 'enp1s0:ethernet\n').run);
      await expectLater(
        driver.start(port: 53317),
        throwsA(isA<HotspotException>().having((e) => e.error, 'error', HotspotError.unsupported)),
      );
    });
  });

  test('the Windows profile escapes name and password', () {
    final profile = buildWlanProfile(const HotspotCredentials(ssid: 'A&B', password: 'x<y>12345'));
    expect(profile, contains('<name>A&amp;B</name>'));
    expect(profile, contains('<keyMaterial>x&lt;y&gt;12345</keyMaterial>'));
  });
}
