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

/*
 * We test the unwrapped class directly by requiring the source
 * and mocking the HOC wrappers to pass through.
 */
const mockHistory = {push: jest.fn()};
const mockResourceWorkspaceContext = {filter: {type: 'NONE'}};

jest.mock('react-router-dom', () => ({
  withRouter: Component => props => <Component {...props} history={mockHistory} />,
}));

jest.mock('passbolt-styleguide/src/shared/context/AppContext/AppContext', () => ({
  withAppContext: Component => props => <Component {...props} context={{}} />,
}));

jest.mock('passbolt-styleguide/src/react-extension/contexts/ResourceWorkspaceContext', () => ({
  ResourceWorkspaceFilterTypes: {
    NONE: 'NONE',
    ALL: 'ALL',
  },
  withResourceWorkspace: Component => props =>
    <Component {...props} resourceWorkspaceContext={mockResourceWorkspaceContext} />,
}));

// Import after mocks are set up
import ResourcesWebviewContext from './ResourcesWebviewContext';

describe('ResourcesWebviewContext', () => {
  let container;

  beforeEach(() => {
    container = document.createElement('div');
    document.body.appendChild(container);
    jest.clearAllMocks();
    mockHistory.push.mockReset();
    mockResourceWorkspaceContext.filter = {type: 'NONE'};
  });

  afterEach(() => {
    unmountComponentAtNode(container);
    container.remove();
    container = null;
  });

  describe('ResourcesWebviewContext:componentDidMount', () => {
    it('should register a storage event listener on mount', () => {
      expect.assertions(1);
      const spy = jest.spyOn(window, 'addEventListener');
      act(() => {
        render(<ResourcesWebviewContext />, container);
      });
      const storageCalls = spy.mock.calls.filter(call => call[0] === 'storage');
      expect(storageCalls.length).toBeGreaterThanOrEqual(1);
      spy.mockRestore();
    });
  });

  describe('ResourcesWebviewContext:componentWillUnmount', () => {
    it('should remove the storage event listener on unmount', () => {
      expect.assertions(1);
      const spy = jest.spyOn(window, 'removeEventListener');
      act(() => {
        render(<ResourcesWebviewContext />, container);
      });
      act(() => {
        unmountComponentAtNode(container);
      });
      const storageCalls = spy.mock.calls.filter(call => call[0] === 'storage');
      expect(storageCalls.length).toBeGreaterThanOrEqual(1);
      spy.mockRestore();
    });
  });

  describe('ResourcesWebviewContext:handleLocalStorageChange', () => {
    it('should navigate to /app/passwords when resources change and filter is NONE', () => {
      expect.assertions(1);
      act(() => {
        render(<ResourcesWebviewContext />, container);
      });

      act(() => {
        const storageEvent = new StorageEvent('storage', {
          key: 'resources',
          newValue: JSON.stringify([{id: 1}]),
        });
        window.dispatchEvent(storageEvent);
      });

      expect(mockHistory.push).toHaveBeenCalledWith({
        pathname: '/app/passwords',
        state: {filter: {type: 'ALL'}},
      });
    });

    it('should not navigate when resources change but filter is not NONE', () => {
      expect.assertions(1);
      mockResourceWorkspaceContext.filter = {type: 'ALL'};

      act(() => {
        render(<ResourcesWebviewContext />, container);
      });

      act(() => {
        const storageEvent = new StorageEvent('storage', {
          key: 'resources',
          newValue: JSON.stringify([{id: 1}]),
        });
        window.dispatchEvent(storageEvent);
      });

      expect(mockHistory.push).not.toHaveBeenCalled();
    });

    it('should not navigate when a different key changes', () => {
      expect.assertions(1);
      act(() => {
        render(<ResourcesWebviewContext />, container);
      });

      act(() => {
        const storageEvent = new StorageEvent('storage', {
          key: 'users',
          newValue: JSON.stringify([{id: 1}]),
        });
        window.dispatchEvent(storageEvent);
      });

      expect(mockHistory.push).not.toHaveBeenCalled();
    });
  });
});
