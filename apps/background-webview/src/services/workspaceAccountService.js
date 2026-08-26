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

export const ACCOUNT_SET_CURRENT = "passbolt.account.set-current";

/**
 * How long the workspace waits for the account kit, in milliseconds.
 * Rust sends it as soon as the IPC listener is ready, so this is generous.
 */
export const ACCOUNT_KIT_TIMEOUT = 10000;
