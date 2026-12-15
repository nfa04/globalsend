import 'dart:async';
import 'package:collection/collection.dart';
import 'package:flutter/foundation.dart';
import 'package:localsend_app/model/cross_file.dart';
import 'package:localsend_app/model/persistence/my_device.dart';
import 'package:localsend_app/model/send_mode.dart';
import 'package:localsend_app/provider/device_info_provider.dart';
import 'package:localsend_app/provider/http_provider.dart';
import 'package:localsend_app/provider/my_devices/my_devices_state.dart';
import 'package:localsend_app/provider/network/nearby_devices_provider.dart';
import 'package:localsend_app/provider/network/scan_facade.dart';
import 'package:localsend_app/provider/persistence_provider.dart';
import 'package:localsend_app/provider/receive_history_provider.dart';
import 'package:localsend_app/provider/security_provider.dart';
import 'package:localsend_app/provider/selection/selected_sending_files_provider.dart';
import 'package:localsend_app/provider/settings_provider.dart';
import 'package:localsend_app/util/my_devices_lan.dart';
import 'package:localsend_app/util/native/directories.dart';
import 'package:localsend_app/util/native/platform_check.dart';
import 'package:localsend_app/util/native/tray_helper.dart';
import 'package:localsend_app/widget/dialogs/my_devices_incoming_dialog.dart';
import 'package:localsend_isolates/model/device.dart';
import 'package:localsend_isolates/model/dto/file_dto.dart';
import 'package:localsend_isolates/model/file_type.dart';
import 'package:localsend_isolates/rust/api/model.dart' as rust_model;
import 'package:localsend_isolates/rust/api/my_devices.dart';
import 'package:localsend_isolates/util/android_channel.dart';
import 'package:localsend_isolates/util/file_saver.dart';
import 'package:localsend_isolates/util/rust.dart';
import 'package:localsend_isolates/util/transfer_notification.dart';
import 'package:logging/logging.dart';
import 'package:permission_handler/permission_handler.dart';
import 'package:refena_flutter/refena_flutter.dart';
import 'package:uuid/uuid.dart';

const _uuid = Uuid();
const _localTimeout = Duration(seconds: 2);
final _logger = Logger('MyDevices');

/// Coupled devices and the transfers with them.
/// Coupling, connections and the transfer itself happen in Rust.
final myDevicesProvider = NotifierProvider<MyDevicesService, MyDevicesState>((ref) {
  return MyDevicesService();
});

/// Where the files of one incoming transfer are saved.
class _IncomingFiles {
  final String destination;
  final String cache;
  final bool saveToGallery;
  final createdDirectories = <String>{};

  /// File ID -> destination
  final targets = <String, FileSaveTarget>{};
  int activeFileMoves = 0;
  bool ended = false;

  _IncomingFiles({required this.destination, required this.cache, required this.saveToGallery});
}

class MyDevicesService extends Notifier<MyDevicesState> {
  RsMyDevices? _node;
  StreamSubscription<RsMyDevicesEvent>? _subscription;
  Future<void> _eventQueue = Future<void>.value();
  bool _started = false;

  /// Increased on every (re)start, to ignore events of an outdated node.
  int _generation = 0;

  /// Session ID -> file ID -> file to send
  final _outgoing = <String, Map<String, CrossFile>>{};

  /// Session ID -> destination of the accepted files
  final _incoming = <String, _IncomingFiles>{};

  /// Sessions currently preparing an acceptance response.
  final _accepting = <String>{};

  @override
  MyDevicesState init() {
    final persistence = ref.read(persistenceProvider);
    return MyDevicesState(
      devices: persistence.getMyDevices(),
      config: persistence.getMyDevicesConfig(),
    );
  }

  /// The ID other devices know this device by.
  String get ownId => ref.read(securityProvider).certificateHash;

  String get ownName => ref.read(settingsProvider).alias;

