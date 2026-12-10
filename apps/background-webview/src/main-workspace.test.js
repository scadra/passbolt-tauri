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
 * @since         0.0.1
 */

import Main from "./main-workspace";

import {OrganizationSettingsEvents} from "passbolt-browser-extension/src/all/background_page/event/organizationSettingsEvents";
import {ConfigEvents} from "passbolt-browser-extension/src/all/background_page/event/configEvents";
import {RoleEvents} from "passbolt-browser-extension/src/all/background_page/event/roleEvents";
import {ResourceTypeEvents} from "passbolt-browser-extension/src/all/background_page/event/resourceTypeEvents";
import {ResourceEvents} from "passbolt-browser-extension/src/all/background_page/event/resourceEvents";
import {GroupEvents} from "passbolt-browser-extension/src/all/background_page/event/groupEvents";
import {FolderEvents} from "passbolt-browser-extension/src/all/background_page/event/folderEvents";
import {SecretEvents} from "passbolt-browser-extension/src/all/background_page/event/secretEvents";
import {CommentEvents} from "passbolt-browser-extension/src/all/background_page/event/commentEvents";
import {ActionLogEvents} from "passbolt-browser-extension/src/all/background_page/event/actionLogEvents";
import {accountDto} from "./data/mockStorage";
import {LOCALSTORAGE_CLEAR, LOCALSTORAGE_DELETE, LOCALSTORAGE_UPDATE} from "./enumerations/appEventEnumeration";
import {ShareEvents} from "passbolt-browser-extension/src/all/background_page/event/shareEvents";
import {FavoriteEvents} from "./events/favoriteEvents";
import {TagEvents} from "./events/tagEvents";
import {ImportResourcesEvents} from "passbolt-browser-extension/src/all/background_page/event/importResourcesEvents";
import {PownedPasswordEvents} from "passbolt-browser-extension/src/all/background_page/event/pownedPasswordEvents";
import {RbacEvents} from "./events/rbacEvents";
import {AccountRecoveryEvents} from "./events/accountRecoveryEvents";
import GetLegacyAccountService from "passbolt-browser-extension/src/all/background_page/service/account/getLegacyAccountService";
import {DesktopEvents} from "./events/desktopEvents";
import {ExportResourcesEvents} from "./events/exportResourcesEvents";
import AccountEntity from "passbolt-browser-extension/src/all/background_page/model/entity/account/accountEntity";
import {PasswordPoliciesEvents} from "passbolt-browser-extension/src/all/background_page/event/passwordPoliciesEvents";
import {UserPassphrasePolicies} from "./events/userPassphrasePolicies";
import {ThemeEvents} from "./events/themeEvents";
import {AuthEvents} from "./events/authEvents";
import {KeyringEvents} from "./events/keyringEvents";
import {UserEvents} from "./events/userEvents";
import StartLoopAuthSessionCheckService from "passbolt-browser-extension/src/all/background_page/service/auth/startLoopAuthSessionCheckService";
import {PasswordExpiryEvents} from "./events/passwordExpiryEvents";
import User from 'passbolt-browser-extension/src/all/background_page/model/user';
import {LocaleEvents} from "./events/localeEvents";
import MockExtension from "passbolt-browser-extension/test/mocks/mockExtension";
import {MfaEvents} from "passbolt-browser-extension/src/all/background_page/event/mfaEvents";
import {MultiFactorAuthenticationEvents} from "passbolt-browser-extension/src/all/background_page/event/multiFactorAuthenticationEvents";
import GlobalAlarmService from "./services/alarm/globalAlarmService";
import {defaultApiClientOptions} from 'passbolt-styleguide/src/shared/lib/apiClient/apiClientOptions.test.data';
import KeepSessionAliveService from "passbolt-browser-extension/src/all/background_page/service/session_storage/keepSessionAliveService";
import {AccountEvents} from "passbolt-browser-extension/src/all/background_page/event/accountEvents";
import {ClipboardEvents} from "./events/clipboardEvents";
import {MetadataEvents} from "./events/metadataEvents";
import {SecretHistoryEvents} from "./events/secretHistoryEvents";
import {PermissionEvents} from "passbolt-browser-extension/src/all/background_page/event/permissionEvents";

