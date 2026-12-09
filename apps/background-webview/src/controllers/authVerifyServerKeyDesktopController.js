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

import AuthVerifyServerKeyController from "passbolt-browser-extension/src/all/background_page/controller/auth/authVerifyServerKeyController";
import AuthModel from "passbolt-browser-extension/src/all/background_page/model/auth/authModel";
import i18n from "passbolt-browser-extension/src/all/background_page/sdk/i18n";

/**
 * The verify controller of the browser extension, with the errors the desktop
 * app cannot handle as a browser does.
 */
export class DesktopServerKeyVerifier extends AuthVerifyServerKeyController {
  /**
   * When the server knows no user with the key of the account, the browser
   * extension removes its iframe from the tab and lets the page of the server
   * take over. The desktop app has no tab: it reports the error instead.
   *
   * @param {Error} error The error
   * @returns {Promise<void>}
   * @throws {Error} An AccountNotFoundError if the server knows no user with this key
   */
  async onVerifyError(error) {
    if (error.message && error.message.indexOf("no user associated") !== -1) {
      const accountNotFoundError = new Error(i18n.t("The server does not know this account anymore: it may have been deleted, or its key replaced. Import the account again."));
      accountNotFoundError.name = "AccountNotFoundError";
      throw accountNotFoundError;
    }
    return super.onVerifyError(error);
  }
}

class AuthVerifyServerKeyDesktopController {
  /**
   * AuthController Constructor
   *
   * @param {Worker} worker
   * @param {string} requestId
   * @param {ApiClientOptions} apiClientOptions
   * @param {AccountEntity} account The account to verify the server for
   */
  constructor(worker, requestId, apiClientOptions, account) {
    this.worker = worker;
    this.requestId = requestId;
    this.authModel = new AuthModel(apiClientOptions);
    this.authVerifyServerKeyController = new DesktopServerKeyVerifier(worker, requestId, apiClientOptions, account);
  }

  /**
   * Controller executor.
   * @returns {Promise<void>}
   */
  async _exec() {
    try {
      await this.exec();
      this.worker.port.emit(this.requestId, 'SUCCESS');
    } catch (error) {
      console.error(error);
      this.worker.port.emit(this.requestId, 'ERROR', error);
    }
  }

  /**
   * Perform a GPGAuth verify with bext controller
   *
   * @returns {Promise<void>}
   */
  async exec() {
    try {
      await this.authVerifyServerKeyController.exec();
    } catch (error) {
      if (error.message.includes("x-gpgauth-authenticated should be set to false during the verify stage")) {
        //Remove the session by logout
        await this.authModel.logout();
        //Retry
        await this.authVerifyServerKeyController.exec();
      } else {
        throw error;
      }
    }
  }
}

export default AuthVerifyServerKeyDesktopController;
