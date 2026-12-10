/**
 * Passbolt ~ Open source password manager for teams
 * Copyright (c) Passbolt SA (https://www.passbolt.com)
 *
 * Licensed under GNU Affero General Public License version 3 of the or any later version.
 * For full copyright and license information, please see the LICENSE.txt
 * Redistributions of files must retain the above copyright notice.
 *
 * @copyright     Copyright (c) Passbolt SA (https://www.passbolt.com)
 * @license       https://opensource.org/licenses/AGPL-3.0 AGPL License
 * @link          https://www.passbolt.com Passbolt(tm)
 * @since         0.8.0
 */

/**
 * Mock Tauri runtime internals for the Jest test environment.
 *
 * @tauri-apps/api functions (listen, emit, invoke) delegate to
 * window.__TAURI_INTERNALS__ which only exists inside a Tauri webview.
 * This polyfill provides no-op stubs so IPCHandler can be instantiated
 * in tests without crashing.
 *
 * Must be imported BEFORE any code that touches @tauri-apps/api.
 */

let callbackCounter = 0;
window.__TAURI_INTERNALS__ = {
  transformCallback: jest.fn(() => callbackCounter++),
  invoke: jest.fn(() => Promise.resolve()),
  convertFileSrc: jest.fn(path => path),
};

// Jest runs in node environment — IPCHandler registers a beforeunload listener.
if (typeof window.addEventListener !== 'function') {
  window.addEventListener = jest.fn();
  window.removeEventListener = jest.fn();
}

// navigator and navigator.clipboard are undefined in node — main-workspace overrides writeText.
if (typeof navigator === 'undefined') {
  global.navigator = {};
}
if (!navigator.clipboard) {
  navigator.clipboard = {
    writeText: jest.fn(),
    readText: jest.fn(),
  };
}
