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

/**
 * Listen for the account kit Rust sends when the background is ready to
 * receive messages.
 *
 * Call it before anything is awaited: the account kit is sent once, right
 * after the IPC listener starts, and a message nobody listens to is lost.
 *
 * @param {IPCHandler} port The port of the background
 * @returns {Promise<{requestId: string, accountKit: object}>}
 */
export function waitForAccountKit(port) {
  return new Promise(resolve => {
    port.once(ACCOUNT_SET_CURRENT, (requestId, accountKit) => resolve({requestId, accountKit}));
  });
}

/**
 * Whether the configuration knows the server of the account.
 * @returns {boolean}
 */
export function hasTrustedDomain() {
  return typeof Config.read("user.settings.trustedDomain") !== "undefined";
}

/**
 * Send the account data to Rendered again.
 *
 * Rendered reads the account data as its application mounts. It normally
 * keeps a copy across the navigation from the auth mode, but that copy can
 * be lost like the one of the background. Writing the data again sends it to
 * Rendered through the storage sync; Rust holds it until Rendered is ready.
 *
 * @param {object} [storage] The local storage, browser.storage.local by default
 * @returns {Promise<void>}
 */
export async function publishAccountData(storage = browser.storage.local) {
  const storageData = await storage.get(["_passbolt_data"]);
  if (storageData?._passbolt_data) {
    await storage.set({_passbolt_data: storageData._passbolt_data});
  }
}

/**
 * Make sure the workspace has the account it works for.
 *
 * The auth mode stores the account in the local storage, and the workspace
 * expects to find it there after the navigation. When it is missing, the
 * workspace sets the account up from the account kit Rust sends instead of
 * failing on every request.
 *
 * @param {object} worker The worker, with its port
 * @param {Promise<{requestId: string, accountKit: object}>} accountKitPromise From waitForAccountKit
 * @param {number} [timeout] How long to wait for the account kit, in milliseconds
 * @returns {Promise<void>}
 * @throws {Error} If the configuration is missing and no account kit arrives in time
 */
export async function ensureWorkspaceAccount(worker, accountKitPromise, timeout = ACCOUNT_KIT_TIMEOUT) {
  if (hasTrustedDomain()) {
    return;
  }

  let timer;
  const timeoutPromise = new Promise((resolve, reject) => {
    timer = setTimeout(() => reject(new Error("The account of the workspace is missing and was not received.")), timeout);
  });

  try {
    const {requestId, accountKit} = await Promise.race([accountKitPromise, timeoutPromise]);
    const controller = new DesktopSetAccountController(worker, requestId, accountKit);
    await controller.initAccount();
    worker.port.emit(requestId, "SUCCESS");
  } finally {
    clearTimeout(timer);
  }
}
