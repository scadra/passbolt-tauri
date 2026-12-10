// Passbolt ~ Open source password manager for teams
// Copyright (c) Passbolt SA (https://www.passbolt.com)
//
// Licensed under GNU Affero General Public License version 3 of the or any later version.
// For full copyright and license information, please see the LICENSE.txt
// Redistributions of files must retain the above copyright notice.
//
// @copyright     Copyright (c) Passbolt SA (https://www.passbolt.com)
// @license       https://opensource.org/licenses/AGPL-3.0 AGPL License
// @link          https://www.passbolt.com Passbolt(tm)
// @since         0.1.0

//! URL helpers that bridge our internal `passbolt://` scheme to Tauri's
//! typed `WebviewUrl` variants.

/// Map a `passbolt://` internal URL to the right `tauri::WebviewUrl` variant
/// per platform.
///
/// Windows routes through `External` (HTTPS-mapped via `config::to_navigation_url`)
/// because WebView2 maps custom protocols to HTTPS — the custom scheme handler
/// still intercepts the request server-side. macOS/Linux use the
/// `CustomProtocol` variant directly because WKWebView / WebKitGTK handle the
/// custom scheme natively.
pub fn to_webview_url(url: &str) -> tauri::WebviewUrl {
    #[cfg(target_os = "windows")]
    {
        tauri::WebviewUrl::External(crate::config::to_navigation_url(url).parse().unwrap())
    }
    #[cfg(not(target_os = "windows"))]
    {
        tauri::WebviewUrl::CustomProtocol(url.parse().unwrap())
    }
}
