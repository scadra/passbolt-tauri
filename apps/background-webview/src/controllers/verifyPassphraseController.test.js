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

import {v4 as uuidv4} from "uuid";
import VerifyPassphraseController from "./verifyPassphraseController";
import AuthImportStorageService from "../services/authImportStorageService";
import CheckPassphraseService from "passbolt-browser-extension/src/all/background_page/service/crypto/checkPassphraseService";

beforeEach(() => {
  jest.resetModules();
  jest.clearAllMocks();
});

describe('VerifyPassphraseController', () => {
  let verifyPassphraseController, worker;
  const requestId = uuidv4();

  beforeEach(async() => {
    worker = {port: {emit: jest.fn()}};
    verifyPassphraseController = new VerifyPassphraseController(worker, requestId);
  });

  describe('VerifyPassphraseController:exec', () => {
    it('Should verify a valid passphrase successfully', async() => {
      expect.assertions(3);

      const passphrase = "valid-passphrase";
      const mockAccountEntity = {passphrase: null};

      jest.spyOn(CheckPassphraseService.prototype, "checkPassphrase").mockResolvedValue();
      jest.spyOn(AuthImportStorageService, "get").mockReturnValue(mockAccountEntity);
      jest.spyOn(AuthImportStorageService, "set");

      await verifyPassphraseController.exec(passphrase);

      expect(CheckPassphraseService.prototype.checkPassphrase).toHaveBeenCalledWith(passphrase);
      expect(AuthImportStorageService.get).toHaveBeenCalled();
      expect(AuthImportStorageService.set).toHaveBeenCalledWith(expect.objectContaining({passphrase: passphrase}));
    });

    it('Should throw an error for empty passphrase', async() => {
      expect.assertions(1);

      await expect(verifyPassphraseController.exec("")).rejects.toThrow("The passphrase is required.");
    });

    it('Should throw an error for non-string passphrase', async() => {
      expect.assertions(1);

      await expect(verifyPassphraseController.exec(12345)).rejects.toThrow("The passphrase should be a string.");
    });

    it('Should throw an error if passphrase verification fails (wrong passphrase)', async() => {
      expect.assertions(1);

      const wrongPassphrase = "wrong-passphrase";
      const verificationError = new Error("The passphrase is invalid.");

      jest.spyOn(CheckPassphraseService.prototype, "checkPassphrase").mockRejectedValue(verificationError);

      await expect(verifyPassphraseController.exec(wrongPassphrase)).rejects.toThrow("The passphrase is invalid.");
    });
  });

  describe('VerifyPassphraseController:_exec', () => {
    it('Should emit SUCCESS when the passphrase is verified', async() => {
      expect.assertions(1);

      const passphrase = "valid-passphrase";
      const mockAccountEntity = {passphrase: null};

      jest.spyOn(CheckPassphraseService.prototype, "checkPassphrase").mockResolvedValue();
      jest.spyOn(AuthImportStorageService, "get").mockReturnValue(mockAccountEntity);
      jest.spyOn(AuthImportStorageService, "set");
      jest.spyOn(worker.port, "emit");

      await verifyPassphraseController._exec(passphrase);

      expect(worker.port.emit).toHaveBeenCalledWith(requestId, 'SUCCESS');
    });

    it('Should emit ERROR when the passphrase verification fails', async() => {
      expect.assertions(1);

      const wrongPassphrase = "wrong-passphrase";
      const verificationError = new Error("The passphrase is invalid.");

      jest.spyOn(CheckPassphraseService.prototype, "checkPassphrase").mockRejectedValue(verificationError);
      jest.spyOn(worker.port, "emit");

      await verifyPassphraseController._exec(wrongPassphrase);

      expect(worker.port.emit).toHaveBeenCalledWith(requestId, 'ERROR', verificationError);
    });
  });
});
