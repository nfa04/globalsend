import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:localsend_app/gen/strings.g.dart';
import 'package:localsend_app/pages/hotspot_page.dart';
import 'package:localsend_app/provider/network/nearby_connection_provider.dart';
import 'package:refena_flutter/refena_flutter.dart';

Future<void> _pump(WidgetTester tester, NearbyState state) async {
  await tester.pumpWidget(
    RefenaScope(
      overrides: [nearbyConnectionProvider.overrideWithNotifier((ref) => _FakeController(state))],
      child: TranslationProvider(child: const MaterialApp(home: HotspotPage())),
    ),
  );
}

class _FakeController extends NearbyConnectionController {
  final NearbyState initial;

  _FakeController(this.initial);

  @override
  NearbyState init() => initial;
}

void main() {
  testWidgets('offers to create a hotspot', (tester) async {
    await _pump(tester, const NearbyState(canHost: true));
    expect(find.text(t.hotspotPage.create), findsOneWidget);
    expect(find.text(t.hotspotPage.manual), findsNothing);
  });

  testWidgets('asks to turn one on by hand if this device cannot', (tester) async {
    await _pump(tester, const NearbyState());
    expect(find.text(t.hotspotPage.manual), findsOneWidget);
    expect(find.text(t.hotspotPage.create), findsNothing);
  });

  testWidgets('shows how to join a running hotspot', (tester) async {
    const hotspot = NearbyHotspot(ssid: 'GlobalSend-abcd', password: 'secret', firewallCommand: 'open-the-port');
    await _pump(tester, const NearbyState(canHost: true, hotspot: hotspot));
    expect(find.text('${t.hotspotPage.password}: secret'), findsOneWidget);
    expect(find.text('open-the-port'), findsOneWidget);
    expect(find.text(t.hotspotPage.stop), findsOneWidget);
  });

  testWidgets('shows permission hint on permissionDenied error', (tester) async {
    await _pump(
      tester,
      const NearbyState(
        canHost: true,
        hotspotError: NearbyException(NearbyError.permissionDenied, 'missing permission'),
      ),
    );
    expect(find.text(t.nearbyConnection.errorPermission), findsOneWidget);
    expect(find.textContaining(t.hotspotPage.failed), findsNothing);
  });

  test('escapes the Wi-Fi code', () {
    expect(wifiQrCode(const NearbyHotspot(ssid: 'My;Net', password: r'a:b\c')), r'WIFI:T:WPA;S:My\;Net;P:a\:b\\c;;');
    expect(wifiQrCode(const NearbyHotspot(ssid: 'Open', password: '')), 'WIFI:T:nopass;S:Open;P:;;');
  });
}
