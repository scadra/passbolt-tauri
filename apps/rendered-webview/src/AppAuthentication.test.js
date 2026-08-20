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

import React from 'react';
import {render, unmountComponentAtNode} from 'react-dom';
import {act} from 'react-dom/test-utils';
import AppAuthentication from './AppAuthentication';

// Mock styleguide components to avoid deep render tree
jest.mock('passbolt-styleguide/src/shared/context/AppContext/AppContext', () => ({
  __esModule: true,
  default: {
    Provider: ({children}) => children,
    Consumer: ({children}) => children({}),
  },
}));

jest.mock('passbolt-styleguide/src/react-extension/components/Common/Internationalisation/TranslationProvider', () => ({
  __esModule: true,
  default: ({children}) => children,
}));

jest.mock('passbolt-styleguide/src/react-extension/contexts/Authentication/AuthenticationLoginContext', () => ({
  __esModule: true,
  default: ({children}) => children,
}));

jest.mock('passbolt-styleguide/src/react-extension/components/Common/Footer/Footer', () => ({
  __esModule: true,
  default: () => null,
}));

jest.mock('./components/OrchestrateLoginBoxMain', () => ({
  __esModule: true,
  default: () => null,
}));

jest.mock('./components/RenderedWebview', () => ({
  __esModule: true,
  default: ({children}) => <div>{children}</div>,
}));

jest.mock('passbolt-styleguide/src/img/svg/logo.svg', () => ({
  __esModule: true,
  default: () => null,
}));

jest.mock('passbolt-styleguide/src/shared/lib/Settings/SiteSettings', () => jest.fn().mockImplementation(settings => ({settings: settings, getServerTimezone: () => 'UTC'})));

jest.mock('passbolt-styleguide/src/shared/lib/Settings/UserSettings', () => jest.fn().mockImplementation(config => ({config})));

