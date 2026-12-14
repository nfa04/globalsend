import 'dart:typed_data';

import 'package:localsend_app/model/hotspot_credentials.dart';
import 'package:localsend_app/model/nearby_info.dart';
import 'package:localsend_app/provider/network/nearby_connection_provider.dart';
import 'package:localsend_app/provider/network/nearby_environment.dart';
import 'package:localsend_app/util/native/hotspot/hotspot_driver.dart';
import 'package:localsend_app/util/native/nearby/nearby_link.dart';
import 'package:localsend_isolates/model/device.dart';
import 'package:refena_flutter/refena_flutter.dart';
import 'package:test/test.dart';

/// Which hotspot every device is on.
class _Air {
  final Map<String, String> networks = {};
}

class _Driver implements HotspotDriver {
  final _Air air;
  final String id;
  @override
  final bool canHost;
  bool failHost = false;
  final log = <String>[];

  _Driver(this.air, this.id, {required this.canHost});

  @override
  bool get canJoin => true;

  @override
  Future<HostedHotspot> start({required int port}) async {
    log.add('start');
    if (failHost) {
      throw const HotspotException(HotspotError.failed);
    }
    air.networks[id] = 'net-$id';
    return HostedHotspot(HotspotCredentials(ssid: 'net-$id', password: 'password123'));
  }

  @override
  Future<void> stop() async {
    log.add('stop');
    air.networks.remove(id);
  }

  @override
  Future<void> join(HotspotCredentials credentials) async {
    log.add('join');
    air.networks[id] = credentials.ssid;
  }

  @override
  Future<void> leave() async {
    log.add('leave');
    air.networks.remove(id);
  }
}

class _Environment extends NearbyEnvironment {
  final _Air air;
  final String id;
  final DeviceType type;
  final _Driver driver;
  bool accept = true;
  int asked = 0;
  bool active = false;

  _Environment(this.air, this.id, this.type, this.driver);

  @override
  Duration get retryDelay => Duration.zero;

  @override
  Future<NearbyInfo> self() async => NearbyInfo(
    fingerprint: id,
    alias: id,
    deviceModel: null,
    deviceType: type,
    port: 53317,
    https: true,
    canHost: driver.canHost,
    ips: await localIps(),
  );

  @override
  Future<List<String>> localIps() async => air.networks.containsKey(id) ? ['${air.networks[id]}/$id'] : [];

  @override
  Future<Device?> probe(NearbyInfo peer, List<String> ips) async {
    final network = air.networks[id];
    final reachable = network != null && air.networks[peer.fingerprint] == network && ips.contains('$network/${peer.fingerprint}');
    return reachable ? peer.toDevice() : null;
  }

  @override
  Future<bool> confirm(NearbyInfo peer) async {
    asked++;
    return accept;
  }

  @override
  bool transferActive(String fingerprint) => active;

  @override
  Future<void> networkChanged() async {}
}

/// The two ends of one connection, with small packets like Bluetooth.
(FramedLink, FramedLink) _linkPair() {
  late final FramedLink a, b;
  a = FramedLink(maxLength: 20, write: (packet) async => b.receive(packet));
  b = FramedLink(maxLength: 20, write: (packet) async => a.receive(packet));
  return (a, b);
}

class _Transport implements NearbyTransport {
  final NearbyLink link;
  _Transport(this.link);

  @override
  Stream<NearbyLink> get links => Stream.value(link);

  @override
  Future<void> start() async {}
}

class _Device {
  final _Driver driver;
  final _Environment env;
  final RefenaContainer container;

  _Device(this.driver, this.env, this.container);

  NearbyConnectionController get controller => container.notifier(nearbyConnectionProvider);

  NearbyState get state => container.read(nearbyConnectionProvider);
}

_Device _device(_Air air, String id, NearbyLink link, {DeviceType type = DeviceType.mobile, bool canHost = true}) {
  final driver = _Driver(air, id, canHost: canHost);
  final env = _Environment(air, id, type, driver);
  final container = RefenaContainer(
    overrides: [
      hotspotDriverProvider.overrideWithValue(driver),
      nearbyEnvironmentProvider.overrideWithValue(env),
      nearbyTransportProvider.overrideWithValue(_Transport(link)),
    ],
  );
  return _Device(driver, env, container);
}

