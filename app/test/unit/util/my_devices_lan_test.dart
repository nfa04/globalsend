import 'package:localsend_app/model/persistence/my_device.dart';
import 'package:localsend_app/util/my_devices_lan.dart';
import 'package:localsend_isolates/model/device.dart';
import 'package:test/test.dart';

Device _device({required bool https, String? ip = '192.168.1.2'}) {
  return Device(
    signalingId: null,
    ip: ip,
    version: '2.1',
    port: 53317,
    https: https,
    fingerprint: 'ID',
    alias: 'Phone',
    deviceModel: null,
    deviceType: DeviceType.mobile,
    download: false,
    channels: const [],
  );
}

void main() {
  const coupled = MyDevice(id: 'ID', name: 'Phone', key: 'key');

  test('uses a device discovered over HTTPS', () {
    final device = _device(https: true);
    expect(findLocalDevice({'ID': device}, 'ID'), device);
  });

  test('ignores a device whose fingerprint is not proven or that has no address', () {
    expect(findLocalDevice({'ID': _device(https: false)}, 'ID'), isNull);
    expect(findLocalDevice({'ID': _device(https: true, ip: null)}, 'ID'), isNull);
    expect(findLocalDevice({}, 'ID'), isNull);
  });

  test('accepts a probed device only if it can be the peer', () {
    const ips = ['192.168.1.2'];
    expect(isProbedDevice(_device(https: true), peerHttps: true, ips: ips), isTrue);
    // Someone else announced the fingerprint over HTTP.
    expect(isProbedDevice(_device(https: false), peerHttps: true, ips: ips), isFalse);
    expect(isProbedDevice(_device(https: false, ip: '192.168.1.66'), peerHttps: false, ips: ips), isFalse);
    // The peer has encryption turned off.
    expect(isProbedDevice(_device(https: false), peerHttps: false, ips: ips), isTrue);
    expect(isProbedDevice(_device(https: true, ip: null), peerHttps: true, ips: ips), isFalse);
  });

  test('recognizes a coupled sender only over TLS', () {
    expect(findLocalSender([coupled], https: true, fingerprint: 'ID'), coupled);
    expect(findLocalSender([coupled], https: false, fingerprint: 'ID'), isNull);
    expect(findLocalSender([coupled], https: true, fingerprint: 'OTHER'), isNull);
    expect(findLocalSender([coupled], https: true, fingerprint: null), isNull);
  });
}
