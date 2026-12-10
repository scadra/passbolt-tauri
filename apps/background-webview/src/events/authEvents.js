/**
 * Passbolt ~ Open source password manager for teams
 * Copyright (c) 2023 Passbolt SA (https://www.passbolt.com)
 *
 * Licensed under GNU Affero General Public License version 3 of the or any later version.
 * For full copyright and license information, please see the LICENSE.txt
 * Redistributions of files must retain the above copyright notice.
 *
 * @copyright     Copyright (c) 2023 Passbolt SA (https://www.passbolt.com)
 * @license       https://opensource.org/licenses/AGPL-3.0 AGPL License
 * @link          https://www.passbolt.com Passbolt(tm)
 * @since         0.0.1
 */

import DesktopAuthenticateController from "../controllers/desktopAuthenticateController";
import CheckPassphraseController from "passbolt-browser-extension/src/all/background_page/controller/crypto/checkPassphraseController";
import {DesktopServerKeyVerifier} from "../controllers/authVerifyServerKeyDesktopController";
import GetServerKeyController from "passbolt-browser-extension/src/all/background_page/controller/auth/getServerKeyController";
import ReplaceServerKeyController from "passbolt-browser-extension/src/all/background_page/controller/auth/replaceServerKeyController";
import AuthCheckStatusController from "passbolt-browser-extension/src/all/background_page/controller/auth/authCheckStatusController";
import AuthLogoutController from "passbolt-browser-extension/src/all/background_page/controller/auth/authLogoutController";
import AuthIsMfaRequiredController from "passbolt-browser-extension/src/all/background_page/controller/auth/authIsMfaRequiredController";

const listen = function(worker, apiClientOptions, account) {
  /*
   * Authenticate with desktop application
   *
   * @listens passbolt.desktop.authenticate
   * @param requestId {uuid} The request identifier
   */
  worker.port.on('passbolt.auth.login', async(requestId, passphrase) => {
    const controller = new DesktopAuthenticateController(worker, requestId, apiClientOptions, account);
    await controller._exec(passphrase);
  });

  /*
   * Verify the server identity.
   *
   * @listens passbolt.auth.verify
   * @param requestId {uuid} The request identifier
   */
  worker.port.on('passbolt.auth.verify-server-key', async requestId => {
    // The controller of the browser extension, except that an account the server no longer knows is reported instead of looking for a browser tab.
    const auth = new DesktopServerKeyVerifier(worker, requestId, apiClientOptions, account);
    await auth._exec();
  });

  /*
   * Get the password server key for a given domain.
   *
   * @listens passbolt.auth.get-server-key
   * @param requestId {uuid} The request identifier
   * @param domain {string} The server's domain
   */
  worker.port.on('passbolt.auth.get-server-key', async requestId => {
    const getServerKeyController = new GetServerKeyController(worker, requestId, apiClientOptions);
    await getServerKeyController._exec();
  });

  /*
   * Replace the password server key for a given domain.
   *
   * @listens passbolt.auth.replace-server-key
   * @param requestId {uuid} The request identifier
   */
  worker.port.on('passbolt.auth.replace-server-key', async requestId => {
    const replaceServerKeyController = new ReplaceServerKeyController(worker, requestId, apiClientOptions, account);
    await replaceServerKeyController._exec();
  });


  /*
   * Verify the passphrase
   *
   * @listens passbolt.auth.verify-passphrase
   * @param requestId {uuid} The request identifier
   * @param passphrase {string} The passphrase to verify
   */
  worker.port.on('passbolt.auth.verify-passphrase', async(requestId, passphrase) => {
    const controller = new CheckPassphraseController(worker, requestId);
    await controller._exec(passphrase);
  });

  /*
   * Redirect the user post login.
   *
   * @listens passbolt.auth.post-login-redirect
   * @param requestId {uuid} The request identifier
   */
  worker.port.on('passbolt.auth.post-login-redirect', requestId => {
    worker.port.emit(requestId, 'SUCCESS');
  });

  /*
   * Check authentication status. Required by the tray quick-access popup
   * (`ExtQuickAccess.checkAuthStatus`) which boots while the app is still in
   * Auth mode — it expects this topic to resolve so it can route to its own
   * login UI when `isAuthenticated === false`.
   *
   * @listens passbolt.auth.check-status
   * @param requestId {uuid} The request identifier
   */
  worker.port.on('passbolt.auth.check-status', async requestId => {
    const controller = new AuthCheckStatusController(worker, requestId);
    controller._exec();
  });

  /*
   * Logout. Mirrors the workspace-mode handler so the tray popup can sign
   * the user out without needing to wait for a workspace mode transition.
   *
   * @listens passbolt.auth.logout
   * @param requestId {uuid} The request identifier
   * @param withRedirection {boolean} Whether to redirect after logout
   */
  worker.port.on('passbolt.auth.logout', async (requestId, withRedirection) => {
    const controller = new AuthLogoutController(worker, requestId, apiClientOptions);
    await controller._exec(withRedirection);
  });

  /*
   * Probe whether MFA is required after a successful passphrase login.
   * `LoginPage.handleLoginSuccess` calls this right after `auth.login` to
   * decide whether to navigate to `home` or hand off to the main window's
   * MFA flow via `mfaRequiredCallback`.
   *
   * @listens passbolt.auth.is-mfa-required
   * @param requestId {uuid} The request identifier
   */
  worker.port.on('passbolt.auth.is-mfa-required', async requestId => {
    const controller = new AuthIsMfaRequiredController(worker, requestId);
    controller._exec();
  });
};

export const AuthEvents = {listen};