Future<(_Device, _Device)> _pair({
  DeviceType typeA = DeviceType.mobile,
  DeviceType typeB = DeviceType.mobile,
  bool canHostA = true,
  bool canHostB = true,
}) async {
  final air = _Air();
  final (linkA, linkB) = _linkPair();
  final a = _device(air, 'a', linkA, type: typeA, canHost: canHostA);
  final b = _device(air, 'b', linkB, type: typeB, canHost: canHostB);
  await a.controller.start();
  await b.controller.start();
  await pumpEventQueue();
  return (a, b);
}

void main() {
  test('a long message survives being split into packets', () async {
    final (a, b) = _linkPair();
    final message = {'t': 'hello', 'alias': 'Ünïcode ' * 40};
    await a.send(message);
    expect(await b.messages.first, message);
  });

  test('ignores packets which are not messages', () async {
    final (a, b) = _linkPair();
    b.receive(Uint8List.fromList([1, 0xff, 0x00]));
    await a.send({'t': 'bye'});
    expect(await b.messages.first, {'t': 'bye'});
  });

  test('devices learn about each other', () async {
    final (a, b) = await _pair();
    expect(a.state.peers.keys, ['b']);
    expect(b.state.peers.keys, ['a']);
  });

  test('asks the other user and uses the hotspot of the computer', () async {
    final (a, b) = await _pair(typeB: DeviceType.desktop);

    final device = await a.controller.connect('b');

    expect(device.fingerprint, 'b');
    expect(b.env.asked, 1);
    expect(b.driver.log, ['start']);
    expect(a.driver.log, ['join']);
    expect(a.state.connection?.phase, NearbyPhase.connected);
  });

  test('a device which cannot create a hotspot joins the other one', () async {
    final (a, b) = await _pair(canHostA: false);
    await a.controller.connect('b');
    expect(a.driver.log, ['join']);
    expect(b.driver.log, ['start']);
  });

  test('tries the other side if creating the hotspot fails', () async {
    final (a, b) = await _pair(typeB: DeviceType.desktop);
    b.driver.failHost = true;

    await a.controller.connect('b');

    expect(b.driver.log, ['start', 'join']);
    expect(a.driver.log, ['start']);
  });

  test('does not touch any network if the other user declines', () async {
    final (a, b) = await _pair();
    b.env.accept = false;

    await expectLater(a.controller.connect('b'), throwsA(isA<NearbyException>().having((e) => e.error, 'error', NearbyError.declined)));

    expect(a.driver.log, isEmpty);
    expect(b.driver.log, isEmpty);
    expect(a.state.connection, null);
    expect(b.state.connection, null);
  });

  test('ignores hotspot commands of a device which was not accepted', () async {
    final air = _Air();
    final (mine, stranger) = _linkPair();
    final b = _device(air, 'b', mine);
    await b.controller.start();
    await stranger.send({'t': 'hello', ...(await _Environment(air, 'x', DeviceType.mobile, _Driver(air, 'x', canHost: true)).self()).toJson()});
    await stranger.send({'t': 'join', 'ssid': 'evil', 'password': 'password123'});
    await stranger.send({'t': 'host'});
    await pumpEventQueue();

    expect(b.driver.log, isEmpty);
  });

  test('reports that no side can create a hotspot without asking', () async {
    final (a, b) = await _pair(canHostA: false, canHostB: false);
    await expectLater(a.controller.connect('b'), throwsA(isA<NearbyException>().having((e) => e.error, 'error', NearbyError.noHost)));
    expect(b.env.asked, 0);
  });

  test('ends the connection once nothing is transferred anymore', () async {
    final (a, b) = await _pair();
    await a.controller.connect('b');

    a.env.active = true;
    for (var i = 0; i < 10; i++) {
      await a.controller.checkIdle();
    }
    expect(a.state.connection, isNotNull);

    a.env.active = false;
    for (var i = 0; i < 5; i++) {
      await a.controller.checkIdle();
    }
    await pumpEventQueue();

    expect(a.state.connection, null);
    expect(b.state.connection, null);
  });
}