  /// Connects to the server, replacing a running connection.
  /// Without a server, "My devices" is turned off.
  Future<void> start({bool force = false}) async {
    if (kIsWeb || (_started && !force)) {
      return;
    }
    _started = true;
    final generation = ++_generation;
    await _stop();

    final config = state.config;
    if (config.server.isEmpty) {
      return;
    }

    try {
      final node = await startMyDevices(
        server: config.server,
        id: ownId,
        iceServers: [
          if (config.stunUrl.isNotEmpty) RsIceServer(urls: [config.stunUrl], username: '', credential: ''),
          if (config.turnUrl.isNotEmpty) RsIceServer(urls: [config.turnUrl], username: config.turnUsername, credential: config.turnPassword),
        ],
        peers: _peers(),
      );
      if (generation != _generation) {
        await node.shutdown();
        return;
      }
      _node = node;
      _subscription = node.listen().listen(
        (event) {
          if (generation != _generation) {
            return;
          }
          _eventQueue = _eventQueue.then((_) async {
            if (generation != _generation) {
              return;
            }
            try {
              await _onEvent(event);
            } catch (e, st) {
              _logger.severe('Handling my devices event failed', e, st);
            }
          });
        },
        onError: (Object e, StackTrace st) {
          _logger.warning('My devices event stream failed', e, st);
        },
      );
    } catch (e, st) {
      _logger.severe('Could not start', e, st);
      if (generation == _generation) {
        _started = false;
        state = state.copyWith(serverError: () => e.humanErrorMessage);
      }
    }
  }

  Future<void> _stop() async {
    final subscription = _subscription;
    _subscription = null;
    await subscription?.cancel();

    final node = _node;
    _node = null;

    for (final transfer in state.transfers.where((t) => t.status.isActive)) {
      _release(transfer.sessionId);
      state = state.updateTransfer(transfer.sessionId, (t) => t.end(DeviceTransferStatus.cancelled));
    }
    _incoming.clear();
    state = state.copyWith(online: {}, serverConnected: false, serverError: () => null);

    await node?.shutdown();
  }

  List<RsPeer> _peers() => [
    for (final device in state.devices) RsPeer(id: device.id, name: device.name, key: device.key),
  ];

  Future<void> setConfig(MyDevicesConfig config) async {
    await ref.read(persistenceProvider).setMyDevicesConfig(config);
    state = state.copyWith(config: config);
    await start(force: true);
  }

  /// Applies to the next transfer, so the connection to the server is kept.
  Future<void> setUseLocalNetwork(bool useLocalNetwork) async {
    final config = state.config.copyWith(useLocalNetwork: useLocalNetwork);
    state = state.copyWith(config: config);
    await ref.read(persistenceProvider).setMyDevicesConfig(config);
  }

  /// Adds a freshly coupled device, replacing an earlier coupling with it.
  Future<void> addDevice(RsPeer peer) async {
    await _setDevices([
      ...state.devices.where((d) => d.id != peer.id),
      MyDevice(id: peer.id, name: peer.name, key: peer.key),
    ]);
  }

  Future<void> updateDevice(MyDevice device) async {
    await _setDevices([for (final d in state.devices) d.id == device.id ? device : d]);
  }

  Future<void> removeDevice(String id) async {
    for (final transfer in state.transfers.where((t) => t.peerId == id && t.status.isActive)) {
      await cancel(transfer.sessionId);
    }
    state = state.copyWith(online: {...state.online}..remove(id));
    await _setDevices([...state.devices.where((d) => d.id != id)]);
  }

  Future<void> _setDevices(List<MyDevice> devices) async {
    await ref.read(persistenceProvider).setMyDevices(devices);
    state = state.copyWith(devices: devices);
    await _node?.setPeers(peers: _peers());
  }

  /// The device on the local network, or null if it cannot be reached there or local transfer is turned off.
  Future<Device?> findOnLocalNetwork(String id) async {
    if (!state.config.useLocalNetwork || state.searching.contains(id)) {
      return null;
    }

    state = state.copyWith(searching: {...state.searching, id});
    try {
      var device = findLocalDevice(ref.read(nearbyDevicesProvider).devices, id);
      if (device == null) {
        await ref.global.dispatchAsync(StartSmartScan());
        device = findLocalDevice(ref.read(nearbyDevicesProvider).devices, id);
      }
      if (device == null) {
        return null;
      }

      // Discovered devices are kept until the app closes, this one may be gone.
      // The pinned client only succeeds if it is still the same device.
      await ref
          .read(httpProvider)
          .pinnedTo(id)
          .register(
            protocol: rust_model.ProtocolType.https,
            ip: device.ip!,
            port: device.port,
            payload: ref.read(deviceFullInfoProvider).toRegisterDto(),
          )
          .timeout(_localTimeout);
      return device;
    } catch (e) {
      _logger.info('Not reachable on the local network: $e');
      return null;
    } finally {
      state = state.copyWith(searching: {...state.searching}..remove(id));
    }
  }

