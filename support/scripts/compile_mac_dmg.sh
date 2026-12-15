# Prerequisite:
# - brew install create-dmg

VERSION=$(sed -n 's/^version: \([0-9]*\.[0-9]*\.[0-9]*\).*/\1/p' app/pubspec.yaml)
DMG="GlobalSend-$VERSION.dmg"

cd app
fvm flutter clean
fvm flutter pub get
fvm flutter build macos

# sign the app
echo
echo "Signing the app..."
echo
SIGN_ID="${SIGN_ID:?Set SIGN_ID to the Developer ID Application identity}"
codesign --deep --force --verbose --options runtime --preserve-metadata=entitlements --sign "$SIGN_ID" build/macos/Build/Products/Release/GlobalSend.app

# create dmg
# brew install create-dmg
echo
echo "Creating dmg..."
echo
rm -f "$DMG"
create-dmg \
  --volname "GlobalSend" \
  --window-size 500 300 \
  --background "../support/build/dmg/background.png" \
  --icon GlobalSend.app 130 110 \
  --app-drop-link 360 110 \
  "$DMG" \
  build/macos/Build/Products/Release/GlobalSend.app

# sign the dmg
echo
echo "Signing the dmg..."
echo
codesign --force --verbose --sign "$SIGN_ID" "$DMG"

# send to apple for notarization
DEV_EMAIL="${DEV_EMAIL:?Set DEV_EMAIL to the Apple Developer account email}"
APP_PASSWORD="${APP_PASSWORD:?Set APP_PASSWORD to the app-specific password}"
TEAM_ID="${TEAM_ID:?Set TEAM_ID to the Apple Developer team ID}"

echo
echo "Sending to apple for notarization..."
echo
xcrun notarytool submit "$DMG" --wait --apple-id $DEV_EMAIL --password "$APP_PASSWORD" --team-id "$TEAM_ID"

# download notarization result and apply to the dmg
echo
echo "Run stapler..."
echo
xcrun stapler staple "$DMG"
cd ..
