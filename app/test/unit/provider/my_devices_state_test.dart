import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:localsend_app/model/persistence/my_device.dart';
import 'package:localsend_app/provider/my_devices/my_devices_provider.dart';
import 'package:localsend_app/provider/my_devices/my_devices_state.dart';
import 'package:localsend_app/provider/persistence_provider.dart';
import 'package:localsend_isolates/model/dto/file_dto.dart';
import 'package:localsend_isolates/model/file_type.dart';
import 'package:refena_flutter/refena_flutter.dart';
import 'package:shared_preferences/shared_preferences.dart';

DeviceTransferFile _file(String id, int size) {
  return DeviceTransferFile(
    file: FileDto(id: id, fileName: id, size: size, fileType: FileType.other, hash: null, preview: null, metadata: null),
  );
}

class _TestMyDevicesService extends MyDevicesService {
  void seedTransfer(DeviceTransfer transfer) {
    state = state.copyWith(transfers: [transfer]);
  }
}

void main() {
  group('DeviceTransfer', () {
    final transfer = DeviceTransfer(
      sessionId: 's',
      peerId: 'p',
      peerName: 'Peer',
      incoming: false,
      files: {'a': _file('a', 100), 'b': _file('b', 50)},
    );

    test('counts only accepted files', () {
      final accepted = transfer.accept(['a']);

      expect(accepted.status, DeviceTransferStatus.transferring);
      expect(accepted.totalBytes, 100);
      expect(accepted.files['b']!.skipped, true);
    });

    test('tracks progress and failures', () {
      final done = transfer.accept(['a', 'b']).progress('a', 40).progress('b', 20).fileDone('a', null).fileDone('b', 'broken');

      expect(done.transferredBytes, 120);
      expect(done.failedCount, 1);
      expect(done.end(DeviceTransferStatus.finished).status.isActive, false);
    });

    test('ignores unknown files', () {
      expect(transfer.progress('x', 1).transferredBytes, 0);
    });
  });

  group('MyDevice', () {
    test('survives persistence', () {
      const device = MyDevice(id: 'id', name: 'name', key: 'secret', autoAccept: false);

      expect(MyDevice.fromJson(jsonDecode(jsonEncode(device.toJson()))), device);
      expect(device.toString(), isNot(contains('secret')));
    });

    test('omits turnPassword from MyDevicesConfig.toString()', () {
      const config = MyDevicesConfig(
        server: 'wss://example.com',
        turnUrl: 'turn:example.com',
        turnUsername: 'user',
        turnPassword: 'super-secret-turn-password',
      );

      expect(MyDevicesConfig.fromJson(jsonDecode(jsonEncode(config.toJson()))), config);
      expect(config.toString(), isNot(contains('super-secret-turn-password')));
    });
  });

  group('PersistenceService myDevices fallback', () {
    test('ignores malformed myDevices and myDevicesConfig entries', () async {
      SharedPreferences.setMockInitialValues({
        'ls_my_devices': [
          'not-valid-json',
          jsonEncode(const MyDevice(id: 'id1', name: 'Phone', key: 'k1').toJson()),
        ],
        'ls_my_devices_config': '{corrupted',
      });
      final prefs = await SharedPreferences.getInstance();
      final persistence = PersistenceService.forTest(prefs);

      expect(persistence.getMyDevices(), [const MyDevice(id: 'id1', name: 'Phone', key: 'k1')]);
      expect(persistence.getMyDevicesConfig(), const MyDevicesConfig());
    });
  });

  group('MyDevicesService', () {
    test('start() is idempotent and preserves active transfers', () async {
      SharedPreferences.setMockInitialValues({});
      final prefs = await SharedPreferences.getInstance();
      final persistence = PersistenceService.forTest(prefs);
      final testService = _TestMyDevicesService();
      final container = RefenaContainer(
        overrides: [
          persistenceProvider.overrideWithValue(persistence),
          myDevicesProvider.overrideWithNotifier((ref) => testService),
        ],
      );
      addTearDown(container.disposeContainer);

      final service = container.notifier(myDevicesProvider);
      await service.start();
      testService.seedTransfer(
        DeviceTransfer(
          sessionId: 'active-1',
          peerId: 'p',
          peerName: 'Peer',
          incoming: false,
          files: {'a': _file('a', 10)},
        ),
      );

      // Second start() (e.g. HomePage recreation) must not cancel active transfers.
      await service.start();
      expect(service.state.transfer('active-1')?.status, DeviceTransferStatus.waiting);
    });
  });
}