  /// Sends over WebRTC.
  Future<void> send(MyDevice device, List<CrossFile> files) async {
    final node = _node;
    if (node == null || files.isEmpty) {
      return;
    }

    final sessionId = _uuid.v4();
    final selected = {for (final file in files) _uuid.v4(): file};
    final dtos = {
      for (final MapEntry(key: id, value: file) in selected.entries)
        id: FileDto(
          id: id,
          fileName: file.name,
          size: file.size,
          fileType: file.fileType,
          hash: null,
          preview: null,
          metadata: file.lastModified != null || file.lastAccessed != null
              ? FileMetadata(lastModified: file.lastModified, lastAccessed: file.lastAccessed)
              : null,
        ),
    };

    _outgoing[sessionId] = selected;
    _addTransfer(
      DeviceTransfer(
        sessionId: sessionId,
        peerId: device.id,
        peerName: device.name,
        incoming: false,
        files: {for (final entry in dtos.entries) entry.key: DeviceTransferFile(file: entry.value)},
      ),
    );
    TransferNotification.start(sessionId: sessionId, receiving: false);

    try {
      await node.send(sessionId: sessionId, peerId: device.id, files: [for (final dto in dtos.values) dto.toRust()]);
    } catch (e, st) {
      _logger.severe('Could not start my devices transfer', e, st);
      state = state.updateTransfer(sessionId, (t) => t.end(DeviceTransferStatus.failed, e.humanErrorMessage));
      _release(sessionId);
    }
  }

  Future<void> accept(String sessionId) async {
    final transfer = state.transfer(sessionId);
    if (transfer == null || transfer.status != DeviceTransferStatus.waiting || !_accepting.add(sessionId)) {
      return;
    }

    try {
      final settings = ref.read(settingsProvider);
      final files = transfer.files.values.map((f) => f.file);
      final incoming = _IncomingFiles(
        destination: settings.destination ?? await getDefaultDestinationDirectory(),
        cache: await getCacheDirectory(),
        saveToGallery: checkPlatformWithGallery() && settings.saveToGallery && files.every((f) => !f.fileName.contains('/')),
      );

      // The storage permission only exists below Android 13.
      final androidSdkInt = ref.read(deviceInfoProvider).androidSdkInt;
      if (checkPlatform([TargetPlatform.android]) && androidSdkInt != null && androidSdkInt < 33) {
        try {
          await Permission.storage.request();
        } catch (e) {
          _logger.warning('Could not request storage permission', e);
        }
      }

      final current = state.transfer(sessionId);
      if (current == null || current.status != DeviceTransferStatus.waiting) {
        return;
      }
      _incoming[sessionId] = incoming;
      state = state.updateTransfer(sessionId, (t) => t.accept(t.files.keys));
      TransferNotification.start(sessionId: sessionId, receiving: true);
      await _node?.respondIncoming(sessionId: sessionId, accepted: current.files.keys.toList());
    } finally {
      _accepting.remove(sessionId);
    }
  }

  Future<void> decline(String sessionId) async {
    await _node?.respondIncoming(sessionId: sessionId, accepted: null);
  }

  Future<void> cancel(String sessionId) async {
    await _node?.cancel(sessionId: sessionId);
  }

  /// Removes an ended transfer from the list.
  void dismiss(String sessionId) {
    state = state.copyWith(transfers: state.transfers.where((t) => t.sessionId != sessionId || t.status.isActive).toList());
  }

