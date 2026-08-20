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
