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
 * @since         0.6.0
 */

import {Config} from "passbolt-browser-extension/src/all/background_page/model/config";
import DesktopSetAccountController from "../controllers/desktopSetAccountController";
import {ACCOUNT_SET_CURRENT, ensureWorkspaceAccount, waitForAccountKit} from "./workspaceAccountService";

/**
 * A port that records its listeners, so a test can deliver a message.
 */
function createPort() {
  const listeners = {};
  return {
    emit: jest.fn(),
    once: jest.fn((name, callback) => {
      listeners[name] = callback;
    }),
    deliver: (name, ...args) => listeners[name](...args),
  };
}