  Future<void> _onEvent(RsMyDevicesEvent event) async {
    switch (event) {
      case RsMyDevicesEvent_ServerConnected():
        state = state.copyWith(serverConnected: true, serverError: () => null);
      case RsMyDevicesEvent_ServerDisconnected(:final error):
        state = state.copyWith(serverConnected: false, serverError: () => error);
      case RsMyDevicesEvent_Online(:final peerId):
        state = state.copyWith(online: {...state.online, peerId});
      case RsMyDevicesEvent_Offline(:final peerId):
        state = state.copyWith(online: {...state.online}..remove(peerId));
      case RsMyDevicesEvent_Incoming(:final sessionId, :final peerId, :final files):
        await _onIncoming(sessionId, peerId, files);
      case RsMyDevicesEvent_FileIncoming(:final sessionId, :final fileId):
        await _onFileIncoming(sessionId, fileId);
      case RsMyDevicesEvent_FileRequested(:final sessionId, :final fileId):
        await _onFileRequested(sessionId, fileId);
      case RsMyDevicesEvent_Accepted(:final sessionId, :final fileIds):
        state = state.updateTransfer(sessionId, (t) => t.accept(fileIds));
      case RsMyDevicesEvent_Progress(:final sessionId, :final fileId, :final bytes):
        state = state.updateTransfer(sessionId, (t) => t.progress(fileId, bytes.toInt()));
        _updateNotification(sessionId);
      case RsMyDevicesEvent_FileDone(:final sessionId, :final fileId, :final error):
        await _onFileDone(sessionId, fileId, error);
      case RsMyDevicesEvent_SessionEnded(:final sessionId, :final result):
        final (status, error) = switch (result) {
          RsSessionResult_Finished() => (DeviceTransferStatus.finished, null),
          RsSessionResult_Declined() => (DeviceTransferStatus.declined, null),
          RsSessionResult_Cancelled() => (DeviceTransferStatus.cancelled, null),
          RsSessionResult_Failed(:final error) => (DeviceTransferStatus.failed, error),
        };
        state = state.updateTransfer(sessionId, (t) => t.end(status, error));
        _clearSentSelection(sessionId);
        _release(sessionId);
    }
  }

  /// Like the Send tab, the selection is cleared once it has been sent in [SendMode.single].
  void _clearSentSelection(String sessionId) {
    final sent = _outgoing[sessionId]?.values;
    final transfer = state.transfer(sessionId);
    if (sent == null || transfer == null || transfer.status != DeviceTransferStatus.finished) {
      return;
    }

    // The user may have selected other files in the meantime.
    final unchanged = const IterableEquality<CrossFile>().equals(sent, ref.read(selectedSendingFilesProvider));
    if (unchanged && transfer.files.values.every((f) => f.error == null) && ref.read(settingsProvider).sendMode == SendMode.single) {
      ref.redux(selectedSendingFilesProvider).dispatch(ClearSelectionAction());
    }
  }

  void _release(String sessionId) {
    _outgoing.remove(sessionId);
    final incoming = _incoming[sessionId];
    if (incoming != null) {
      incoming.ended = true;
      if (incoming.activeFileMoves == 0) {
        _incoming.remove(sessionId);
      }
    }
    TransferNotification.stop(sessionId);
  }

  void _addTransfer(DeviceTransfer transfer) {
    state = state.copyWith(transfers: [transfer, ...state.transfers]);
  }

  void _updateNotification(String sessionId) {
    final transfer = state.transfer(sessionId);
    if (transfer != null && TransferNotification.shouldUpdate) {
      TransferNotification.update(
        sessionId: sessionId,
        currentBytes: transfer.transferredBytes,
        totalBytes: transfer.totalBytes,
        startTime: transfer.startTime,
        endTime: transfer.endTime,
      );
    }
  }

  Future<void> _onIncoming(String sessionId, String peerId, List<rust_model.FileDto> files) async {
    final device = state.devices.firstWhereOrNull((d) => d.id == peerId);
    if (device == null) {
      await decline(sessionId);
      return;
    }

    _addTransfer(
      DeviceTransfer(
        sessionId: sessionId,
        peerId: peerId,
        peerName: device.name,
        incoming: true,
        files: {for (final file in files) file.id: DeviceTransferFile(file: file.toDart())},
      ),
    );

    if (device.autoAccept) {
      await accept(sessionId);
      return;
    }

    if (checkPlatformHasTray()) {
      await showFromTray();
    }
    MyDevicesIncomingDialog.open(sessionId);
  }

