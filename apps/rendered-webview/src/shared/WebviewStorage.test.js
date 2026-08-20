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

import WebviewStorage from './WebviewStorage';
import {renderedStore} from './IPCHandler';

describe('WebviewStorage', () => {
  let webviewStorage;

  beforeEach(() => {
    webviewStorage = new WebviewStorage();
    renderedStore.clear();
    sessionStorage.clear();
  });

  afterEach(() => {
    jest.clearAllMocks();
    // Clean up any remaining window storage listeners
    if (webviewStorage._storageEventListener) {
      window.removeEventListener('storage', webviewStorage._storageEventListener);
    }
  });

  describe('WebviewStorage:getStorage', () => {
    it('should read a value from renderedStore', async() => {
      expect.assertions(1);
      renderedStore.set('resources', JSON.stringify({id: 1}));
      const result = await webviewStorage.getStorage('resources');
      expect(result).toEqual({resources: {id: 1}});
    });

    it('should fall back to sessionStorage when renderedStore has no entry', async() => {
      expect.assertions(1);
      sessionStorage.setItem('_passbolt_data', JSON.stringify({config: {theme: 'default'}}));
      const result = await webviewStorage.getStorage('_passbolt_data');
      expect(result).toEqual({_passbolt_data: {config: {theme: 'default'}}});
    });

    it('should return null when neither renderedStore nor sessionStorage has the key', async() => {
      expect.assertions(1);
      const result = await webviewStorage.getStorage('missing_key');
      expect(result).toEqual({missing_key: null});
    });

    it('should extract the first element when key is an array', async() => {
      expect.assertions(1);
      renderedStore.set('_passbolt_data', JSON.stringify({config: {}}));
      const result = await webviewStorage.getStorage(['_passbolt_data']);
      expect(result).toEqual({_passbolt_data: {config: {}}});
    });

    it('should return raw value when JSON parsing fails', async() => {
      expect.assertions(1);
      renderedStore.set('bad_json', 'not-valid-json{');
      const result = await webviewStorage.getStorage('bad_json');
      expect(result).toEqual({bad_json: 'not-valid-json{'});
    });

    it('should prioritize renderedStore over sessionStorage', async() => {
      expect.assertions(1);
      renderedStore.set('_passbolt_data', JSON.stringify({source: 'store'}));
      sessionStorage.setItem('_passbolt_data', JSON.stringify({source: 'session'}));
      const result = await webviewStorage.getStorage('_passbolt_data');
      expect(result).toEqual({_passbolt_data: {source: 'store'}});
    });
  });

  describe('WebviewStorage:setStorage', () => {
    it('should write JSON-stringified value to renderedStore', () => {
      expect.assertions(1);
      webviewStorage.setStorage('testKey', {value: 42});
      expect(renderedStore.get('testKey')).toBe(JSON.stringify({value: 42}));
    });

    it('should trigger storage event listeners when a listener is registered', () => {
      expect.assertions(1);
      const listener = jest.fn();
      webviewStorage.storage.onChanged.addListener(listener);
      webviewStorage.setStorage('testKey', {value: 42});
      expect(listener).toHaveBeenCalledWith(
        expect.objectContaining({
          testKey: {newValue: {value: 42}}
        })
      );
    });
  });

  describe('WebviewStorage:removeStorage', () => {
    it('should delete the key from renderedStore', () => {
      expect.assertions(1);
      renderedStore.set('toRemove', 'value');
      webviewStorage.removeStorage('toRemove');
      expect(renderedStore.has('toRemove')).toBe(false);
    });

    it('should trigger storage event with null newValue', () => {
      expect.assertions(1);
      const listener = jest.fn();
      webviewStorage.storage.onChanged.addListener(listener);
      webviewStorage.removeStorage('toRemove');
      expect(listener).toHaveBeenCalledWith(
        expect.objectContaining({
          toRemove: {newValue: null}
        })
      );
    });
  });

  describe('WebviewStorage:clearStorage', () => {
    it('should clear all entries from renderedStore', () => {
      expect.assertions(1);
      renderedStore.set('key1', 'val1');
      renderedStore.set('key2', 'val2');
      webviewStorage.clearStorage();
      expect(renderedStore.size).toBe(0);
    });

    it('should not trigger listeners because key is null', () => {
      expect.assertions(1);
      const listener = jest.fn();
      webviewStorage.storage.onChanged.addListener(listener);
      webviewStorage.clearStorage();
      /*
       * _triggerStorageEvent is called with key=null, but the listener
       * skips when event.key is null
       */
      expect(listener).not.toHaveBeenCalled();
    });
  });

  describe('WebviewStorage:storage.onChanged.addListener', () => {
    it('should register a callback', () => {
      expect.assertions(1);
      const listener = jest.fn();
      webviewStorage.storage.onChanged.addListener(listener);
      expect(webviewStorage._listeners).toContain(listener);
    });

    it('should not add the same callback twice', () => {
      expect.assertions(1);
      const listener = jest.fn();
      webviewStorage.storage.onChanged.addListener(listener);
      webviewStorage.storage.onChanged.addListener(listener);
      expect(webviewStorage._listeners).toHaveLength(1);
    });

    it('should create a window storage event listener on first add', () => {
      expect.assertions(1);
      const spy = jest.spyOn(window, 'addEventListener');
      const listener = jest.fn();
      webviewStorage.storage.onChanged.addListener(listener);
      expect(spy).toHaveBeenCalledWith('storage', expect.any(Function));
      spy.mockRestore();
    });

    it('should not create a second window listener on subsequent adds', () => {
      expect.assertions(1);
      const spy = jest.spyOn(window, 'addEventListener');
      const listenerA = jest.fn();
      const listenerB = jest.fn();
      webviewStorage.storage.onChanged.addListener(listenerA);
      webviewStorage.storage.onChanged.addListener(listenerB);
      // addEventListener for 'storage' should be called only once
      const storageCalls = spy.mock.calls.filter(call => call[0] === 'storage');
      expect(storageCalls).toHaveLength(1);
      spy.mockRestore();
    });
  });

  describe('WebviewStorage:storage.onChanged.removeListener', () => {
    it('should remove a registered callback', () => {
      expect.assertions(1);
      const listener = jest.fn();
      webviewStorage.storage.onChanged.addListener(listener);
      webviewStorage.storage.onChanged.removeListener(listener);
      expect(webviewStorage._listeners).toHaveLength(0);
    });

    it('should clean up the window storage listener when last callback removed', () => {
      expect.assertions(1);
      const spy = jest.spyOn(window, 'removeEventListener');
      const listener = jest.fn();
      webviewStorage.storage.onChanged.addListener(listener);
      webviewStorage.storage.onChanged.removeListener(listener);
      expect(spy).toHaveBeenCalledWith('storage', expect.any(Function));
      spy.mockRestore();
    });

    it('should not remove window listener if other callbacks remain', () => {
      expect.assertions(2);
      const spy = jest.spyOn(window, 'removeEventListener');
      const listenerA = jest.fn();
      const listenerB = jest.fn();
      webviewStorage.storage.onChanged.addListener(listenerA);
      webviewStorage.storage.onChanged.addListener(listenerB);
      webviewStorage.storage.onChanged.removeListener(listenerA);
      const storageCalls = spy.mock.calls.filter(call => call[0] === 'storage');
      expect(storageCalls).toHaveLength(0);
      expect(webviewStorage._storageEventListener).not.toBeNull();
      spy.mockRestore();
    });

    it('should be a no-op for an unregistered callback', () => {
      expect.assertions(1);
      const listener = jest.fn();
      webviewStorage.storage.onChanged.removeListener(listener);
      expect(webviewStorage._listeners).toHaveLength(0);
    });
  });

  describe('WebviewStorage:storage.onChanged listener receives changes', () => {
    it('should receive parsed JSON newValue when storage event fires', () => {
      expect.assertions(1);
      const listener = jest.fn();
      webviewStorage.storage.onChanged.addListener(listener);

      // Simulate a window storage event
      const storageEvent = new Event('storage');
      storageEvent.key = 'resources';
      storageEvent.newValue = JSON.stringify([{id: 1}]);
      window.dispatchEvent(storageEvent);

      expect(listener).toHaveBeenCalledWith({
        resources: {newValue: [{id: 1}]}
      });
    });

    it('should receive raw newValue when JSON parsing fails', () => {
      expect.assertions(1);
      const listener = jest.fn();
      webviewStorage.storage.onChanged.addListener(listener);

      const storageEvent = new Event('storage');
      storageEvent.key = 'badKey';
      storageEvent.newValue = 'not-json{';
      window.dispatchEvent(storageEvent);

      expect(listener).toHaveBeenCalledWith({
        badKey: {newValue: 'not-json{'}
      });
    });
  });
});
