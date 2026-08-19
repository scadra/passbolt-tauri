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
 * @since         1.0.0
 */

// Import the polyfill to register its event listeners
require('./browserSecurityPolyfill');

/**
 * Helper to dispatch a keyboard event and return whether it was prevented.
 */
function dispatchKeydown(keyOptions) {
  const event = new KeyboardEvent('keydown', {
    bubbles: true,
    cancelable: true,
    ...keyOptions,
  });
  const preventDefaultSpy = jest.spyOn(event, 'preventDefault');
  window.dispatchEvent(event);
  return preventDefaultSpy.mock.calls.length > 0;
}
