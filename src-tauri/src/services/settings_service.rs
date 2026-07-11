//! Settings service — persists user preferences (theme, locale, security token, private key)
//! to the OS keyring via `KeyringService`.

use log::warn;

use crate::models::account_metadata::SecurityToken;
use crate::models::ipc_message::IpcMessage;
use crate::services::key_validation;
use crate::services::keyring_service::KeyringService;

/// Update the theme, locale, or security token based on the IPC topic.
pub fn apply_vault_write(topic: &str, ipc: &IpcMessage) {
    let keyring = KeyringService::default();

    match topic {
        crate::config::BACKGROUND_SET_THEME => {
            if let Some(theme) = ipc.message.as_ref().and_then(|msg| msg.as_str()) {
                if let Err(error) = keyring.update_theme(theme) {
                    warn!("[SettingsService] Failed to update theme: {}", error);
                }
            }
        }
        crate::config::BACKGROUND_SET_LOCALE => {
            if let Some(locale) = ipc.message.as_ref().and_then(|msg| msg.as_str()) {
                if let Err(error) = keyring.update_locale(locale) {
                    warn!("[SettingsService] Failed to update locale: {}", error);
                }
            }
        }
        crate::config::BACKGROUND_SET_SECURITY_TOKEN => {
            let token: Option<SecurityToken> = ipc.message.as_ref()
                .and_then(|msg| serde_json::from_value(msg.clone()).ok());
            if let Some(token) = token {
                if let Err(error) = keyring.update_security_token(&token) {
                    warn!("[SettingsService] Failed to update security token: {}", error);
                }
            }
        }
        _ => {}
    }
}

/// Rotate the user's private key in the OS keyring.
///
/// Background sends the private key once its passphrase has changed. It is
/// written only if it is the key of the account and still protected by a
/// passphrase: any other key would lock the user out at the next sign-in, or
/// leave the key unprotected in the keyring.
///
/// Returns whether the keyring was updated.
pub fn rotate_private_key(armored_key: &str) -> bool {
    let keyring = KeyringService::default();
    let Some(metadata) = keyring.get_account_metadata() else {
        warn!("[SettingsService] No account to rotate the private key of");
        return false;
    };
    if let Err(error) =
        key_validation::check_rotated_private_key(armored_key, &metadata.user_public_armored_key)
    {
        warn!("[SettingsService] Refusing the rotated private key: {}", error);
        return false;
    }
    if let Err(error) = keyring.update_private_key(armored_key) {
        warn!("[SettingsService] Failed to rotate key: {}", error);
        return false;
    }
    true
}