describe("Main workspace class", () => {
  const ipcDataMock = {
    data: {
      topic: "passbolt.desktop.authenticate"
    }
  };
  let main;

  beforeEach(async() => {
    window.chrome.webview.addEventListener = jest.fn((event, callback) => {
      if (event === "message") {
        callback(ipcDataMock);
      }
    });
    localStorage.setItem('_passbolt_data', JSON.stringify(accountDto));
    await MockExtension.withConfiguredAccount(); //curent user is ada with her private set in the keyring
    jest.spyOn(GetLegacyAccountService, "get").mockImplementation(() => new AccountEntity(accountDto).toDto());
    const userInstance = User.getInstance();
    jest.spyOn(userInstance, "getApiClientOptions").mockImplementation(() => defaultApiClientOptions());
    main = new Main(window.chrome.webview);
    jest.spyOn(StartLoopAuthSessionCheckService, "exec").mockImplementation(() => jest.fn());
    jest.spyOn(KeepSessionAliveService, "start").mockImplementation(() => jest.fn());
  });

  afterEach(() => {
    jest.clearAllMocks();
  });

  it('should listen to the browser extension events', async() => {
    expect.assertions(34);

    jest.spyOn(AccountEvents, "listen");
    jest.spyOn(AccountRecoveryEvents, "listen");
    jest.spyOn(ActionLogEvents, "listen");
    jest.spyOn(AuthEvents, "listen");
    jest.spyOn(ClipboardEvents, "listen");
    jest.spyOn(CommentEvents, "listen");
    jest.spyOn(ConfigEvents, "listen");
    jest.spyOn(DesktopEvents, "listen");
    jest.spyOn(ExportResourcesEvents, "listen");
    jest.spyOn(FavoriteEvents, "listen");
    jest.spyOn(FolderEvents, "listen");
    jest.spyOn(GroupEvents, "listen");
    jest.spyOn(ImportResourcesEvents, "listen");
    jest.spyOn(KeyringEvents, "listen");
    jest.spyOn(LocaleEvents, "listen");
    jest.spyOn(MetadataEvents, "listen");
    jest.spyOn(MfaEvents, "listen");
    jest.spyOn(MultiFactorAuthenticationEvents, "listen");
    jest.spyOn(OrganizationSettingsEvents, "listen");
    jest.spyOn(PasswordExpiryEvents, "listen");
    jest.spyOn(PasswordPoliciesEvents, "listen");
    jest.spyOn(PermissionEvents, "listen");
    jest.spyOn(PownedPasswordEvents, "listen");
    jest.spyOn(RbacEvents, "listen");
    jest.spyOn(ResourceEvents, "listen");
    jest.spyOn(ResourceTypeEvents, "listen");
    jest.spyOn(RoleEvents, "listen");
    jest.spyOn(SecretEvents, "listen");
    jest.spyOn(SecretHistoryEvents, "listen");
    jest.spyOn(ShareEvents, "listen");
    jest.spyOn(TagEvents, "listen");
    jest.spyOn(ThemeEvents, "listen");
    jest.spyOn(UserPassphrasePolicies, "listen");
    jest.spyOn(UserEvents, "listen");

    await main.initWorkspace();

    expect(AccountEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(AccountRecoveryEvents.listen).toHaveBeenCalledWith(main.worker, new AccountEntity(accountDto).toDto());
    expect(ActionLogEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions());
    expect(AuthEvents.listen).toHaveBeenCalledWith(main.worker);
    expect(ClipboardEvents.listen).toHaveBeenCalledWith(main.worker);
    expect(CommentEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions());
    expect(ConfigEvents.listen).toHaveBeenCalledWith(main.worker);
    expect(DesktopEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(ExportResourcesEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(FavoriteEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(FolderEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(GroupEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(ImportResourcesEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(KeyringEvents.listen).toHaveBeenCalledWith(main.worker, null, new AccountEntity(accountDto).toDto());
    expect(LocaleEvents.listen).toHaveBeenCalledWith(main.worker);
    expect(MetadataEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(MfaEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions());
    expect(MultiFactorAuthenticationEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions());
    expect(OrganizationSettingsEvents.listen).toHaveBeenCalledWith(main.worker);
    expect(PasswordExpiryEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(PasswordPoliciesEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(PermissionEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(PownedPasswordEvents.listen).toHaveBeenCalledWith(main.worker);
    expect(RbacEvents.listen).toHaveBeenCalledWith(main.worker, new AccountEntity(accountDto).toDto());
    expect(ResourceEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(ResourceTypeEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions());
    expect(RoleEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(SecretEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(SecretHistoryEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(ShareEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
    expect(TagEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions());
    expect(ThemeEvents.listen).toHaveBeenCalledWith(main.worker);
    expect(UserPassphrasePolicies.listen).toHaveBeenCalledWith(main.worker);
    expect(UserEvents.listen).toHaveBeenCalledWith(main.worker, defaultApiClientOptions(), new AccountEntity(accountDto).toDto());
  });

  it('should not initialize the local storage if user exist and post a message', async() => {
    expect.assertions(1);

    jest.spyOn(window.chrome.storage.local, "set");
    await main.initStorage();

    expect(window.chrome.storage.local.set).not.toHaveBeenCalled();
  });

  it('should send an event when localstorage is updated', async() => {
    expect.assertions(1);

    const key = "test";
    const value = "with jest";
    window.chrome.storage.local.set(key, value);

    // Flush the debounced storage updates then wait for the async emit
    await window.chrome.storage.local._flush();
    await new Promise(process.nextTick);
    expect(window.__TAURI_INTERNALS__.invoke).toHaveBeenCalledWith(
      'plugin:event|emit',
      expect.objectContaining({
        payload: expect.objectContaining({topic: LOCALSTORAGE_UPDATE})
      }),
      undefined
    );
  });

  it('should send an event when localstorage is delete', async() => {
    expect.assertions(1);

    const key = "test-delete";
    window.chrome.storage.local.remove(key);

    await new Promise(process.nextTick);
    expect(window.__TAURI_INTERNALS__.invoke).toHaveBeenCalledWith(
      'plugin:event|emit',
      expect.objectContaining({
        payload: expect.objectContaining({topic: LOCALSTORAGE_DELETE})
      }),
      undefined
    );
  });

  it('should send an event when localstorage is cleared', async() => {
    expect.assertions(1);

    window.chrome.storage.local.clear();

    await new Promise(process.nextTick);
    expect(window.__TAURI_INTERNALS__.invoke).toHaveBeenCalledWith(
      'plugin:event|emit',
      expect.objectContaining({
        payload: expect.objectContaining({topic: LOCALSTORAGE_CLEAR})
      }),
      undefined
    );
  });

  it('should listen to global alarms and start loop authentication service', async() => {
    expect.assertions(3);

    jest.spyOn(StartLoopAuthSessionCheckService, "exec");
    jest.spyOn(browser.alarms.onAlarm, "removeListener");
    jest.spyOn(browser.alarms.onAlarm, "addListener");

    await main.initWorkspace();

    expect(browser.alarms.onAlarm.removeListener).toHaveBeenCalledWith(GlobalAlarmService.exec);
    expect(browser.alarms.onAlarm.addListener).toHaveBeenCalledWith(GlobalAlarmService.exec);
    expect(StartLoopAuthSessionCheckService.exec).toHaveBeenCalled();
    browser.alarms.onAlarm.removeListener(GlobalAlarmService.exec);
  });
});
