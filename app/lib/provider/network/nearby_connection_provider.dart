import 'dart:async';

import 'package:localsend_app/model/hotspot_credentials.dart';
import 'package:localsend_app/model/nearby_info.dart';
import 'package:localsend_app/provider/network/nearby_environment.dart';
import 'package:localsend_app/util/native/hotspot/hotspot_driver.dart';
import 'package:localsend_app/util/native/nearby/nearby_link.dart';
import 'package:localsend_isolates/model/device.dart';
import 'package:logging/logging.dart';
import 'package:refena_flutter/refena_flutter.dart';

final _logger = Logger('Nearby');

enum NearbyError {
  /// The other user said no, or did not answer.
  declined,

  /// Connected to someone else.
  busy,

  /// Out of Bluetooth range.
  lost,

  /// Neither device can create a hotspot.
  noHost,
  permissionDenied,
  hotspot,

  /// The hotspot is there, but the devices do not reach each other over it.
  unreachable,
}

class NearbyException implements Exception {
  final NearbyError error;
  final String? detail;

  const NearbyException(this.error, [this.detail]);

  @override
  String toString() => 'NearbyException($error, $detail)';
}

enum NearbyPhase { requesting, connecting, connected }

/// The direct connection to one other device.
class NearbyConnection {
  final String fingerprint;
  final String alias;
  final NearbyPhase phase;

  /// The other device asked for it.
  final bool incoming;

  const NearbyConnection({required this.fingerprint, required this.alias, required this.phase, required this.incoming});
}

class NearbyState {
  /// Devices in Bluetooth range, by fingerprint.
  final Map<String, NearbyInfo> peers;
  final NearbyConnection? connection;

  const NearbyState({this.peers = const {}, this.connection});
}

final hotspotDriverProvider = Provider<HotspotDriver>((ref) => HotspotDriver.forThisPlatform());

final nearbyConnectionProvider = NotifierProvider<NearbyConnectionController, NearbyState>((ref) => NearbyConnectionController());

/// Removes a hotspot which would outlive the app. Set while there is one.
Future<void> Function()? hotspotCleanup;

/// Makes devices in Bluetooth range known and, without a shared network, connects them through a hotspot.
///
/// The device that wants to send asks over Bluetooth. Once the other user agrees, one of the two creates a
/// hotspot, the other one joins it, and it is removed again after the transfer.
class NearbyConnectionController extends Notifier<NearbyState> {
  final Map<String, List<NearbyLink>> _links = {};
  final Map<NearbyLink, String> _owners = {};

  /// The answer this device is waiting for.
  ({String fingerprint, Set<String> types, Completer<Map<String, Object?>> completer})? _awaiting;

  /// Removes or leaves the hotspot this device is on because of this controller.
  Future<void> Function()? _cleanup;

  Timer? _watch;
  int _idle = 0;
  bool _transferred = false;
  bool _started = false;

  @override
  NearbyState init() => const NearbyState();

  NearbyEnvironment get _env => ref.read(nearbyEnvironmentProvider);

  HotspotDriver get _driver => ref.read(hotspotDriverProvider);

  Future<void> start() async {
    final transport = ref.read(nearbyTransportProvider);
    if (transport == null || _started) {
      return;
    }
    _started = true;
    transport.links.listen(_onLink);
    await transport.start();
  }

