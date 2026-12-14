import 'dart:async';
import 'dart:io';
import 'dart:typed_data';

import 'package:bluetooth_low_energy/bluetooth_low_energy.dart';
import 'package:flutter/widgets.dart' show AppLifecycleListener;
import 'package:localsend_app/util/native/nearby/nearby_link.dart';
import 'package:logging/logging.dart';

final _logger = Logger('Nearby');

final _serviceUuid = UUID.fromString('7a2c9d14-5e3b-4f8a-9c61-2b0e6d4a8f37');
final _toPeripheralUuid = UUID.fromString('7a2c9d14-5e3b-4f8a-9c61-2b0e6d4a8f38');
final _fromPeripheralUuid = UUID.fromString('7a2c9d14-5e3b-4f8a-9c61-2b0e6d4a8f39');

/// Every device looks for others (central) and is visible to them (peripheral).
/// Linux cannot be visible, so it is only found by connecting to the others and introducing itself.
class BleNearbyTransport implements NearbyTransport {
  final _links = StreamController<NearbyLink>.broadcast();

  /// Connections this device opened, by the id of the other one. `null` while connecting.
  final Map<UUID, FramedLink?> _outgoing = {};

  /// Connections others opened to this device.
  final Map<UUID, FramedLink> _incoming = {};

  CentralManager? _central;
  bool _scanning = false;
  bool _paused = false;

  @override
  Stream<NearbyLink> get links => _links.stream;

  @override
  Future<void> start() async {
    // One after the other, both may ask for a permission.
    try {
      await _startCentral();
    } catch (e) {
      _logger.warning('Cannot look for nearby devices', e);
    }
    if (!Platform.isLinux) {
      try {
        await _startPeripheral();
      } catch (e) {
        _logger.warning('Cannot be visible to nearby devices', e);
      }
    }
    if (Platform.isAndroid || Platform.isIOS) {
      // Scanning in the background only costs battery.
      AppLifecycleListener(
        onPause: () {
          _paused = true;
          unawaited(_updateScan());
        },
        onResume: () {
          _paused = false;
          unawaited(_updateScan());
        },
      );
    }
  }

  Future<void> _startCentral() async {
    final central = _central = CentralManager();

    central.discovered.listen((event) async {
      if (event.advertisement.serviceUUIDs.contains(_serviceUuid)) {
        await _connect(central, event.peripheral);
      }
    });
    central.characteristicNotified.listen((event) {
      if (event.characteristic.uuid == _fromPeripheralUuid) {
        _outgoing[event.peripheral.uuid]?.receive(event.value);
      }
    });
    central.connectionStateChanged.listen((event) {
      if (event.state == ConnectionState.disconnected) {
        _outgoing.remove(event.peripheral.uuid)?.close();
      }
    });
    central.stateChanged.listen((event) async {
      if (event.state != BluetoothLowEnergyState.poweredOn) {
        _scanning = false;
      }
      if (event.state == BluetoothLowEnergyState.unauthorized && Platform.isAndroid) {
        await central.authorize();
      }
      await _updateScan();
    });

    if (central.state == BluetoothLowEnergyState.unauthorized && Platform.isAndroid) {
      await central.authorize();
    }
    await _updateScan();
  }

  Future<void> _updateScan() async {
    final central = _central;
    if (central == null) {
      return;
    }
    final scan = !_paused && central.state == BluetoothLowEnergyState.poweredOn;
    if (scan == _scanning) {
      return;
    }
    _scanning = scan;
    try {
      if (scan) {
        await central.startDiscovery(serviceUUIDs: [_serviceUuid]);
      } else if (central.state == BluetoothLowEnergyState.poweredOn) {
        await central.stopDiscovery();
      }
    } catch (e) {
      _logger.warning('Scanning failed', e);
    }
  }

