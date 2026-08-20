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

// Import the polyfill to register its event listeners
require('./browserSecurityPolyfill');

/**
 * Helper to dispatch a keyboard event and return whether it was prevented.
 */
function dispatchKeydown(keyOptions) {
  const event = new KeyboardEvent('keydown', {
    bubbles: true,
    cancelable: true,
    ...keyOptions,
  });
  const preventDefaultSpy = jest.spyOn(event, 'preventDefault');
  window.dispatchEvent(event);
  return preventDefaultSpy.mock.calls.length > 0;
}

describe('browserSecurityPolyfill', () => {
  describe('browserSecurityPolyfill:blocked keyboard shortcuts', () => {
    it('should block Cmd+R (reload on macOS)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'r', metaKey: true});
      expect(blocked).toBe(true);
    });

    it('should block Ctrl+R (reload on Windows/Linux)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'r', ctrlKey: true});
      expect(blocked).toBe(true);
    });

    it('should block Cmd+Shift+R (hard reload on macOS)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'R', metaKey: true, shiftKey: true});
      expect(blocked).toBe(true);
    });

    it('should block Cmd+F (find on macOS)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'f', metaKey: true});
      expect(blocked).toBe(true);
    });

    it('should block Ctrl+F (find on Windows/Linux)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'f', ctrlKey: true});
      expect(blocked).toBe(true);
    });

    it('should block Cmd+P (print on macOS)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'p', metaKey: true});
      expect(blocked).toBe(true);
    });

    it('should block Cmd+U (view source on macOS)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'u', metaKey: true});
      expect(blocked).toBe(true);
    });

    it('should block Cmd+O (open file on macOS)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'o', metaKey: true});
      expect(blocked).toBe(true);
    });

    it('should block Cmd+J (downloads on macOS)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'j', metaKey: true});
      expect(blocked).toBe(true);
    });
  });

  describe('browserSecurityPolyfill:blocked F-keys', () => {
    it('should block F3 (find)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'F3'});
      expect(blocked).toBe(true);
    });

    it('should block F5 (reload)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'F5'});
      expect(blocked).toBe(true);
    });

    it('should block F10 (Windows context menu)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'F10'});
      expect(blocked).toBe(true);
    });
  });

  describe('browserSecurityPolyfill:allowed keyboard shortcuts', () => {
    it('should not block Cmd+C (copy)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'c', metaKey: true});
      expect(blocked).toBe(false);
    });

    it('should not block Cmd+V (paste)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'v', metaKey: true});
      expect(blocked).toBe(false);
    });

    it('should not block Cmd+A (select all)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'a', metaKey: true});
      expect(blocked).toBe(false);
    });

    it('should not block Tab (focus navigation)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'Tab'});
      expect(blocked).toBe(false);
    });

    it('should not block regular letter keys', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'a'});
      expect(blocked).toBe(false);
    });

    it('should not block Cmd+Z (undo)', () => {
      expect.assertions(1);
      const blocked = dispatchKeydown({key: 'z', metaKey: true});
      expect(blocked).toBe(false);
    });
  });

  describe('browserSecurityPolyfill:context menu', () => {
    it('should block the native context menu', () => {
      expect.assertions(1);
      const event = new Event('contextmenu', {
        bubbles: true,
        cancelable: true,
      });
      const preventDefaultSpy = jest.spyOn(event, 'preventDefault');
      document.dispatchEvent(event);
      expect(preventDefaultSpy).toHaveBeenCalled();
    });
  });
});