  /// Returns the device with an address files can be sent to, connecting to it first if needed.
  Future<Device> connect(String fingerprint) async {
    final current = state.connection;
    if (current != null && (current.fingerprint != fingerprint || current.phase != NearbyPhase.connected)) {
      throw const NearbyException(NearbyError.busy);
    }

    var peer = _peer(fingerprint);

    // Maybe there is a shared network already. The addresses may have changed since the introduction.
    try {
      await _request(fingerprint, {'t': 'refresh'}, {'hello'}, const Duration(seconds: 5));
      peer = _peer(fingerprint);
    } on NearbyException catch (e) {
      _logger.info('No current addresses', e);
    }
    final direct = await _env.probe(peer, peer.ips);
    if (direct != null) {
      _idle = 0;
      return direct;
    }

    if (current != null) {
      // The connection does not work anymore.
      await disconnect();
    }

    final self = await _env.self();
    if (!self.canHost && !peer.canHost) {
      throw const NearbyException(NearbyError.noHost);
    }

    state = _withConnection(NearbyConnection(fingerprint: fingerprint, alias: peer.alias, phase: NearbyPhase.requesting, incoming: false));
    try {
      final answer = await _request(fingerprint, {'t': 'connect'}, {'accept', 'decline', 'busy'}, const Duration(seconds: 60));
      if (answer['t'] != 'accept') {
        throw NearbyException(answer['t'] == 'busy' ? NearbyError.busy : NearbyError.declined);
      }
      _setPhase(NearbyPhase.connecting);

      NearbyException? failure;
      for (final selfHosts in _hostOrder(self, peer)) {
        try {
          final device = selfHosts ? await _connectAsHost(peer) : await _connectAsGuest(peer);
          _setPhase(NearbyPhase.connected);
          _startWatching();
          return device;
        } on NearbyException catch (e) {
          _logger.warning('Connecting failed, ${selfHosts ? 'this' : 'the other'} device hosting', e);
          failure = e;
          await _releaseHotspot();
        }
      }
      throw failure!;
    } catch (_) {
      await disconnect();
      rethrow;
    }
  }

  /// Ends the connection and removes or leaves the hotspot.
  Future<void> disconnect({bool notify = true}) async {
    final connection = state.connection;
    if (connection == null) {
      return;
    }
    state = _withConnection(null);
    _watch?.cancel();
    _watch = null;
    _awaiting?.completer.completeError(const NearbyException(NearbyError.lost));
    _awaiting = null;
    if (notify) {
      unawaited(_send(connection.fingerprint, {'t': 'bye'}).catchError((_) {}));
    }
    await _releaseHotspot();
  }

  /// Called regularly while connected. Ends the connection once nothing is being transferred anymore.
  Future<void> checkIdle() async {
    final connection = state.connection;
    if (connection == null) {
      return;
    }
    if (_env.transferActive(connection.fingerprint)) {
      _transferred = true;
      _idle = 0;
      return;
    }
    _idle++;
    // The device which asked ends it. The other one only gives up if that does not arrive.
    final limit = !connection.incoming ? 5 : (_transferred ? 30 : 90);
    if (_idle >= limit) {
      await disconnect();
    }
  }

  /// Which side tries to create the hotspot, best first. Computers are more reliable at it than phones.
  List<bool> _hostOrder(NearbyInfo self, NearbyInfo peer) {
    int rank(NearbyInfo info) => info.deviceType == DeviceType.desktop ? 1 : 0;
    return [
      if (self.canHost) true,
      if (peer.canHost) false,
    ]..sort((a, b) => rank(b ? self : peer) - rank(a ? self : peer));
  }

  Future<Device> _connectAsHost(NearbyInfo peer) async {
    final hosted = await _startHotspot();
    final answer = await _request(
      peer.fingerprint,
      {'t': 'join', 'ssid': hosted.hotspot.credentials.ssid, 'password': hosted.hotspot.credentials.password},
      {'joined', 'failed'},
      const Duration(seconds: 90),
    );
    if (answer['t'] == 'failed') {
      throw _failure(answer);
    }
    return _probeRepeatedly(peer, NearbyInfo.stringList(answer['ips']));
  }

  Future<Device> _connectAsGuest(NearbyInfo peer) async {
    final answer = await _request(peer.fingerprint, {'t': 'host'}, {'hosting', 'failed'}, const Duration(seconds: 60));
    if (answer case {'t': 'hosting', 'ssid': final String ssid, 'password': final String password}) {
      await _joinHotspot(HotspotCredentials(ssid: ssid, password: password));
      try {
        return await _probeRepeatedly(peer, NearbyInfo.stringList(answer['ips']));
      } on NearbyException catch (e) {
        final firewall = answer['firewall'];
        throw firewall is String ? NearbyException(e.error, firewall) : e;
      }
    }
    throw _failure(answer);
  }

  Future<({HostedHotspot hotspot, List<String> ips})> _startHotspot() async {
    final previous = (await _env.localIps()).toSet();
    final HostedHotspot hotspot;
    try {
      hotspot = await _driver.start(port: (await _env.self()).port);
    } on HotspotException catch (e) {
      throw _fromHotspot(e);
    }
    _holdHotspot(_driver.stop);
    return (hotspot: hotspot, ips: await _newIps(previous));
  }

