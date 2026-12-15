import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:localsend_app/config/theme.dart';
import 'package:localsend_app/gen/strings.g.dart';
import 'package:localsend_app/provider/network/nearby_connection_provider.dart';
import 'package:localsend_app/widget/responsive_list_view.dart';
import 'package:pretty_qr_code/pretty_qr_code.dart';
import 'package:refena_flutter/refena_flutter.dart';

/// A hotspot for devices which do not find each other on their own. It stays when the page is closed.
class HotspotPage extends StatelessWidget {
  const HotspotPage();

  @override
  Widget build(BuildContext context) {
    final state = context.watch(nearbyConnectionProvider);
    final hotspot = state.hotspot;
    final warning = TextStyle(color: Theme.of(context).colorScheme.warning);

    return Scaffold(
      appBar: AppBar(title: Text(t.hotspotPage.title)),
      body: ResponsiveListView(
        padding: const EdgeInsets.all(15),
        children: [
          if (hotspot != null) ...[
            _HotspotCode(hotspot),
            const SizedBox(height: 15),
            Text(t.hotspotPage.joinHint, textAlign: TextAlign.center),
            if (hotspot.firewallCommand != null) ...[
              const SizedBox(height: 15),
              Text(t.hotspotPage.firewall, style: warning, textAlign: TextAlign.center),
              SelectableText(
                hotspot.firewallCommand!,
                textAlign: TextAlign.center,
                style: const TextStyle(fontFamily: 'monospace'),
              ),
            ],
            const SizedBox(height: 15),
            Center(
              child: FilledButton.icon(
                onPressed: () async => context.ref.notifier(nearbyConnectionProvider).stopHotspot(),
                icon: const Icon(Icons.stop),
                label: Text(t.hotspotPage.stop),
              ),
            ),
          ] else if (!state.canHost)
            Text(t.hotspotPage.manual, textAlign: TextAlign.center)
          else ...[
            Text(t.hotspotPage.intro, textAlign: TextAlign.center),
            if (state.hotspotError != null) ...[
              const SizedBox(height: 15),
              Text(
                state.hotspotError!.error == NearbyError.permissionDenied
                    ? t.nearbyConnection.errorPermission
                    : [t.hotspotPage.failed, ?state.hotspotError!.detail].join('\n'),
                style: warning,
                textAlign: TextAlign.center,
              ),
            ],
            const SizedBox(height: 15),
            if (state.creatingHotspot) ...[
              const Center(child: CircularProgressIndicator()),
              const SizedBox(height: 10),
              Text(t.hotspotPage.creating, textAlign: TextAlign.center),
            ] else
              Center(
                child: FilledButton.icon(
                  onPressed: () async => context.ref.notifier(nearbyConnectionProvider).createHotspot(),
                  icon: const Icon(Icons.wifi_tethering),
                  label: Text(t.hotspotPage.create),
                ),
              ),
          ],
        ],
      ),
    );
  }
}

class _HotspotCode extends StatelessWidget {
  final NearbyHotspot hotspot;

  const _HotspotCode(this.hotspot);

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        Container(
          width: 220,
          height: 220,
          padding: const EdgeInsets.all(10),
          color: Colors.white,
          child: PrettyQrView.data(
            data: wifiQrCode(hotspot),
            decoration: const PrettyQrDecoration(shape: PrettyQrSmoothSymbol(roundFactor: 0, color: Colors.black)),
          ),
        ),
        const SizedBox(height: 10),
        SelectableText('${t.hotspotPage.name}: ${hotspot.ssid}', textAlign: TextAlign.center),
        SelectableText('${t.hotspotPage.password}: ${hotspot.password}', textAlign: TextAlign.center),
        TextButton.icon(
          onPressed: () async => Clipboard.setData(ClipboardData(text: hotspot.password)),
          icon: const Icon(Icons.copy),
          label: Text(t.general.copy),
        ),
      ],
    );
  }
}

/// The QR code format phone cameras understand.
@visibleForTesting
String wifiQrCode(NearbyHotspot hotspot) {
  String escape(String value) => value.replaceAllMapped(RegExp(r'[\\;,:"]'), (match) => '\\${match[0]}');
  return 'WIFI:T:${hotspot.password.isEmpty ? 'nopass' : 'WPA'};S:${escape(hotspot.ssid)};P:${escape(hotspot.password)};;';
}
