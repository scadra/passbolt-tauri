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
import RenderedWebview from './RenderedWebview';

describe('RenderedWebview', () => {
  let container,
    mockPort;

  beforeEach(() => {
    container = document.createElement('div');
    document.body.appendChild(container);
    mockPort = {
      on: jest.fn(),
      emit: jest.fn(),
      request: jest.fn().mockResolvedValue(undefined),
    };
  });

  afterEach(() => {
    unmountComponentAtNode(container);
    container.remove();
    container = null;
    jest.clearAllMocks();
  });

  describe('RenderedWebview:render', () => {
    it('should render children', () => {
      expect.assertions(1);
      act(() => {
        render(
          <RenderedWebview port={mockPort}>
            <span id="test-child">Hello</span>
          </RenderedWebview>,
          container
        );
      });
      expect(container.querySelector('#test-child').textContent).toBe('Hello');
    });
  });

  describe('RenderedWebview:componentDidMount', () => {
    it('should register 3 IPC listeners on mount', () => {
      expect.assertions(4);
      act(() => {
        render(<RenderedWebview port={mockPort} />, container);
      });
      expect(mockPort.on).toHaveBeenCalledTimes(3);
      expect(mockPort.on).toHaveBeenCalledWith('passbolt.rendered.localstorage-update', expect.any(Function));
      expect(mockPort.on).toHaveBeenCalledWith('passbolt.rendered.localstorage-clear', expect.any(Function));
      expect(mockPort.on).toHaveBeenCalledWith('passbolt.rendered.localstorage-delete', expect.any(Function));
    });
  });

  describe('RenderedWebview:handleLocalStorageUpdate', () => {
    it('should dispatch a StorageEvent with key and value', () => {
      expect.assertions(2);
      const dispatchSpy = jest.spyOn(window, 'dispatchEvent');
      act(() => {
        render(<RenderedWebview port={mockPort} />, container);
      });
      const handleUpdate = mockPort.on.mock.calls.find(
        call => call[0] === 'passbolt.rendered.localstorage-update'
      )[1];

      act(() => {
        handleUpdate({key: 'users', value: JSON.stringify([{id: 1}])});
      });

      const storageEvent = dispatchSpy.mock.calls.find(
        call => call[0] instanceof StorageEvent
      );
      expect(storageEvent).toBeDefined();
      expect(storageEvent[0].key).toBe('users');
      dispatchSpy.mockRestore();
    });

    it('should send is-ready request on first resources update', () => {
      expect.assertions(1);
      act(() => {
        render(<RenderedWebview port={mockPort} />, container);
      });
      const handleUpdate = mockPort.on.mock.calls.find(
        call => call[0] === 'passbolt.rendered.localstorage-update'
      )[1];

      act(() => {
        handleUpdate({key: 'resources', value: JSON.stringify([])});
      });

      expect(mockPort.request).toHaveBeenCalledWith('passbolt.rendered.is-ready');
    });

    it('should send is-ready only once even on multiple resources updates', () => {
      expect.assertions(1);
      act(() => {
        render(<RenderedWebview port={mockPort} />, container);
      });
      const handleUpdate = mockPort.on.mock.calls.find(
        call => call[0] === 'passbolt.rendered.localstorage-update'
      )[1];

      // First update triggers is-ready and sets isReady state
      act(() => {
        handleUpdate({key: 'resources', value: JSON.stringify([])});
      });
      // Second update should be guarded by isReady === true
      act(() => {
        handleUpdate({key: 'resources', value: JSON.stringify([{id: 1}])});
      });

      expect(mockPort.request).toHaveBeenCalledTimes(1);
    });

    it('should not send is-ready for non-resources keys', () => {
      expect.assertions(1);
      act(() => {
        render(<RenderedWebview port={mockPort} />, container);
      });
      const handleUpdate = mockPort.on.mock.calls.find(
        call => call[0] === 'passbolt.rendered.localstorage-update'
      )[1];

      act(() => {
        handleUpdate({key: 'users', value: JSON.stringify([])});
      });

      expect(mockPort.request).not.toHaveBeenCalled();
    });
  });

  describe('RenderedWebview:handleLocalStorageClear', () => {
    it('should not throw when called', () => {
      expect.assertions(1);
      act(() => {
        render(<RenderedWebview port={mockPort} />, container);
      });
      const handleClear = mockPort.on.mock.calls.find(
        call => call[0] === 'passbolt.rendered.localstorage-clear'
      )[1];

      expect(() => {
        act(() => { handleClear(); });
      }).not.toThrow();
    });
  });

  describe('RenderedWebview:handleLocalStorageDelete', () => {
    it('should not throw when called', () => {
      expect.assertions(1);
      act(() => {
        render(<RenderedWebview port={mockPort} />, container);
      });
      const handleDelete = mockPort.on.mock.calls.find(
        call => call[0] === 'passbolt.rendered.localstorage-delete'
      )[1];

      expect(() => {
        act(() => { handleDelete({key: 'some_key'}); });
      }).not.toThrow();
    });
  });
});
