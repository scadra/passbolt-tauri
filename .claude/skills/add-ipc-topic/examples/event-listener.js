// apps/background-webview/src/events/authEvents.js
// Listener pattern: one `worker.port.on` per topic, delegate to a controller's _exec().

import DesktopAuthenticateController from "../controllers/desktopAuthenticateController";

const listen = function(worker, apiClientOptions, account) {
  worker.port.on('passbolt.auth.login', async(requestId, passphrase) => {
    const controller = new DesktopAuthenticateController(worker, requestId, apiClientOptions, account);
    await controller._exec(passphrase); // _exec emits SUCCESS/ERROR back on requestId
  });
};

export const AuthEvents = {listen};
