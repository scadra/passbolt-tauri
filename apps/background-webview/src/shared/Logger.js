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
 * @since         0.5.0
 */

/**
 * Logger service — gates all console output behind environment checks.
 *
 * In production builds (webpack --mode production), every method is a no-op.
 * This prevents sensitive data (IPC payloads, passphrases, private keys)
 * from leaking into system logs or Console.app in release builds.
 */
const isDebugEnabled = process.env.NODE_ENV !== 'production';

const Logger = {
  debug(...args) {
    if (isDebugEnabled) {
      console.debug('[Background]', ...args);
    }
  },

  info(...args) {
    if (isDebugEnabled) {
      console.info('[Background]', ...args);
    }
  },

  warn(...args) {
    if (isDebugEnabled) {
      console.warn('[Background]', ...args);
    }
  },

  error(...args) {
    if (isDebugEnabled) {
      console.error('[Background]', ...args);
    }
  }
};

export default Logger;
