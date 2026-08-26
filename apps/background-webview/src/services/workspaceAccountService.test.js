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
import {ACCOUNT_SET_CURRENT, ensureWorkspaceAccount, publishAccountData, waitForAccountKit} from "./workspaceAccountService";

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

describe("workspaceAccountService", () => {
  const requestId = "0f0c8a3e-7c43-4d51-9a3b-6f4b1d1e2c3a";
  const accountKit = {accountMetaData: {domain: "https://passbolt.example.com"}, accountSecret: {user_id: "user"}};

  beforeEach(() => {
    jest.restoreAllMocks();
    jest.spyOn(DesktopSetAccountController.prototype, "initAccount").mockResolvedValue();
  });

  it("Should keep the account found in the configuration", async() => {
    expect.assertions(2);
    jest.spyOn(Config, "read").mockReturnValue("https://passbolt.example.com");
    const port = createPort();

    await ensureWorkspaceAccount({port}, waitForAccountKit(port));

    expect(DesktopSetAccountController.prototype.initAccount).not.toHaveBeenCalled();
    expect(port.emit).not.toHaveBeenCalled();
  });

  it("Should set the account up from the account kit when the configuration is missing", async() => {
    expect.assertions(3);
    jest.spyOn(Config, "read").mockReturnValue(undefined);
    const port = createPort();
    const accountKitPromise = waitForAccountKit(port);

    port.deliver(ACCOUNT_SET_CURRENT, requestId, accountKit);
    await ensureWorkspaceAccount({port}, accountKitPromise);

    expect(port.once).toHaveBeenCalledWith(ACCOUNT_SET_CURRENT, expect.any(Function));
    expect(DesktopSetAccountController.prototype.initAccount).toHaveBeenCalledTimes(1);
    expect(port.emit).toHaveBeenCalledWith(requestId, "SUCCESS");
  });

  it("Should not announce the background as ready itself", async() => {
    expect.assertions(1);
    jest.spyOn(Config, "read").mockReturnValue(undefined);
    const port = createPort();
    const accountKitPromise = waitForAccountKit(port);

    port.deliver(ACCOUNT_SET_CURRENT, requestId, accountKit);
    await ensureWorkspaceAccount({port}, accountKitPromise);

    expect(port.emit).toHaveBeenCalledTimes(1);
  });

  it("Should send the account data to Rendered again", async() => {
    expect.assertions(1);
    const passboltData = {config: {"user.settings.trustedDomain": "https://passbolt.example.com"}};
    const storage = {get: jest.fn().mockResolvedValue({_passbolt_data: passboltData}), set: jest.fn()};

    await publishAccountData(storage);

    expect(storage.set).toHaveBeenCalledWith({_passbolt_data: passboltData});
  });

  it("Should send nothing when there is no account data", async() => {
    expect.assertions(1);
    const storage = {get: jest.fn().mockResolvedValue({_passbolt_data: undefined}), set: jest.fn()};

    await publishAccountData(storage);

    expect(storage.set).not.toHaveBeenCalled();
  });

  it("Should fail when the configuration is missing and no account kit arrives", async() => {
    expect.assertions(1);
    jest.spyOn(Config, "read").mockReturnValue(undefined);
    const port = createPort();

    await expect(ensureWorkspaceAccount({port}, waitForAccountKit(port), 10))
      .rejects.toThrow("The account of the workspace is missing and was not received.");
  });
});
