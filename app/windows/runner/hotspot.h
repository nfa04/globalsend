#ifndef RUNNER_HOTSPOT_H_
#define RUNNER_HOTSPOT_H_

#include <flutter/binary_messenger.h>
#include <flutter/method_channel.h>
#include <flutter/standard_method_codec.h>

#include <memory>

// Creates a hotspot with Wi-Fi Direct, which devices without it see as a normal
// access point. Joining is done on the Dart side.
std::unique_ptr<flutter::MethodChannel<flutter::EncodableValue>>
RegisterHotspotChannel(flutter::BinaryMessenger* messenger);

#endif  // RUNNER_HOTSPOT_H_