  /// Returns the addresses of this device on the joined network.
  Future<List<String>> _joinHotspot(HotspotCredentials credentials) async {
    final previous = (await _env.localIps()).toSet();
    try {
      await _driver.join(credentials);
    } on HotspotException catch (e) {
      throw _fromHotspot(e);
    }
    _holdHotspot(_driver.leave);
    return _newIps(previous);
  }

  /// Getting an address takes a moment.
  Future<List<String>> _newIps(Set<String> previous) async {
    var ips = <String>[];
    for (var i = 0; i < 10; i++) {
      ips = await _env.localIps();
      final added = ips.where((ip) => !previous.contains(ip)).toList();
      if (added.isNotEmpty) {
        return added;
      }
      await Future.delayed(_env.retryDelay);
    }
    return ips;
  }

  Future<Device> _probeRepeatedly(NearbyInfo peer, List<String> ips) async {
    for (var i = 0; i < 15 && state.connection != null; i++) {
      final device = await _env.probe(peer, ips);
      if (device != null) {
        return device;
      }
      await Future.delayed(_env.retryDelay);
    }
    throw const NearbyException(NearbyError.unreachable);
  }

  void _holdHotspot(Future<void> Function() cleanup) {
    _cleanup = cleanup;
    // Also run when the app quits.
    hotspotCleanup = cleanup;
  }

  Future<void> _releaseHotspot() async {
    final cleanup = _cleanup;
    if (cleanup == null) {
      return;
    }
    _cleanup = null;
    hotspotCleanup = null;
    try {
      await cleanup();
    } catch (e) {
      _logger.warning('Could not remove the hotspot', e);
    }
    await _env.networkChanged();
  }

  void _onLink(NearbyLink link) {
    link.messages.listen(
      (message) async {
        try {
          await _onMessage(link, message);
        } catch (e, st) {
          _logger.warning('Handling a nearby message failed', e, st);
        }
      },
      onDone: () async => await _onLinkClosed(link),
    );
    unawaited(_introduce(link));
  }

  Future<void> _introduce(NearbyLink link) async {
    try {
      await link.send({'t': 'hello', ...(await _env.self()).toJson()});
    } catch (e) {
      _logger.info('Could not introduce this device', e);
    }
  }

  Future<void> _onMessage(NearbyLink link, Map<String, Object?> message) async {
    final type = message['t'];
    if (type == 'hello') {
      final info = NearbyInfo.tryFromJson(message);
      if (info == null) {
        return;
      }
      _owners[link] = info.fingerprint;
      final links = _links.putIfAbsent(info.fingerprint, () => []);
      if (!links.contains(link)) {
        links.add(link);
      }
      state = NearbyState(peers: {...state.peers, info.fingerprint: info}, connection: state.connection);
      _complete(info.fingerprint, message);
      return;
    }

    final fingerprint = _owners[link];
    if (fingerprint == null) {
      return;
    }

    // Only a connection the user agreed to may change the network of this device.
    final accepted = switch (state.connection) {
      final c? => c.incoming && c.fingerprint == fingerprint && c.phase != NearbyPhase.requesting,
      null => false,
    };

    switch (type) {
      case 'refresh':
        await _introduce(link);
      case 'connect':
        await _onRequest(fingerprint);
      case 'host' when accepted:
        try {
          // Left over from a failed attempt the other way around.
          await _releaseHotspot();
          final hosted = await _startHotspot();
          _setPhase(NearbyPhase.connected);
          await _send(fingerprint, {
            't': 'hosting',
            'ssid': hosted.hotspot.credentials.ssid,
            'password': hosted.hotspot.credentials.password,
            'ips': hosted.ips,
            'firewall': hosted.hotspot.firewallCommand,
          });
        } on NearbyException catch (e) {
          await _send(fingerprint, {'t': 'failed', 'error': e.error.name, 'detail': e.detail});
        }
      case 'join' when accepted:
        if (message case {'ssid': final String ssid, 'password': final String password}) {
          try {
            await _releaseHotspot();
            final ips = await _joinHotspot(HotspotCredentials(ssid: ssid, password: password));
            _setPhase(NearbyPhase.connected);
            await _send(fingerprint, {'t': 'joined', 'ips': ips});
          } on NearbyException catch (e) {
            await _send(fingerprint, {'t': 'failed', 'error': e.error.name, 'detail': e.detail});
          }
        }
      case 'bye':
        if (state.connection?.fingerprint == fingerprint) {
          await disconnect(notify: false);
        }
      default:
        _complete(fingerprint, message);
    }
  }

