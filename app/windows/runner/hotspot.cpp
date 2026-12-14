#include "hotspot.h"

#include <windows.h>
#include <winrt/windows.devices.wifidirect.h>
#include <winrt/windows.foundation.h>
#include <winrt/windows.security.credentials.h>

#include <string>

using winrt::Windows::Devices::WiFiDirect::WiFiDirectAdvertisementPublisher;
using winrt::Windows::Devices::WiFiDirect::WiFiDirectAdvertisementPublisherStatus;
using winrt::Windows::Security::Credentials::PasswordCredential;

namespace {

// The hotspot exists as long as this object.
WiFiDirectAdvertisementPublisher publisher{nullptr};

void StopHotspot() {
  if (publisher) {
    publisher.Stop();
    publisher = nullptr;
  }
}

// Returns false if the adapter did not start the hotspot.
bool StartHotspot(const std::string& ssid, const std::string& password) {
  StopHotspot();

  publisher = WiFiDirectAdvertisementPublisher();
  auto advertisement = publisher.Advertisement();
  advertisement.IsAutonomousGroupOwnerEnabled(true);

  // Lets devices without Wi-Fi Direct connect.
  auto legacy = advertisement.LegacySettings();
  legacy.IsEnabled(true);
  legacy.Ssid(winrt::to_hstring(ssid));
  PasswordCredential credential;
  credential.Password(winrt::to_hstring(password));
  legacy.Passphrase(credential);

  publisher.Start();
  for (int i = 0; i < 60; i++) {
    const auto status = publisher.Status();
    if (status == WiFiDirectAdvertisementPublisherStatus::Started) {
      return true;
    }
    if (status == WiFiDirectAdvertisementPublisherStatus::Aborted) {
      break;
    }
    Sleep(50);
  }

  StopHotspot();
  return false;
}

}  // namespace

std::unique_ptr<flutter::MethodChannel<flutter::EncodableValue>>
RegisterHotspotChannel(flutter::BinaryMessenger* messenger) {
  auto channel =
      std::make_unique<flutter::MethodChannel<flutter::EncodableValue>>(
          messenger, "globalsend/hotspot",
          &flutter::StandardMethodCodec::GetInstance());

  channel->SetMethodCallHandler([](const auto& call, auto result) {
    try {
      if (call.method_name() == "start") {
        const auto& arguments =
            std::get<flutter::EncodableMap>(*call.arguments());
        const auto ssid = std::get<std::string>(
            arguments.at(flutter::EncodableValue("ssid")));
        const auto password = std::get<std::string>(
            arguments.at(flutter::EncodableValue("password")));
        if (!StartHotspot(ssid, password)) {
          result->Error("UNSUPPORTED", "The Wi-Fi adapter did not start it");
          return;
        }
        flutter::EncodableMap response{
            {flutter::EncodableValue("ssid"), flutter::EncodableValue(ssid)},
            {flutter::EncodableValue("password"),
             flutter::EncodableValue(password)},
        };
        result->Success(flutter::EncodableValue(response));
      } else if (call.method_name() == "stop") {
        StopHotspot();
        result->Success();
      } else {
        result->NotImplemented();
      }
    } catch (const winrt::hresult_error& e) {
      publisher = nullptr;
      result->Error("FAILED", winrt::to_string(e.message()));
    }
  });

  return channel;
}
