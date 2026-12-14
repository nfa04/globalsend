import 'package:collection/collection.dart';
import 'package:localsend_app/model/persistence/my_device.dart';
import 'package:localsend_isolates/model/device.dart';

/// Coupled devices are preferably reached with the protocol for the local
/// network, which is faster than WebRTC and needs no server.

/// The discovered device that is [id], if it can be trusted to be that device:
/// only HTTPS proves a fingerprint, over HTTP it is merely claimed.
Device? findLocalDevice(Map<String, Device> nearby, String id) {
  final device = nearby[id];
  return device != null && device.https && device.ip != null ? device : null;
}

/// The coupled device that sent a request to the server for the local network.
/// [https] is whether that server runs with TLS, which proves [fingerprint].
MyDevice? findLocalSender(List<MyDevice> devices, {required bool https, required String? fingerprint}) {
  if (!https || fingerprint == null) {
    return null;
  }
  return devices.firstWhereOrNull((d) => d.id == fingerprint);
}
