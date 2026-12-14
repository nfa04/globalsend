import 'package:flutter/material.dart';
import 'package:flutter_zxing/flutter_zxing.dart';
import 'package:localsend_app/gen/strings.g.dart';
import 'package:routerino/routerino.dart';

/// Scans the QR code of another device and returns its content.
class MyDevicesScanPage extends StatefulWidget {
  const MyDevicesScanPage();

  @override
  State<MyDevicesScanPage> createState() => _MyDevicesScanPageState();
}

class _MyDevicesScanPageState extends State<MyDevicesScanPage> {
  bool _scanned = false;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: Text(t.myDevicesTab.scanCode)),
      body: ReaderWidget(
        showGallery: false,
        onScan: (code) {
          final text = code.text;
          if (!_scanned && text != null && text.startsWith('LSMD1.')) {
            _scanned = true;
            context.pop(text);
          }
        },
      ),
    );
  }
}
