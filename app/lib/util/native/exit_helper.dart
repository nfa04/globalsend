import 'dart:io';

import 'package:localsend_app/provider/network/nearby_connection_provider.dart';
import 'package:localsend_app/util/native/software_rendering_helper.dart';

/// Quits the app. Use this instead of [exit] so that platform-specific cleanup runs first.
Future<Never> exitApp() async {
  await hotspotCleanup?.call().timeout(const Duration(seconds: 10)).catchError((_) {});
  await releaseRenderCheck();
  exit(0);
}
