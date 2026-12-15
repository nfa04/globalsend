import UIKit
import Flutter
import NetworkExtension

@main
@objc class AppDelegate: FlutterAppDelegate, FlutterImplicitEngineDelegate {
  override func application(
    _ application: UIApplication,
    didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?
  ) -> Bool {
    return super.application(application, didFinishLaunchingWithOptions: launchOptions)
  }

  func didInitializeImplicitFlutterEngine(_ engineBridge: FlutterImplicitEngineBridge) {
    let channel = FlutterMethodChannel(
        name: "ios-delegate-channel",
        binaryMessenger: engineBridge.applicationRegistrar.messenger()
    )
    channel.setMethodCallHandler { (call: FlutterMethodCall, result: @escaping FlutterResult) in
        if call.method == "isReduceMotionEnabled" {
          result(UIAccessibility.isReduceMotionEnabled)
        } else {
          result(FlutterMethodNotImplemented)
        }
    }
    registerHotspotChannel(binaryMessenger: engineBridge.applicationRegistrar.messenger())
    GeneratedPluginRegistrant.register(with: engineBridge.pluginRegistry)
  }

  private var joinedSsid: String?
  private var joinGeneration: UInt64 = 0

  /// Joins the hotspot of another device. Apps cannot create a hotspot on iOS.
  private func registerHotspotChannel(binaryMessenger: FlutterBinaryMessenger) {
    let channel = FlutterMethodChannel(name: "globalsend/hotspot", binaryMessenger: binaryMessenger)
    channel.setMethodCallHandler { [weak self] (call: FlutterMethodCall, result: @escaping FlutterResult) in
      guard let self else {
        result(FlutterError(code: "FAILED", message: "AppDelegate deallocated", details: nil))
        return
      }
      switch call.method {
      case "join":
        guard let arguments = call.arguments as? [String: String], let ssid = arguments["ssid"], let password = arguments["password"] else {
          result(FlutterError(code: "FAILED", message: "Invalid arguments", details: nil))
          return
        }
        if let previous = self.joinedSsid {
          NEHotspotConfigurationManager.shared.removeConfiguration(forSSID: previous)
          self.joinedSsid = nil
        }
        self.joinGeneration &+= 1
        let generation = self.joinGeneration
        let configuration = password.isEmpty
            ? NEHotspotConfiguration(ssid: ssid)
            : NEHotspotConfiguration(ssid: ssid, passphrase: password, isWEP: false)
        configuration.joinOnce = true
        NEHotspotConfigurationManager.shared.apply(configuration) { [weak self] error in
          DispatchQueue.main.async {
            guard let self, self.joinGeneration == generation else {
              NEHotspotConfigurationManager.shared.removeConfiguration(forSSID: ssid)
              result(FlutterError(code: "FAILED", message: "Cancelled", details: nil))
              return
            }
            if let error = error as NSError?,
               !(error.domain == NEHotspotConfigurationErrorDomain && error.code == NEHotspotConfigurationError.alreadyAssociated.rawValue) {
              result(FlutterError(code: "FAILED", message: error.localizedDescription, details: nil))
            } else {
              self.joinedSsid = ssid
              result(nil)
            }
          }
        }
      case "leave":
        self.joinGeneration &+= 1
        if let ssid = self.joinedSsid {
          NEHotspotConfigurationManager.shared.removeConfiguration(forSSID: ssid)
          self.joinedSsid = nil
        }
        result(nil)
      default:
        result(FlutterMethodNotImplemented)
      }
    }
  }
}
