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