  Future<void> _connect(CentralManager central, Peripheral peripheral) async {
    final id = peripheral.uuid;
    if (_outgoing.containsKey(id)) {
      return;
    }
    _outgoing[id] = null;
    const timeout = Duration(seconds: 15);
    try {
      await central.connect(peripheral).timeout(timeout);
      if (Platform.isAndroid) {
        await central.requestMTU(peripheral, mtu: 517).timeout(timeout).catchError((_) => 23);
      }
      final services = await central.discoverGATT(peripheral).timeout(timeout);
      final characteristics = services.firstWhere((s) => s.uuid == _serviceUuid).characteristics;
      final write = characteristics.firstWhere((c) => c.uuid == _toPeripheralUuid);
      final notify = characteristics.firstWhere((c) => c.uuid == _fromPeripheralUuid);

      var maxLength = 20;
      try {
        maxLength = await central.getMaximumWriteLength(peripheral, type: GATTCharacteristicWriteType.withResponse);
      } catch (e) {
        _logger.info('Unknown packet size, using $maxLength', e);
      }

      final link = FramedLink(
        maxLength: maxLength.clamp(20, 512),
        write: (packet) => central.writeCharacteristic(peripheral, write, value: packet, type: GATTCharacteristicWriteType.withResponse),
      );
      // Before subscribing, the other device sends right away.
      _outgoing[id] = link;
      await central.setCharacteristicNotifyState(peripheral, notify, state: true).timeout(timeout);
      _links.add(link);
    } catch (e) {
      _logger.info('Could not connect to a nearby device', e);
      _outgoing[id]?.close();
      await central.disconnect(peripheral).catchError((_) {});
      // Not again right away.
      await Future.delayed(const Duration(seconds: 10));
      _outgoing.remove(id);
    }
  }

  Future<void> _startPeripheral() async {
    final peripheral = PeripheralManager();
    final notify = GATTCharacteristic.mutable(
      uuid: _fromPeripheralUuid,
      properties: [GATTCharacteristicProperty.notify],
      permissions: [GATTCharacteristicPermission.read],
      descriptors: [],
    );
    final service = GATTService(
      uuid: _serviceUuid,
      isPrimary: true,
      includedServices: [],
      characteristics: [
        GATTCharacteristic.mutable(
          uuid: _toPeripheralUuid,
          properties: [GATTCharacteristicProperty.write],
          permissions: [GATTCharacteristicPermission.write],
          descriptors: [],
        ),
        notify,
      ],
    );

    var advertising = false;
    Future<void> advertise() async {
      if (advertising || peripheral.state != BluetoothLowEnergyState.poweredOn) {
        return;
      }
      advertising = true;
      try {
        await peripheral.removeAllServices();
        await peripheral.addService(service);
        // Windows advertises the service on its own.
        if (!Platform.isWindows) {
          await peripheral.startAdvertising(Advertisement(serviceUUIDs: [_serviceUuid]));
        }
      } catch (e) {
        advertising = false;
        _logger.warning('Advertising failed', e);
      }
    }

    void drop(UUID id) => _incoming.remove(id)?.close();

    peripheral.characteristicNotifyStateChanged.listen((event) async {
      final id = event.central.uuid;
      if (event.characteristic.uuid != _fromPeripheralUuid) {
        return;
      }
      drop(id);
      if (!event.state) {
        return;
      }
      var maxLength = 20;
      try {
        maxLength = await peripheral.getMaximumNotifyLength(event.central);
      } catch (e) {
        _logger.info('Unknown packet size, using $maxLength', e);
      }
      final link = FramedLink(
        maxLength: maxLength.clamp(20, 512),
        write: (packet) => peripheral.notifyCharacteristic(event.central, notify, value: packet),
      );
      _incoming[id] = link;
      _links.add(link);
    });
    peripheral.characteristicWriteRequested.listen((event) async {
      if (event.characteristic.uuid != _toPeripheralUuid) {
        return;
      }
      final value = Uint8List.fromList(event.request.value);
      await peripheral.respondWriteRequest(event.request);
      _incoming[event.central.uuid]?.receive(value);
    });
    if (Platform.isAndroid) {
      peripheral.connectionStateChanged.listen((event) {
        if (event.state == ConnectionState.disconnected) {
          drop(event.central.uuid);
        }
      });
    }
    peripheral.stateChanged.listen((event) async {
      if (event.state != BluetoothLowEnergyState.poweredOn) {
        advertising = false;
        _incoming.keys.toList().forEach(drop);
      }
      await advertise();
    });

    if (peripheral.state == BluetoothLowEnergyState.unauthorized && Platform.isAndroid) {
      await peripheral.authorize();
    }
    await advertise();
  }
}
