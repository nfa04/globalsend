/// Name and password of a hotspot.
class HotspotCredentials {
  final String ssid;

  /// Empty for an open network.
  final String password;

  const HotspotCredentials({required this.ssid, required this.password});

  @override
  bool operator ==(Object other) => other is HotspotCredentials && other.ssid == ssid && other.password == password;

  @override
  int get hashCode => Object.hash(ssid, password);

  @override
  String toString() => 'HotspotCredentials($ssid)';
}