describe('AppAuthentication', () => {
  let container,
    mockPort,
    mockStorage;

  beforeEach(() => {
    container = document.createElement('div');
    document.body.appendChild(container);

    mockPort = {
      on: jest.fn(),
      emit: jest.fn(),
      request: jest.fn().mockResolvedValue(undefined),
    };

    mockStorage = {
      local: {
        get: jest.fn().mockResolvedValue({_passbolt_data: null}),
      },
    };
  });

  afterEach(() => {
    unmountComponentAtNode(container);
    container.remove();
    container = null;
    jest.clearAllMocks();
  });

  describe('AppAuthentication:componentDidMount', () => {
    it('should register a listener for background.is-ready', () => {
      expect.assertions(1);
      act(() => {
        render(<AppAuthentication port={mockPort} storage={mockStorage} />, container);
      });
      expect(mockPort.on).toHaveBeenCalledWith('passbolt.background.is-ready', expect.any(Function));
    });

    it('should emit rendered.is-ready on mount', () => {
      expect.assertions(1);
      act(() => {
        render(<AppAuthentication port={mockPort} storage={mockStorage} />, container);
      });
      expect(mockPort.emit).toHaveBeenCalledWith('passbolt.rendered.is-ready');
    });
  });

  describe('AppAuthentication:handleBackgroundReady', () => {
    it('should request site settings when background is ready', async() => {
      expect.assertions(1);
      mockPort.request.mockImplementation(topic => {
        if (topic === 'passbolt.organization-settings.get') {
          return Promise.resolve({app: {url: 'https://passbolt.local'}});
        }
        if (topic === 'passbolt.addon.get-version') {
          return Promise.resolve('1.0.0');
        }
        if (topic === 'passbolt.locale.get') {
          return Promise.resolve({locale: 'en-UK'});
        }
        return Promise.resolve(undefined);
      });

      await act(async() => {
        render(<AppAuthentication port={mockPort} storage={mockStorage} />, container);
      });

      // Trigger the background.is-ready callback
      const handleBackgroundReady = mockPort.on.mock.calls.find(
        call => call[0] === 'passbolt.background.is-ready'
      )[1];

      await act(async() => {
        await handleBackgroundReady();
      });

      expect(mockPort.request).toHaveBeenCalledWith('passbolt.organization-settings.get');
    });

    it('should request extension version when background is ready', async() => {
      expect.assertions(1);
      mockPort.request.mockResolvedValue({locale: 'en-UK'});

      await act(async() => {
        render(<AppAuthentication port={mockPort} storage={mockStorage} />, container);
      });

      const handleBackgroundReady = mockPort.on.mock.calls.find(
        call => call[0] === 'passbolt.background.is-ready'
      )[1];

      await act(async() => {
        await handleBackgroundReady();
      });

      expect(mockPort.request).toHaveBeenCalledWith('passbolt.addon.get-version');
    });

    it('should request locale when background is ready', async() => {
      expect.assertions(1);
      mockPort.request.mockResolvedValue({locale: 'fr-FR'});

      await act(async() => {
        render(<AppAuthentication port={mockPort} storage={mockStorage} />, container);
      });

      const handleBackgroundReady = mockPort.on.mock.calls.find(
        call => call[0] === 'passbolt.background.is-ready'
      )[1];

      await act(async() => {
        await handleBackgroundReady();
      });

      expect(mockPort.request).toHaveBeenCalledWith('passbolt.locale.get');
    });

    it('should remove temporary skeleton from DOM', async() => {
      expect.assertions(1);
      const skeleton = document.createElement('div');
      skeleton.id = 'temporary-skeleton';
      document.body.appendChild(skeleton);

      mockPort.request.mockResolvedValue({locale: 'en-UK'});

      await act(async() => {
        render(<AppAuthentication port={mockPort} storage={mockStorage} />, container);
      });

      const handleBackgroundReady = mockPort.on.mock.calls.find(
        call => call[0] === 'passbolt.background.is-ready'
      )[1];

      await act(async() => {
        await handleBackgroundReady();
      });

      expect(document.getElementById('temporary-skeleton')).toBeNull();
    });
  });

  describe('AppAuthentication:initializeUserSettings', () => {
    it('should initialize user settings from storage when data is available', async() => {
      expect.assertions(1);
      mockStorage.local.get.mockResolvedValue({
        _passbolt_data: {config: {'user.settings.theme': 'default'}},
      });
      mockPort.request.mockImplementation(topic => {
        if (topic === 'passbolt.organization-settings.get') {
          return Promise.resolve({app: {url: 'https://passbolt.local'}});
        }
        if (topic === 'passbolt.addon.get-version') {
          return Promise.resolve('1.0.0');
        }
        if (topic === 'passbolt.locale.get') {
          return Promise.resolve({locale: 'en-UK'});
        }
        return Promise.resolve(undefined);
      });

      await act(async() => {
        render(<AppAuthentication port={mockPort} storage={mockStorage} />, container);
      });

      const handleBackgroundReady = mockPort.on.mock.calls.find(
        call => call[0] === 'passbolt.background.is-ready'
      )[1];

      await act(async() => {
        await handleBackgroundReady();
      });

      expect(mockStorage.local.get).toHaveBeenCalledWith(['_passbolt_data']);
    });
  });

  describe('AppAuthentication:initLocale', () => {
    it('should default to en-UK when locale response has no locale', async() => {
      expect.assertions(1);
      mockPort.request.mockImplementation(topic => {
        if (topic === 'passbolt.locale.get') {
          return Promise.resolve({});
        }
        return Promise.resolve({});
      });

      let instance;
      await act(async() => {
        const ref = React.createRef();
        render(<AppAuthentication ref={ref} port={mockPort} storage={mockStorage} />, container);
        instance = ref.current;
      });

      const handleBackgroundReady = mockPort.on.mock.calls.find(
        call => call[0] === 'passbolt.background.is-ready'
      )[1];

      await act(async() => {
        await handleBackgroundReady();
      });

      // Verify locale defaulted to en-UK by checking state
      expect(instance.state.locale).toBe('en-UK');
    });
  });
});
