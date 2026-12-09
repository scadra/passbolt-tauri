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
 * @since         0.3.0
 */

import {defaultApiClientOptions} from 'passbolt-styleguide/src/shared/lib/apiClient/apiClientOptions.test.data';
import AuthVerifyServerKeyDesktopController from "./authVerifyServerKeyDesktopController";
import WorkerService from "passbolt-browser-extension/src/all/background_page/service/worker/workerService";

describe('AuthVerifyServerKeyDesktopController.test', () => {
  let authVerifyServerKeyDesktopController;

  beforeEach(() => {
    const worker = {
      port: {
        emit: jest.fn()
      }
    };
    authVerifyServerKeyDesktopController = new AuthVerifyServerKeyDesktopController(worker, null, defaultApiClientOptions(), "https://passbolt.com");
  });

  describe('ExportResourcesFileDesktopController:exec', () => {
    it('Should call authVerifyServerKeyController from bext', async() => {
      jest.spyOn(authVerifyServerKeyDesktopController.authVerifyServerKeyController, "exec").mockImplementation(() => Promise.resolve());
      await authVerifyServerKeyDesktopController.exec();

      expect(authVerifyServerKeyDesktopController.authVerifyServerKeyController.exec).toHaveBeenCalled();
    });

    it('Should logout the user and retry', async() => {
      let call = 0;
      jest.spyOn(authVerifyServerKeyDesktopController.authVerifyServerKeyController, "exec").mockImplementation(() => {
        if (call++ === 0) {
          throw new Error('x-gpgauth-authenticated should be set to false during the verify stage');
        }
        return Promise.resolve();
      });
      jest.spyOn(authVerifyServerKeyDesktopController.authModel, "logout").mockImplementation(() => Promise.resolve());

      await authVerifyServerKeyDesktopController.exec();

      expect(authVerifyServerKeyDesktopController.authVerifyServerKeyController.exec).toHaveBeenCalledTimes(2);
      expect(authVerifyServerKeyDesktopController.authModel.logout).toHaveBeenCalledTimes(1);
    });
  });

  describe('DesktopServerKeyVerifier:onVerifyError', () => {
    it('Should report an account the server does not know, without looking for a browser tab', async() => {
      expect.assertions(3);
      jest.spyOn(WorkerService, "get");
      const verifier = authVerifyServerKeyDesktopController.authVerifyServerKeyController;

      const promise = verifier.onVerifyError(new Error("There is no user associated with this key."));

      await expect(promise).rejects.toThrow("The server does not know this account anymore");
      await expect(promise).rejects.toHaveProperty("name", "AccountNotFoundError");
      expect(WorkerService.get).not.toHaveBeenCalled();
    });

    it('Should leave the other errors to the browser extension', async() => {
      expect.assertions(1);
      const verifier = authVerifyServerKeyDesktopController.authVerifyServerKeyController;
      const serverError = new Error("Internal error");
      serverError.data = {code: 500};

      await expect(verifier.onVerifyError(serverError)).rejects.toBe(serverError);
    });
  });
});
