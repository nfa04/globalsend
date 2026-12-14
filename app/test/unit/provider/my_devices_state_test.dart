import 'dart:convert';

import 'package:localsend_app/model/persistence/my_device.dart';
import 'package:localsend_app/provider/my_devices/my_devices_state.dart';
import 'package:localsend_isolates/model/dto/file_dto.dart';
import 'package:localsend_isolates/model/file_type.dart';
import 'package:test/test.dart';

DeviceTransferFile _file(String id, int size) {
  return DeviceTransferFile(
    file: FileDto(id: id, fileName: id, size: size, fileType: FileType.other, hash: null, preview: null, metadata: null),
  );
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
  });
}
