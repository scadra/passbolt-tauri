// apps/background-webview/src/controllers/authLogoutController.test.js
// Canonical controller test: spy the service, exec the controller, assert the emit.

import {USER_LOGGED_OUT} from "../enumerations/appEventEnumeration";
import {enableFetchMocks} from "jest-fetch-mock";
import IPCHandler from "../shared/IPCHandler";
import AuthLogoutController from "./authLogoutController";
import {defaultApiClientOptions} from "passbolt-styleguide/src/shared/lib/apiClient/apiClientOptions.test.data";
import AuthLogoutService from "passbolt-styleguide/src/shared/services/api/auth/AuthLogoutService";

describe("AuthLogoutController", () => {
  let authLogoutController, worker;

  beforeEach(async () => {
    enableFetchMocks();
    worker = {port: new IPCHandler()};
    jest.spyOn(AuthLogoutService.prototype, "logout").mockResolvedValue();
    authLogoutController = new AuthLogoutController(worker, "request-id", defaultApiClientOptions());
  });

  it("calls logout from AuthLogoutService", async () => {
    expect.assertions(1);
    jest.spyOn(authLogoutController.authLogoutService, "logout");
    await authLogoutController.exec();
    expect(authLogoutController.authLogoutService.logout).toHaveBeenCalled();
  });

  it("emits USER_LOGGED_OUT on success", async () => {
    expect.assertions(1);
    jest.spyOn(worker.port, "emit");
    await authLogoutController._exec(worker);
    expect(worker.port.emit).toHaveBeenCalledWith(USER_LOGGED_OUT);
  });
});
