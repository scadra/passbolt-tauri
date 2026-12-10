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

const mockOpenUrl = jest.fn().mockResolvedValue(undefined);

jest.mock('@tauri-apps/plugin-opener', () => ({
  openUrl: mockOpenUrl,
}));

let originalWindowOpen;

describe('externalLinkPolyfill', () => {
  beforeEach(() => {
    jest.resetModules();
    jest.clearAllMocks();
    // Save original window.open
    originalWindowOpen = jest.fn().mockReturnValue({});
    window.open = originalWindowOpen;
    // Re-import polyfill to re-run side effects with fresh window.open
    require('./externalLinkPolyfill');
  });

  describe('externalLinkPolyfill:window.open override', () => {
    it('should route external http URL through openUrl', () => {
      expect.assertions(1);
      window.open('https://www.example.com');
      expect(mockOpenUrl).toHaveBeenCalledWith('https://www.example.com');
    });

    it('should route external http URL and return a mock window object', () => {
      expect.assertions(2);
      const result = window.open('https://www.example.com');
      expect(result.closed).toBe(true);
      expect(typeof result.close).toBe('function');
    });

    it('should not route same-host URLs through openUrl', () => {
      expect.assertions(2);
      /*
       * jsdom defaults to about:blank, so localhost URLs are same-host in tests context
       * but any non-http URL won't match external check
       */
      window.open('/internal/path');
      expect(mockOpenUrl).not.toHaveBeenCalled();
      expect(originalWindowOpen).toHaveBeenCalledWith('/internal/path', undefined, undefined);
    });

    it('should not route passbolt protocol URLs through openUrl', () => {
      expect.assertions(1);
      window.open('passbolt://local/path');
      expect(mockOpenUrl).not.toHaveBeenCalled();
    });

    it('should not route null URL through openUrl', () => {
      expect.assertions(1);
      window.open(null);
      expect(mockOpenUrl).not.toHaveBeenCalled();
    });
  });

  describe('externalLinkPolyfill:anchor click interception', () => {
    it('should intercept clicks on anchors with external href', () => {
      expect.assertions(2);
      const anchor = document.createElement('a');
      anchor.setAttribute('href', 'https://www.external-site.com');
      document.body.appendChild(anchor);

      const clickEvent = new MouseEvent('click', {bubbles: true, cancelable: true});
      const preventDefaultSpy = jest.spyOn(clickEvent, 'preventDefault');
      anchor.dispatchEvent(clickEvent);

      expect(preventDefaultSpy).toHaveBeenCalled();
      expect(mockOpenUrl).toHaveBeenCalledWith('https://www.external-site.com');

      document.body.removeChild(anchor);
    });

    it('should intercept clicks on child elements of external anchors', () => {
      expect.assertions(1);
      const anchor = document.createElement('a');
      anchor.setAttribute('href', 'https://www.external-site.com');
      const span = document.createElement('span');
      span.textContent = 'Click me';
      anchor.appendChild(span);
      document.body.appendChild(anchor);

      const clickEvent = new MouseEvent('click', {bubbles: true, cancelable: true});
      span.dispatchEvent(clickEvent);

      expect(mockOpenUrl).toHaveBeenCalledWith('https://www.external-site.com');

      document.body.removeChild(anchor);
    });

    it('should not intercept clicks on anchors with internal href', () => {
      expect.assertions(1);
      const anchor = document.createElement('a');
      anchor.setAttribute('href', '/internal/page');
      document.body.appendChild(anchor);

      const clickEvent = new MouseEvent('click', {bubbles: true, cancelable: true});
      anchor.dispatchEvent(clickEvent);

      expect(mockOpenUrl).not.toHaveBeenCalled();

      document.body.removeChild(anchor);
    });

    it('should not intercept clicks on non-anchor elements', () => {
      expect.assertions(1);
      const button = document.createElement('button');
      document.body.appendChild(button);

      const clickEvent = new MouseEvent('click', {bubbles: true, cancelable: true});
      button.dispatchEvent(clickEvent);

      expect(mockOpenUrl).not.toHaveBeenCalled();

      document.body.removeChild(button);
    });
  });
});
