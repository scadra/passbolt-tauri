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

import {v4 as uuidv4} from "uuid";
import UpdatePrivateKeyController from "./updatePrivateKeyController";
import AccountModel from "passbolt-browser-extension/src/all/background_page/model/account/accountModel";
import PassphraseStorageService from "passbolt-browser-extension/src/all/background_page/service/session_storage/passphraseStorageService";
import FileService from "passbolt-browser-extension/src/all/background_page/service/file/fileService";
import KeepSessionAliveService from "passbolt-browser-extension/src/all/background_page/service/session_storage/keepSessionAliveService";
import {DOWNLOAD_FILE, ROTATE_KEY} from "../enumerations/appEventEnumeration";

beforeEach(() => {
  jest.resetModules();
  jest.clearAllMocks();
});

describe('UpdatePrivateKeyController', () => {
  let updatePrivateKeyController, worker;
  const requestId = uuidv4();
  const oldPassphrase = "old-passphrase";
  const newPassphrase = "new-passphrase";
  const mockArmoredKey = "-----BEGIN PGP PRIVATE KEY BLOCK-----mock-armored-key-----END PGP PRIVATE KEY BLOCK-----";
  const mockDataUrl = "data:text/plain;base64,bW9jay1hcm1vcmVkLWtleQ==";

  beforeEach(async() => {
    worker = {port: {emit: jest.fn()}};
    updatePrivateKeyController = new UpdatePrivateKeyController(worker, requestId);
  });

  describe('UpdatePrivateKeyController:exec', () => {
    it('Should update the private key successfully', async() => {
      expect.assertions(4);

      jest.spyOn(AccountModel.prototype, "rotatePrivateKeyPassphrase").mockResolvedValue(mockArmoredKey);
      jest.spyOn(AccountModel.prototype, "updatePrivateKey").mockResolvedValue();
      jest.spyOn(PassphraseStorageService, "flushPassphrase").mockResolvedValue();
      jest.spyOn(KeepSessionAliveService, "isStarted").mockReturnValue(false);
      jest.spyOn(FileService, "blobToDataURL").mockResolvedValue(mockDataUrl);
      jest.spyOn(worker.port, "emit");

      await updatePrivateKeyController.exec(oldPassphrase, newPassphrase);

      expect(AccountModel.prototype.rotatePrivateKeyPassphrase).toHaveBeenCalledWith(oldPassphrase, newPassphrase);
      expect(AccountModel.prototype.updatePrivateKey).toHaveBeenCalledWith(mockArmoredKey);
      expect(PassphraseStorageService.flushPassphrase).toHaveBeenCalled();
      expect(worker.port.emit).toHaveBeenCalledWith(ROTATE_KEY, mockArmoredKey);
    });

    it('Should download recovery kit after key update', async() => {
      expect.assertions(1);

      jest.spyOn(AccountModel.prototype, "rotatePrivateKeyPassphrase").mockResolvedValue(mockArmoredKey);
      jest.spyOn(AccountModel.prototype, "updatePrivateKey").mockResolvedValue();
      jest.spyOn(PassphraseStorageService, "flushPassphrase").mockResolvedValue();
      jest.spyOn(KeepSessionAliveService, "isStarted").mockReturnValue(false);
      jest.spyOn(FileService, "blobToDataURL").mockResolvedValue(mockDataUrl);
      jest.spyOn(worker.port, "emit");

      await updatePrivateKeyController.exec(oldPassphrase, newPassphrase);

      expect(worker.port.emit).toHaveBeenCalledWith(DOWNLOAD_FILE, {
        content: mockDataUrl,
        filename: "passbolt-recovery-kit.asc"
      });
    });

    it('Should persist the new passphrase when keep-session-alive is active', async() => {
      expect.assertions(1);

      jest.spyOn(AccountModel.prototype, "rotatePrivateKeyPassphrase").mockResolvedValue(mockArmoredKey);
      jest.spyOn(AccountModel.prototype, "updatePrivateKey").mockResolvedValue();
      jest.spyOn(PassphraseStorageService, "flushPassphrase").mockResolvedValue();
      jest.spyOn(KeepSessionAliveService, "isStarted").mockReturnValue(true);
      jest.spyOn(PassphraseStorageService, "set").mockResolvedValue();
      jest.spyOn(FileService, "blobToDataURL").mockResolvedValue(mockDataUrl);
      jest.spyOn(worker.port, "emit");

      await updatePrivateKeyController.exec(oldPassphrase, newPassphrase);

      expect(PassphraseStorageService.set).toHaveBeenCalledWith(newPassphrase, -1);
    });

    it('Should throw an error if passphrases are not strings', async() => {
      expect.assertions(2);

      await expect(updatePrivateKeyController.exec(12345, newPassphrase))
        .rejects.toThrow("The old and new passphrase have to be string");
      await expect(updatePrivateKeyController.exec(oldPassphrase, 12345))
        .rejects.toThrow("The old and new passphrase have to be string");
    });

    it('Should handle errors during key update', async() => {
      expect.assertions(1);

      const rotationError = new Error("Key rotation failed");
      jest.spyOn(AccountModel.prototype, "rotatePrivateKeyPassphrase").mockRejectedValue(rotationError);

      await expect(updatePrivateKeyController.exec(oldPassphrase, newPassphrase))
        .rejects.toThrow("Key rotation failed");
    });
  });

  describe('UpdatePrivateKeyController:_exec', () => {
    it('Should emit SUCCESS when private key update succeeds', async() => {
      expect.assertions(1);

      jest.spyOn(AccountModel.prototype, "rotatePrivateKeyPassphrase").mockResolvedValue(mockArmoredKey);
      jest.spyOn(AccountModel.prototype, "updatePrivateKey").mockResolvedValue();
      jest.spyOn(PassphraseStorageService, "flushPassphrase").mockResolvedValue();
      jest.spyOn(KeepSessionAliveService, "isStarted").mockReturnValue(false);
      jest.spyOn(FileService, "blobToDataURL").mockResolvedValue(mockDataUrl);
      jest.spyOn(worker.port, "emit");

      await updatePrivateKeyController._exec(oldPassphrase, newPassphrase);

      expect(worker.port.emit).toHaveBeenCalledWith(requestId, "SUCCESS");
    });

    it('Should emit ERROR when private key update fails', async() => {
      expect.assertions(1);

      const rotationError = new Error("Key rotation failed");
      jest.spyOn(AccountModel.prototype, "rotatePrivateKeyPassphrase").mockRejectedValue(rotationError);
      jest.spyOn(worker.port, "emit");

      await updatePrivateKeyController._exec(oldPassphrase, newPassphrase);

      expect(worker.port.emit).toHaveBeenCalledWith(requestId, 'ERROR', rotationError);
    });
  });
});
