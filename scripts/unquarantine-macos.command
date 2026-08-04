#!/bin/bash
# Double-click to remove the macOS Gatekeeper quarantine flag from
# passbolt-desktops.app, so the unsigned build can be opened without the
# "passbolt-desktops.app is damaged and can't be opened" warning.
#
# Usage:
#   1. Place this file (.command) in the same folder as passbolt-desktops.app.
#   2. Double-click it in Finder. A Terminal window opens and runs xattr.
#   3. The .app can now be opened normally.
#
# If the .app lives elsewhere, the script falls back to a file picker.

set -u

cd "$(dirname "$0")" || exit 1

APP_NAME="passbolt-desktops.app"

if [ -d "$APP_NAME" ]; then
    APP_PATH="$(pwd)/$APP_NAME"
else
    echo "$APP_NAME not found next to this script."
    echo "Opening file picker — select the .app manually..."
    APP_PATH=$(osascript -e 'POSIX path of (choose file of type {"com.apple.application-bundle"} with prompt "Select passbolt-desktops.app")' 2>/dev/null)
    if [ -z "${APP_PATH:-}" ]; then
        echo "Cancelled."
        echo
        read -r -p "Press Enter to close..."
        exit 1
    fi
fi

echo "Removing quarantine from:"
echo "  $APP_PATH"
echo

if xattr -cr "$APP_PATH"; then
    echo "Done. You can now double-click $APP_NAME to open it."
else
    EXIT_CODE=$?
    echo
    echo "xattr failed (exit $EXIT_CODE)."
    echo "Common cause: the .app is in a TCC-protected folder (~/Downloads,"
    echo "~/Documents, ~/Desktop). Move it to /tmp or /Applications first,"
    echo "or grant Terminal 'Full Disk Access' in System Settings →"
    echo "Privacy & Security → Full Disk Access."
fi

echo
read -r -p "Press Enter to close..."
