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

import {buildMessage, errorTopic, requestId, successTopic, topic} from './IPCHander.test.data';
import IPCHandler from './IPCHandler';

/*
 * The Tauri event API is mocked via window.__TAURI_INTERNALS__ in tauriPolyfill.js.
 * emit() calls tauriEmit() → invoke('plugin:event|emit', ...)
 * listen() calls invoke('plugin:event|listen', ...) and returns an unlisten fn.
 */

describe('IPCHandler', () => {
  let ipcHandler;
  const mockCallback = jest.fn();

  beforeEach(async() => {
    window.__TAURI_INTERNALS__.invoke.mockClear();
    window.__TAURI_INTERNALS__.invoke.mockResolvedValue(undefined);
    ipcHandler = new IPCHandler();
    // Flush the async initListener() triggered by the constructor
    await new Promise(process.nextTick);
  });

  afterEach(() => {
    jest.clearAllMocks();
  });

  describe("IPCHandler:on", () => {
    it('should add a listener when on is called', () => {
      expect.assertions(4);

      ipcHandler.on(topic, mockCallback);

      expect(ipcHandler._listeners[topic]).toBeDefined();
      expect(ipcHandler._listeners[topic]).toHaveLength(1);
      expect(ipcHandler._listeners[topic][0].callback).toBe(mockCallback);
      expect(ipcHandler._listeners[topic][0].once).toBeFalsy();
    });
  });

  describe("IPCHandler:once", () => {
    it('should add a listener that only triggers once when once is called', () => {
      expect.assertions(4);

      ipcHandler.once(topic, mockCallback);

      expect(ipcHandler._listeners[topic]).toBeDefined();
      expect(ipcHandler._listeners[topic]).toHaveLength(1);
      expect(ipcHandler._listeners[topic][0].callback).toBe(mockCallback);
      expect(ipcHandler._listeners[topic][0].once).toBeTruthy();
    });
  });

  describe("IPCHandler:emit", () => {
    // Clear constructor's invoke calls so we only assert on emit-specific calls
    beforeEach(() => {
      window.__TAURI_INTERNALS__.invoke.mockClear();
    });

    it('should emit function sends message via Tauri event system', async() => {
      expect.assertions(1);

      await ipcHandler.emit(topic, successTopic.status, successTopic.message);

      expect(window.__TAURI_INTERNALS__.invoke).toHaveBeenCalledWith(
        'plugin:event|emit',
        expect.objectContaining({event: 'background-ipc-message'}),
        undefined
      );
    });

    it('should correctly form ipc for topic and message', async() => {
      expect.assertions(1);

      await ipcHandler.emit(topic, successTopic.message);

      expect(window.__TAURI_INTERNALS__.invoke).toHaveBeenCalledWith(
        'plugin:event|emit',
        expect.objectContaining({
          event: 'background-ipc-message',
          payload: {
            topic: topic,
            status: null,
            message: successTopic.message,
          }
        }),
        undefined
      );
    });

    it('should pass the raw requestArgs if the first argument is not a string', async() => {
      expect.assertions(1);

      const data = {some: 'data'};
      await ipcHandler.emit(data);

      expect(window.__TAURI_INTERNALS__.invoke).toHaveBeenCalledWith(
        'plugin:event|emit',
        expect.objectContaining({
          event: 'background-ipc-message',
          payload: data,
        }),
        undefined
      );
    });

    it('should correctly form ipc for topic and SUCCESS status', async() => {
      expect.assertions(1);

      await ipcHandler.emit(topic, 'SUCCESS');

      expect(window.__TAURI_INTERNALS__.invoke).toHaveBeenCalledWith(
        'plugin:event|emit',
        expect.objectContaining({
          event: 'background-ipc-message',
          payload: {
            topic: topic,
            status: 'SUCCESS',
            message: null,
          }
        }),
        undefined
      );
    });
  });

  describe("IPCHandler:request", () => {
    it('should request function emits request and registers one-time listener for response', () => {
      expect.assertions(4);

      const spy = jest.spyOn(ipcHandler, 'emit');
      ipcHandler.request(topic, mockCallback);
      const generatedRequestId = Object.keys(ipcHandler._listeners)[0];

      expect(ipcHandler._listeners[generatedRequestId]).toBeDefined();
      expect(ipcHandler._listeners[generatedRequestId]).toHaveLength(1);
      expect(ipcHandler._listeners[generatedRequestId][0].once).toBeTruthy();
      expect(spy).toHaveBeenCalled();
    });

    it('should request generates a requestId and adds it to the request parameters', async() => {
      expect.assertions(1);

      const mockCallbackArgs = ['testArg1', 'testArg2'];
      const spy = jest.spyOn(ipcHandler, '_addListener');

      ipcHandler.request({message: topic}, mockCallback, ...mockCallbackArgs);
      const generatedRequestId = Object.keys(ipcHandler._listeners)[0];

      expect(spy).toHaveBeenCalledWith(generatedRequestId, expect.any(Function), true);
    });

    it('should request resolve in case of status is success', async() => {
      expect.assertions(1);

      const promise = ipcHandler.request({message: topic});
      const generatedRequestId = Object.keys(ipcHandler._listeners)[0];
      ipcHandler._onMessage({payload: {topic: generatedRequestId, status: successTopic.status, message: successTopic.message}});

      expect(await promise).toBe(successTopic.message);
    });

    it('should request reject in case of status is error', async() => {
      expect.assertions(1);

      const promise = ipcHandler.request({message: topic});
      const generatedRequestId = Object.keys(ipcHandler._listeners)[0];

      ipcHandler._onMessage({payload: {topic: generatedRequestId, status: errorTopic.status, message: errorTopic.message}});

      try {
        await promise;
      } catch (error) {
        expect(error).toEqual(errorTopic.message);
      }
    });
  });

  describe("IPCHandler:initListener", () => {
    it('should register a Tauri event listener for background-ipc-forward', () => {
      expect.assertions(1);
      // initListener was already flushed in beforeEach (await nextTick)
      expect(window.__TAURI_INTERNALS__.invoke).toHaveBeenCalledWith(
        'plugin:event|listen',
        expect.objectContaining({event: 'background-ipc-forward'}),
        undefined
      );
    });
  });

  describe("IPCHandler:_onMessage", () => {
    it('_onMessage triggers registered callbacks with status and message when both requestId and status are present', () => {
      expect.assertions(1);

      const messageCallback = jest.fn();
      ipcHandler.on(topic, messageCallback);
      // When requestId AND status are both present, the callback receives [status, message]
      ipcHandler._onMessage(buildMessage(successTopic, requestId));

      expect(messageCallback).toHaveBeenCalledWith(successTopic.status, successTopic.message);
    });

    it('_onMessage removes once listener after first trigger', () => {
      expect.assertions(1);

      const messageCallback = jest.fn();
      ipcHandler.once(topic, messageCallback);
      ipcHandler._onMessage(buildMessage(successTopic, requestId));

      expect(ipcHandler._listeners[topic]).toBeUndefined();
    });
  });

  describe("IPCHandler:_addListener", () => {
    it('_addListener adds listener object to listeners', () => {
      expect.assertions(4);

      ipcHandler._addListener(topic, mockCallback, false);

      expect(ipcHandler._listeners[topic]).toBeDefined();
      expect(ipcHandler._listeners[topic]).toHaveLength(1);
      expect(ipcHandler._listeners[topic][0].callback).toBe(mockCallback);
      expect(ipcHandler._listeners[topic][0].once).toBeFalsy();
    });
  });
});
