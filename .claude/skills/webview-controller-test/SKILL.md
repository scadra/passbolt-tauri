---
name: webview-controller-test
description: Use when writing a Jest test for a controller in apps/background-webview/src/controllers/ or apps/rendered-webview/src/. Sets up the IPC port, mocks injected services, and asserts the SUCCESS/ERROR emit pattern that every controller uses.
---

# Test a webview controller

## When to use

Adding or extending a `*.test.js` next to a controller that exposes `_exec()` and emits results via `worker.port.emit(requestId, 'SUCCESS' | 'ERROR', …)`.

## Skeleton

Place `<name>Controller.test.js` next to the controller. Co-locate fixtures in `<name>Controller.test.data.js` if non-trivial.

```js
import {enableFetchMocks} from "jest-fetch-mock";
import IPCHandler from "../shared/IPCHandler";
import MyController from "./myController";
import {defaultApiClientOptions} from "passbolt-styleguide/src/shared/lib/apiClient/apiClientOptions.test.data";
import SomeService from "passbolt-styleguide/src/shared/services/api/.../SomeService";

describe("MyController", () => {
  let controller, worker;

  beforeEach(() => {
    enableFetchMocks();
    worker = {port: new IPCHandler()};
    jest.spyOn(worker.port, "emit");
    jest.spyOn(SomeService.prototype, "doStuff").mockResolvedValue();
    controller = new MyController(worker, "request-id", defaultApiClientOptions());
  });

  afterEach(() => jest.restoreAllMocks());

  it("emits SUCCESS on happy path", async () => {
    expect.assertions(1);
    await controller._exec();
    expect(worker.port.emit).toHaveBeenCalledWith("request-id", "SUCCESS");
  });

  it("emits ERROR when the service rejects", async () => {
    expect.assertions(1);
    SomeService.prototype.doStuff.mockRejectedValueOnce(new Error("boom"));
    await controller._exec();
    expect(worker.port.emit).toHaveBeenCalledWith("request-id", "ERROR", expect.any(Error));
  });
});
```

## Required cases

1. Happy path → `'SUCCESS'` (with payload if applicable).
2. Service throws → `'ERROR'` with the error.
3. Domain-specific edge cases (invalid passphrase, missing account, etc.).

## Conventions

- Use `jest.spyOn(Service.prototype, "method")` instead of full `jest.mock` — it preserves typings and is easy to override per test.
- `expect.assertions(N)` at the top of every async test so missing awaits become failures, not silent passes.
- Topic constants come from `enumerations/appEventEnumeration` — never hardcode strings (rule `no-magic-ipc-topics`).
- The global setup at `apps/<webview>/test/jest.setup.js` already loads `tauriPolyfill.js` and `chromePolyfill.js` — no extra setup per file.

See `examples/canonical-test.js` for a tested controller.

## Verify

```bash
cd apps/<webview> && npm test -- <name>Controller
```
