import 'package:localsend_app/model/persistence/my_device.dart';
import 'package:localsend_isolates/model/dto/file_dto.dart';

enum DeviceTransferStatus {
  /// Waiting for the receiving side to accept.
  waiting,
  transferring,
  finished,
  declined,
  cancelled,
  failed
  ;

  bool get isActive => this == waiting || this == transferring;
}

class DeviceTransferFile {
  final FileDto file;
  final int bytes;
  final bool done;

  /// The file was not accepted by the receiving side.
  final bool skipped;
  final String? error;

  const DeviceTransferFile({
    required this.file,
    this.bytes = 0,
    this.done = false,
    this.skipped = false,
    this.error,
  });

  DeviceTransferFile copyWith({int? bytes, bool? done, bool? skipped, String? error}) {
    return DeviceTransferFile(
      file: file,
      bytes: bytes ?? this.bytes,
      done: done ?? this.done,
      skipped: skipped ?? this.skipped,
      error: error ?? this.error,
    );
  }
}

/// One transfer with a coupled device.
class DeviceTransfer {
  final String sessionId;
  final String peerId;
  final String peerName;
  final bool incoming;
  final DeviceTransferStatus status;

  /// File ID -> file
  final Map<String, DeviceTransferFile> files;
  final String? error;

  /// Milliseconds since epoch
  final int? startTime;
  final int? endTime;

  const DeviceTransfer({
    required this.sessionId,
    required this.peerId,
    required this.peerName,
    required this.incoming,
    required this.files,
    this.status = DeviceTransferStatus.waiting,
    this.error,
    this.startTime,
    this.endTime,
  });

  int get totalBytes => files.values.where((f) => !f.skipped).fold(0, (sum, f) => sum + f.file.size);

  int get transferredBytes => files.values.where((f) => !f.skipped).fold(0, (sum, f) => sum + f.bytes);

  int get failedCount => files.values.where((f) => f.error != null).length;

  /// The receiving side accepted these files.
  DeviceTransfer accept(Iterable<String> fileIds) {
    final accepted = fileIds.toSet();
    return _copyWith(
      status: DeviceTransferStatus.transferring,
      files: {
        for (final entry in files.entries) entry.key: entry.value.copyWith(skipped: !accepted.contains(entry.key)),
      },
      startTime: DateTime.now().millisecondsSinceEpoch,
    );
  }

  DeviceTransfer progress(String fileId, int bytes) {
    return _updateFile(fileId, (file) => file.copyWith(bytes: bytes));
  }

  DeviceTransfer fileDone(String fileId, String? error) {
    return _updateFile(fileId, (file) => file.copyWith(done: true, bytes: error == null ? file.file.size : null, error: error));
  }

  DeviceTransfer end(DeviceTransferStatus status, [String? error]) {
    return _copyWith(status: status, error: error, endTime: DateTime.now().millisecondsSinceEpoch);
  }

  DeviceTransfer _updateFile(String fileId, DeviceTransferFile Function(DeviceTransferFile) update) {
    final file = files[fileId];
    if (file == null) {
      return this;
    }
    return _copyWith(files: {...files, fileId: update(file)});
  }

  DeviceTransfer _copyWith({
    DeviceTransferStatus? status,
    Map<String, DeviceTransferFile>? files,
    String? error,
    int? startTime,
    int? endTime,
  }) {
    return DeviceTransfer(
      sessionId: sessionId,
      peerId: peerId,
      peerName: peerName,
      incoming: incoming,
      status: status ?? this.status,
      files: files ?? this.files,
      error: error ?? this.error,
      startTime: startTime ?? this.startTime,
      endTime: endTime ?? this.endTime,
    );
  }
}

class MyDevicesState {
  final List<MyDevice> devices;
  final MyDevicesConfig config;

  /// IDs of the devices which are reachable right now.
  final Set<String> online;

  final bool serverConnected;

  /// IDs of the devices that are being looked for on the local network.
  final Set<String> searching;
  final String? serverError;

  /// Newest first.
  final List<DeviceTransfer> transfers;

  const MyDevicesState({
    required this.devices,
    required this.config,
    this.online = const {},
    this.serverConnected = false,
    this.searching = const {},
    this.serverError,
    this.transfers = const [],
  });

  DeviceTransfer? transfer(String sessionId) {
    for (final transfer in transfers) {
      if (transfer.sessionId == sessionId) {
        return transfer;
      }
    }
    return null;
  }

  MyDevicesState updateTransfer(String sessionId, DeviceTransfer Function(DeviceTransfer) update) {
    return copyWith(
      transfers: [
        for (final transfer in transfers) transfer.sessionId == sessionId ? update(transfer) : transfer,
      ],
    );
  }

  MyDevicesState copyWith({
    List<MyDevice>? devices,
    MyDevicesConfig? config,
    Set<String>? online,
    bool? serverConnected,
    Set<String>? searching,
    String? Function()? serverError,
    List<DeviceTransfer>? transfers,
  }) {
    return MyDevicesState(
      devices: devices ?? this.devices,
      config: config ?? this.config,
      online: online ?? this.online,
      serverConnected: serverConnected ?? this.serverConnected,
      searching: searching ?? this.searching,
      serverError: serverError != null ? serverError() : this.serverError,
      transfers: transfers ?? this.transfers,
    );
  }
}
