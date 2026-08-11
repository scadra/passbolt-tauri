// Passbolt ~ Open source password manager for teams
// Copyright (c) Passbolt SA (https://www.passbolt.com)
//
// Licensed under GNU Affero General Public License version 3 of the or any later version.
// For full copyright and license information, please see the LICENSE.txt
// Redistributions of files must retain the above copyright notice.
//
// @copyright     Copyright (c) Passbolt SA (https://www.passbolt.com)
// @license       https://opensource.org/licenses/AGPL-3.0 AGPL License
// @link          https://www.passbolt.com Passbolt(tm)
// @since         0.1.0

use crate::models::app_mode::AppMode;
use crate::models::webview_target::WebviewTarget;

/// All context needed to generate a CSP-hardened index HTML.
pub struct IndexContext<'a> {
    pub target: &'a WebviewTarget,
    pub mode: &'a AppMode,
    pub uuid: &'a str,
    pub trusted_domain: Option<&'a str>,
    pub isolation_schema: Option<&'a str>,
}
