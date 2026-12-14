import 'dart:async';
import 'dart:convert';
import 'dart:math';
import 'dart:typed_data';

/// A connection to a device in Bluetooth range which carries small messages.
abstract class NearbyLink {
  /// Done when the connection is gone.
  Stream<Map<String, Object?>> get messages;

  Future<void> send(Map<String, Object?> message);
}

/// Finds devices in Bluetooth range.
abstract class NearbyTransport {
  Stream<NearbyLink> get links;

  Future<void> start();
}

/// Splits messages into packets of at most [maxLength] bytes and puts received ones together.
/// The first byte of a packet tells whether it is the last one of a message.
class FramedLink implements NearbyLink {
  static const _maxMessageLength = 16 * 1024;

  final int maxLength;
  final Future<void> Function(Uint8List packet) _write;

  // Not a broadcast stream, so nothing gets lost before the listener is there.
  final _messages = StreamController<Map<String, Object?>>();
  final _buffer = BytesBuilder(copy: false);
  Future<void> _sending = Future.value();

  FramedLink({required this.maxLength, required Future<void> Function(Uint8List packet) write}) : _write = write;

  @override
  Stream<Map<String, Object?>> get messages => _messages.stream;

  /// One message after the other, otherwise their packets would mix.
  @override
  Future<void> send(Map<String, Object?> message) {
    final result = _sending.then((_) async {
      final bytes = utf8.encode(jsonEncode(message));
      final payload = maxLength - 1;
      for (var start = 0; start < bytes.length; start += payload) {
        final end = min(start + payload, bytes.length);
        await _write(Uint8List.fromList([end == bytes.length ? 1 : 0, ...bytes.sublist(start, end)]));
      }
    });
    _sending = result.catchError((_) {});
    return result;
  }

  void receive(Uint8List packet) {
    if (packet.isEmpty || _messages.isClosed) {
      return;
    }
    _buffer.add(Uint8List.sublistView(packet, 1));
    if (_buffer.length > _maxMessageLength) {
      _buffer.clear();
      return;
    }
    if (packet[0] != 1) {
      return;
    }
    try {
      final message = jsonDecode(utf8.decode(_buffer.takeBytes()));
      if (message is Map<String, Object?>) {
        _messages.add(message);
      }
    } on FormatException {
      // Not one of ours.
    }
  }

  void close() {
    if (!_messages.isClosed) {
      unawaited(_messages.close());
    }
  }
}
