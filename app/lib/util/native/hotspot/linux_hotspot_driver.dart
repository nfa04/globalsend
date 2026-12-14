import 'dart:convert';
import 'dart:io';

import 'package:localsend_app/model/hotspot_credentials.dart';
import 'package:localsend_app/util/native/hotspot/hotspot_driver.dart';
import 'package:logging/logging.dart';

final _logger = Logger('Hotspot');

typedef CommandRunner = Future<ProcessResult> Function(String executable, List<String> arguments, {String? input});

/// Uses NetworkManager. Only one hotspot connection of the app exists at a time.
class LinuxHotspotDriver implements HotspotDriver {
  static const connectionName = 'globalsend-direct';

  /// The zone NetworkManager puts shared connections in. It rejects incoming connections.
  static const _firewallZone = 'nm-shared';

  final CommandRunner _run;

  /// The connection that was active before, to restore it afterwards.
  String? _previousConnection;

  String? _openedPort;

  LinuxHotspotDriver({CommandRunner? runner}) : _run = runner ?? _runProcess;

  @override
  bool get canHost => true;

  @override
  bool get canJoin => true;

  @override
  Future<HostedHotspot> start({required int port}) async {
    final credentials = generateHotspotCredentials();
    await _activate(credentials, ['802-11-wireless.mode', 'ap', 'ipv4.method', 'shared']);
    return HostedHotspot(credentials, firewallCommand: await _openFirewall(port));
  }

  @override
  Future<void> join(HotspotCredentials credentials) async {
    await _activate(credentials, const []);
  }

  @override
  Future<void> stop() async {
    final port = _openedPort;
    if (port != null) {
      _openedPort = null;
      await _run('firewall-cmd', ['--zone=$_firewallZone', '--remove-port=$port']);
    }
    await leave();
  }

  @override
  Future<void> leave() async {
    await _run('nmcli', ['connection', 'delete', 'id', connectionName]);
    final previous = _previousConnection;
    if (previous != null) {
      _previousConnection = null;
      await _run('nmcli', ['connection', 'up', 'uuid', previous]);
    }
  }

  Future<void> _activate(HotspotCredentials credentials, List<String> properties) async {
    final ProcessResult devices;
    try {
      devices = await _run('nmcli', ['-t', '-f', 'DEVICE,TYPE', 'device']);
    } on ProcessException catch (e) {
      throw HotspotException(HotspotError.unsupported, e.message);
    }
    final device = (devices.stdout as String)
        .split('\n')
        .map((line) => line.split(':'))
        .where((f) => f.length == 2 && f[1] == 'wifi')
        .firstOrNull?[0];
    if (device == null) {
      throw const HotspotException(HotspotError.unsupported);
    }

    final active = await _run('nmcli', ['-t', '-f', 'UUID,DEVICE,NAME', 'connection', 'show', '--active']);
    for (final line in (active.stdout as String).split('\n')) {
      final fields = line.split(':');
      if (fields.length >= 3 && fields[1] == device && fields[2] != connectionName) {
        _previousConnection = fields[0];
      }
    }

    // Left over if the app was killed.
    await _run('nmcli', ['connection', 'delete', 'id', connectionName]);

    final secured = credentials.password.isNotEmpty;
    final add = await _run('nmcli', [
      'connection', 'add', 'type', 'wifi', 'ifname', device, 'con-name', connectionName, 'autoconnect', 'no', 'ssid', credentials.ssid, //
      ...properties,
      if (secured) ...['wifi-sec.key-mgmt', 'wpa-psk'],
    ]);
    _check(add);

    // The password goes through stdin, other users can see the arguments of a process.
    final up = await _run(
      'nmcli',
      [
        '--wait',
        '30',
        'connection',
        'up',
        'id',
        connectionName,
        if (secured) ...['passwd-file', '/dev/stdin'],
      ],
      input: secured ? '802-11-wireless-security.psk:${credentials.password}\n' : null,
    );
    if (up.exitCode != 0) {
      await leave();
      _check(up);
    }
  }

  /// Returns the command to run manually if the port could not be opened.
  Future<String?> _openFirewall(int port) async {
    final arguments = ['--zone=$_firewallZone', '--add-port=$port/tcp'];
    try {
      final state = await _run('firewall-cmd', ['--state']);
      if (state.exitCode != 0) {
        return null;
      }

      // Not permanent, and gone after an hour in case the app is killed.
      final result = await _run('firewall-cmd', [...arguments, '--timeout=3600']);
      if (result.exitCode == 0) {
        _openedPort = '$port/tcp';
        return null;
      }
      _logger.warning('Could not open the firewall: ${result.stderr}');
      return 'sudo firewall-cmd ${arguments.join(' ')}';
    } on ProcessException {
      // No firewalld.
      return null;
    }
  }

  void _check(ProcessResult result) {
    if (result.exitCode != 0) {
      final error = (result.stderr as String).trim();
      throw HotspotException(error.contains('Not authorized') ? HotspotError.permissionDenied : HotspotError.failed, error);
    }
  }
}

Future<ProcessResult> _runProcess(String executable, List<String> arguments, {String? input}) async {
  // The messages are matched, so they must not be translated.
  final process = await Process.start(executable, arguments, environment: {'LC_ALL': 'C'});
  if (input != null) {
    process.stdin.write(input);
  }
  await process.stdin.close();
  final output = await Future.wait([
    process.stdout.transform(utf8.decoder).join(),
    process.stderr.transform(utf8.decoder).join(),
  ]);
  return ProcessResult(process.pid, await process.exitCode, output[0], output[1]);
}
