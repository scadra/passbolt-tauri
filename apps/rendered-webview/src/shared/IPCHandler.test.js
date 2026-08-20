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
 * @since         1.0.0
 */

import {buildMessage, errorTopic, requestId, successTopic, topic} from './IPCHander.test.data';

const mockUnlisten = jest.fn();
const mockTauriEmit = jest.fn();

jest.mock('@tauri-apps/api/event', () => ({
  listen: jest.fn(() => Promise.resolve(mockUnlisten)),
  emit: (...args) => mockTauriEmit(...args),
}));

jest.mock('uuid', () => ({
  v4: () => 'mock-uuid-1234',
}));

// Import after mocks are set up
const {default: IPCHandler} = require('./IPCHandler');

describe('IPCHandler', () => {
  let ipcHandler;
  const mockCallback = jest.fn();

  beforeEach(async() => {
    ipcHandler = new IPCHandler();
    // Wait for initListener async to complete
    await new Promise(resolve => setTimeout(resolve, 0));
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
    it('should emit via tauriEmit with correct IPC payload', async() => {
      expect.assertions(1);

      await ipcHandler.emit(topic, successTopic.status, successTopic.message);

      expect(mockTauriEmit).toHaveBeenCalledWith('rendered-ipc-message', successTopic);
    });

    it('should correctly form ipc for topic and message', async() => {
      expect.assertions(1);

      await ipcHandler.emit(topic, successTopic.message);

      expect(mockTauriEmit).toHaveBeenCalledWith('rendered-ipc-message', {
        topic: topic,
        status: null,
        message: successTopic.message,
      });
    });

    it('should pass the raw requestArgs if the first argument is not a string', async() => {
      expect.assertions(1);

      const data = {some: 'data'};
      await ipcHandler.emit(data);

      expect(mockTauriEmit).toHaveBeenCalledWith('rendered-ipc-message', data);
    });

    it('should correctly form ipc for topic and SUCCESS status', async() => {
      expect.assertions(1);

      await ipcHandler.emit(topic, 'SUCCESS');

      expect(mockTauriEmit).toHaveBeenCalledWith('rendered-ipc-message', {
        topic: topic,
        status: 'SUCCESS',
        message: null
      });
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

      const spy = jest.spyOn(ipcHandler, '_addListener');

      ipcHandler.request({message: topic}, mockCallback);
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
    it('should register a listener on rendered-ipc-forward via Tauri listen', () => {
      expect.assertions(1);
      const {listen} = require('@tauri-apps/api/event');
      expect(listen).toHaveBeenCalledWith('rendered-ipc-forward', expect.any(Function));
    });
  });

  describe("IPCHandler:_onMessage", () => {
    it('_onMessage triggers registered callbacks with correct arguments', () => {
      expect.assertions(1);

      const messageCallback = jest.fn();
      ipcHandler.on(topic, messageCallback);
      ipcHandler._onMessage(buildMessage(successTopic, requestId));

      // When both requestId and status are present, callback receives (status, message)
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
