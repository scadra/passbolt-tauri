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

// jsdom does not provide Fetch API globals; use node-fetch v2 exports.
const nodeFetch = require('node-fetch');
global.Response = nodeFetch.Response;
global.Headers = nodeFetch.Headers;
global.Request = nodeFetch.Request;

let originalFetchBackup,
  setFetchPolyfillPort;

describe('fetchPolyfill', () => {
  beforeEach(() => {
    jest.resetModules();
    // Save the real fetch before the polyfill overwrites it
    originalFetchBackup = jest.fn().mockResolvedValue(new Response('original'));
    window.fetch = originalFetchBackup;
    // Import the module fresh to re-run the polyfill side effect
    const polyfillModule = require('./fetchPolyfill');
    setFetchPolyfillPort = polyfillModule.setFetchPolyfillPort;
  });

  afterEach(() => {
    jest.clearAllMocks();
  });

  describe('fetchPolyfill:non-passbolt URLs', () => {
    it('should delegate non-passbolt URLs to original fetch', async() => {
      expect.assertions(1);
      await window.fetch('https://example.com/api');
      expect(originalFetchBackup).toHaveBeenCalledWith('https://example.com/api', {});
    });

    it('should delegate relative URLs to original fetch', async() => {
      expect.assertions(1);
      await window.fetch('/local/path');
      expect(originalFetchBackup).toHaveBeenCalledWith('/local/path', {});
    });
  });

  describe('fetchPolyfill:passbolt URLs without port', () => {
    it('should delegate to original fetch when no port is set', async() => {
      expect.assertions(1);
      await window.fetch('passbolt://abc.passbolt.local/apps/rendered-webview/dist/file.js');
      expect(originalFetchBackup).toHaveBeenCalled();
    });
  });

  describe('fetchPolyfill:passbolt URLs with port', () => {
    let mockPort;

    beforeEach(() => {
      mockPort = {
        request: jest.fn().mockResolvedValue({
          body: 'response content',
          encoding: 'text',
          status: 200,
          headers: {'content-type': 'text/plain'},
        }),
      };
      setFetchPolyfillPort(mockPort);
    });

    it('should extract asset path and route through IPC', async() => {
      expect.assertions(2);
      await window.fetch('passbolt://abc123.passbolt.local/apps/rendered-webview/dist/main.js');
      expect(mockPort.request).toHaveBeenCalledWith('passbolt.rendered.asset-fetch', 'main.js');
      expect(originalFetchBackup).not.toHaveBeenCalled();
    });

    it('should handle nested asset paths', async() => {
      expect.assertions(1);
      await window.fetch('passbolt://abc123.passbolt.local/apps/rendered-webview/dist/locales/en/common.json');
      expect(mockPort.request).toHaveBeenCalledWith('passbolt.rendered.asset-fetch', 'locales/en/common.json');
    });

    it('should return a Response with correct status and headers', async() => {
      expect.assertions(2);
      const response = await window.fetch('passbolt://abc123.passbolt.local/apps/rendered-webview/dist/style.css');
      expect(response.status).toBe(200);
      expect(response.headers.get('content-type')).toBe('text/plain');
    });

    it('should return text body for non-base64 encoding', async() => {
      expect.assertions(1);
      const response = await window.fetch('passbolt://abc123.passbolt.local/apps/rendered-webview/dist/file.txt');
      const text = await response.text();
      expect(text).toBe('response content');
    });

    it('should decode base64-encoded binary body', async() => {
      expect.assertions(1);
      const binaryContent = btoa('binary data');
      mockPort.request.mockResolvedValue({
        body: binaryContent,
        encoding: 'base64',
        status: 200,
        headers: {'content-type': 'application/octet-stream'},
      });
      const response = await window.fetch('passbolt://abc123.passbolt.local/apps/rendered-webview/dist/image.png');
      const arrayBuffer = await response.arrayBuffer();
      const decoded = new TextDecoder().decode(arrayBuffer);
      expect(decoded).toBe('binary data');
    });

    it('should delegate to original fetch when passbolt URL has no matching path', async() => {
      expect.assertions(2);
      await window.fetch('passbolt://abc123.passbolt.local/other/path');
      expect(originalFetchBackup).toHaveBeenCalled();
      expect(mockPort.request).not.toHaveBeenCalled();
    });

    it('should handle Request object input', async() => {
      expect.assertions(1);
      const request = new Request('passbolt://abc123.passbolt.local/apps/rendered-webview/dist/bundle.js');
      await window.fetch(request);
      expect(mockPort.request).toHaveBeenCalledWith('passbolt.rendered.asset-fetch', 'bundle.js');
    });
  });
});