  Future<void> _onFileIncoming(String sessionId, String fileId) async {
    final node = _node;
    final incoming = _incoming[sessionId];
    final file = state.transfer(sessionId)?.files[fileId]?.file;
    if (node == null || incoming == null || file == null) {
      await node?.respondFileIncoming(sessionId: sessionId, fileId: fileId, error: 'Unknown file');
      return;
    }

    try {
      final target = await prepareFileSaveTarget(
        destinationDirectory: incoming.destination,
        cacheDirectory: incoming.cache,
        fileName: file.fileName,
        saveToGallery: incoming.saveToGallery && (file.fileType == FileType.image || file.fileType == FileType.video),
        createdDirectories: incoming.createdDirectories,
        androidSdkInt: ref.read(deviceInfoProvider).androidSdkInt,
      );
      incoming.targets[fileId] = target;
      await node.respondFileIncoming(sessionId: sessionId, fileId: fileId, path: target.path, fileDescriptor: target.fileDescriptor);
    } catch (e, st) {
      _logger.severe('Failed to prepare save target', e, st);
      await node.respondFileIncoming(sessionId: sessionId, fileId: fileId, error: e.humanErrorMessage);
    }
  }

  Future<void> _onFileRequested(String sessionId, String fileId) async {
    final node = _node;
    if (node == null) {
      return;
    }

    final file = _outgoing[sessionId]?[fileId];
    try {
      final path = file?.path;
      if (path != null && path.startsWith('content://')) {
        await node.respondFileRequested(
          sessionId: sessionId,
          fileId: fileId,
          fileDescriptor: await getFileDescriptorAndroid(uri: path),
        );
      } else if (path != null) {
        await node.respondFileRequested(sessionId: sessionId, fileId: fileId, path: path);
      } else if (file?.bytes != null) {
        await node.respondFileRequested(sessionId: sessionId, fileId: fileId, bytes: Uint8List.fromList(file!.bytes!));
      } else {
        await node.respondFileRequested(sessionId: sessionId, fileId: fileId, error: 'File is not available');
      }
    } catch (e, st) {
      _logger.severe('Failed to read file', e, st);
      await node.respondFileRequested(sessionId: sessionId, fileId: fileId, error: e.humanErrorMessage);
    }
  }

  Future<void> _onFileDone(String sessionId, String fileId, String? error) async {
    state = state.updateTransfer(sessionId, (t) => t.fileDone(fileId, error));

    final transfer = state.transfer(sessionId);
    final incoming = _incoming[sessionId];
    final file = transfer?.files[fileId]?.file;
    final target = incoming?.targets[fileId];
    if (error != null || transfer == null || !transfer.incoming || incoming == null || file == null || target == null) {
      return;
    }

    incoming.activeFileMoves++;
    try {
      String? path = target.displayPath;
      var savedToGallery = false;
      if (incoming.saveToGallery && (file.fileType == FileType.image || file.fileType == FileType.video)) {
        (savedToGallery, path) = await saveCachedFileToGallery(
          cachedPath: target.displayPath,
          destinationDirectory: incoming.destination,
          fileName: file.fileName,
          isImage: file.fileType == FileType.image,
          createdDirectories: incoming.createdDirectories,
        );
      }

      await ref
          .redux(receiveHistoryProvider)
          .dispatchAsync(
            AddHistoryEntryAction(
              entryId: _uuid.v4(),
              fileName: file.fileName,
              fileType: file.fileType,
              path: path,
              savedToGallery: savedToGallery,
              isMessage: false,
              fileSize: file.size,
              senderAlias: transfer.peerName,
              timestamp: DateTime.now().toUtc(),
            ),
          );
    } catch (e, st) {
      _logger.severe('Failed to finish a received file', e, st);
      state = state.updateTransfer(sessionId, (t) => t.fileDone(fileId, e.humanErrorMessage));
    } finally {
      incoming.activeFileMoves--;
      if (incoming.ended && incoming.activeFileMoves == 0) {
        _incoming.remove(sessionId);
      }
    }
  }
}