  Future<void> _onRequest(String fingerprint) async {
    final peer = state.peers[fingerprint];
    if (peer == null) {
      return;
    }
    if (state.connection != null) {
      await _send(fingerprint, {'t': 'busy'});
      return;
    }
    final request = NearbyConnection(fingerprint: fingerprint, alias: peer.alias, phase: NearbyPhase.requesting, incoming: true);
    state = _withConnection(request);

    final accepted = await _env.confirm(peer);
    // Withdrawn in the meantime.
    if (!identical(state.connection, request)) {
      return;
    }
    if (!accepted) {
      state = _withConnection(null);
      await _send(fingerprint, {'t': 'decline'});
      return;
    }
    _setPhase(NearbyPhase.connecting);
    _startWatching();
    await _send(fingerprint, {'t': 'accept'});
  }

  Future<void> _onLinkClosed(NearbyLink link) async {
    final fingerprint = _owners.remove(link);
    if (fingerprint == null) {
      return;
    }
    final links = _links[fingerprint];
    links?.remove(link);
    if (links != null && links.isNotEmpty) {
      return;
    }
    _links.remove(fingerprint);
    state = NearbyState(peers: {...state.peers}..remove(fingerprint), connection: state.connection);

    // A transfer over an established hotspot does not need Bluetooth.
    final connection = state.connection;
    if (connection != null && connection.fingerprint == fingerprint && connection.phase != NearbyPhase.connected) {
      await disconnect(notify: false);
    }
  }

  Future<void> _send(String fingerprint, Map<String, Object?> message) async {
    final links = _links[fingerprint];
    if (links == null || links.isEmpty) {
      throw const NearbyException(NearbyError.lost);
    }
    try {
      await links.last.send(message);
    } catch (e) {
      throw NearbyException(NearbyError.lost, e.toString());
    }
  }

  Future<Map<String, Object?>> _request(String fingerprint, Map<String, Object?> message, Set<String> types, Duration timeout) async {
    final completer = Completer<Map<String, Object?>>();
    // The connection may end while the message is still being sent.
    completer.future.ignore();
    _awaiting = (fingerprint: fingerprint, types: types, completer: completer);
    try {
      await _send(fingerprint, message);
      return await completer.future.timeout(
        timeout,
        onTimeout: () => throw NearbyException(message['t'] == 'connect' ? NearbyError.declined : NearbyError.lost),
      );
    } finally {
      if (identical(_awaiting?.completer, completer)) {
        _awaiting = null;
      }
    }
  }

  void _complete(String fingerprint, Map<String, Object?> message) {
    final awaiting = _awaiting;
    if (awaiting == null || awaiting.fingerprint != fingerprint || !awaiting.types.contains(message['t'])) {
      return;
    }
    _awaiting = null;
    awaiting.completer.complete(message);
  }

  NearbyInfo _peer(String fingerprint) => state.peers[fingerprint] ?? (throw const NearbyException(NearbyError.lost));

  void _startWatching() {
    _idle = 0;
    _transferred = false;
    _watch?.cancel();
    _watch = Timer.periodic(const Duration(seconds: 2), (_) async => await checkIdle());
  }

  void _setPhase(NearbyPhase phase) {
    final connection = state.connection;
    if (connection == null) {
      // Cancelled while an operation was running.
      return;
    }
    state = _withConnection(
      NearbyConnection(fingerprint: connection.fingerprint, alias: connection.alias, phase: phase, incoming: connection.incoming),
    );
  }

  NearbyState _withConnection(NearbyConnection? connection) => NearbyState(peers: state.peers, connection: connection);

  NearbyException _failure(Map<String, Object?> answer) {
    final detail = answer['detail'];
    return NearbyException(NearbyError.values.asNameMap()[answer['error']] ?? NearbyError.hotspot, detail is String ? detail : null);
  }

  NearbyException _fromHotspot(HotspotException e) =>
      NearbyException(e.error == HotspotError.permissionDenied ? NearbyError.permissionDenied : NearbyError.hotspot, e.detail);
}
