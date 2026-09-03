---
title: Fixes kept on top
sidebar_position: 3
---

# Fixes kept on top

Read, fix by fix, the security work of the old `master` that this branch keeps on top of
passbolt-desktop: what it does, why, where, and what now behaves differently.

passbolt-desktop had the same gap for each of these, so each fix was cherry-picked with its tests.
The **Commit on master** column gives the original commit; the body of the cherry-pick on this
branch says `(cherry picked from commit ...)`. Two fixes were written for this branch only, and
say so.

## HTTP proxy

All in `src-tauri/src/services/http_fetch_service.rs`, tested in
`src-tauri/tests/services/http_fetch_service.rs`.

| Fix | Why | Code | What changes for you | Commit on master |
|---|---|---|---|---|
| Name the two destinations | The Passbolt server and the pwned passwords API are both allowed, but must not be treated alike. | `RequestOrigin` (`Trusted`, `PwnedPasswords`), `classify_origin` | Nothing by itself: the next fixes use it. A URL that is neither is still refused with a 403 built by the proxy. | `60d004a` |
| Session cookies to the Passbolt server only | The cookie jar has no notion of domain: the session cookie and the CSRF token went with every allowed request, the pwned passwords API included. | `session_cookie_header` | Requests to `api.pwnedpasswords.com` carry no `Cookie` header. | `65bbbb5` |
| Credential headers dropped on third-party requests | A caller could set `Cookie`, `Authorization`, `Proxy-Authorization` or `X-CSRF-Token` on a request to a third party. | `CREDENTIAL_HEADERS`, `forwardable_headers` | These four headers are removed, whatever their case, from any request that does not go to the Passbolt server. | `0e1fa7d` |
| Third-party cookies ignored | A `Set-Cookie` from the pwned passwords API went into the jar, then to the Passbolt server as part of its session. | `harvest_cookies` | Only responses of the Passbolt server write to the cookie jar. | `f9acff8` |
| No cookie values or bodies in debug logs | Debug builds printed the first characters of each cookie and of each response body. | `harvest_cookies`, `handle_fetch` | Debug traces show the cookie name (`Cookie harvested: NAME`) and the body size (`(NB)`) only. | `4c422cc` |
| Same-origin redirects only | The destination was checked once, on the URL the caller gave; the default client then followed any redirect. | `same_origin_redirect_policy`, `build_http_client`, `MAX_REDIRECTS` (10); the client lives in `AppState.http_client` | A redirect to another origin is **no longer followed**: the 3xx response goes back to Background as it is. Same-origin redirects are followed up to ten times. The app refuses to start if the client cannot be built. | `5e7f6ac` |

## Account import

| Fix | Why | Code | What changes for you | Commit on master |
|---|---|---|---|---|
| Track a pending import | Only an account imported in this run and not signed in yet may be removed by a failed sign-in. | `NavigationState::set_import_pending`, `is_import_pending` in `src-tauri/src/state/navigation_state.rs` | Nothing by itself. | `98bdd23` |
| Roll back only a pending import | Background reports every sign-in failure with `passbolt.background.authentication-error`, a mistyped passphrase included, and each one removed the account from the keyring. | `account_service::can_rollback_import`, `rollback_import` | **A failed sign-in no longer wipes the account.** Only the first sign-in right after an import can roll it back. | `db3fc04` |
| End the pending import at sign-in | After the first successful sign-in, with or without MFA, the account is established. | `auth_service::mark_signed_in` | Later failures keep the account. | `d45f44f` |

## IPC

| Fix | Why | Code | What changes for you | Commit on master |
|---|---|---|---|---|
| Reserved topics | The whitelist was the same in both directions: Rendered could send `passbolt.account.set-current` or `passbolt.background.store-passphrase`, and Rust forwarded them to Background as its own. | `AllowedTopics::is_allowed_from_rendered` and its 22 reserved topics in `src-tauri/src/models/messaging.rs`; the check in `RenderedTopicService::handle` | Rendered **and the tray popup** get a `warn!` and a dropped message when they send a reserved topic: both go through `RenderedTopicService`. | `ce6bc73`, `e869ea5` |
| Request IDs kept 30 minutes | Responses to unknown IDs are now dropped, so a long import, share or group update must still find its ID. | `REQUEST_ID_TTL_SECONDS = 1800` in `src-tauri/src/state/ipc_state.rs` | An ID expires after 30 minutes instead of 5; the RBAC entry of an expired ID goes with it. | `027a66a` |
| Claim a response with its topic | One call consumes the request ID and the topic kept for post-processing. | `IpcState::claim_response`, `ClaimedResponse` (with the `WebviewOrigin` on this branch) | Nothing by itself. | `6b8c639` |
| Drop responses nobody waits for | A response whose ID was never registered, has expired or was already answered went to Rendered anyway. | `background_handlers::handle_response_forward` | **Handshake replies are dropped**: Rust gives the `passbolt.rendered.is-ready` it sends Background a fresh request ID it never registers, so the `SUCCESS` Background answers with now ends in a `warn!` (`Response to an unknown request, dropping`) instead of reaching Rendered. The RBAC rewrite still works. | `b4e3206` |
| Track Background's requests to Rendered | Passphrase prompts and folder move strategies are requests of Background that the user answers in Rendered. | `IpcState::add_background_request_id`, `proceed_background_request_id`; `background_handlers::handle_request_to_rendered` | Their IDs are kept apart, one-shot, 30 minutes. | `37d68d7` |
| Deliver Rendered's answers | Rendered answers with the request ID as topic, and the whitelist refused every such topic: the answer never reached Background. | `RenderedTopicService::handle` | The answer reaches Background once. **Only Rendered may answer**: the tray popup's answer to a prompt is refused. | `d735038` |

## Secrets and keys

| Fix | Why | Code | What changes for you | Commit on master |
|---|---|---|---|---|
| Passphrase handed out zeroized | `take_passphrase` copied the passphrase out of its `Zeroizing` wrapper into a plain `String`, left in freed memory once dropped. | `AuthState::take_passphrase` returns `Zeroizing<String>` (`src-tauri/src/state/auth_state.rs`) | No visible change. | `8229a5a` |
| Read the primary key of an armored block | Rust has no OpenPGP library; a keyring write needs one check. | `src-tauri/src/services/key_validation.rs`: dearmor, packet reader, primary key (versions 4, 5, 6), whether the secret part is protected; blocks over 256 KiB refused | Nothing by itself; tested against the RSA, ECC and post-quantum keys of `passbolt-sdk`. | `a61298f` |
| Validate a rotated key | `passbolt.background.rotate-private-key` wrote whatever it carried into the keyring. | `key_validation::check_rotated_private_key`; `settings_service::rotate_private_key` returns whether it wrote | A key that is not the account's key, or that has no passphrase, is **refused** with a `warn!`; the keyring keeps the old one. | `67a2617`, `0e326fa` |
| Replace the cached key | The keyring got the key with its new passphrase, but `send_account_kit` read the old one from the cache. | `CredentialCache::replace_private_key`; `background_handlers::handle_rotate_key` | Signing in again in the same run uses the new passphrase. | `9e89010`, `f9e606d` |

## Server key verification

| Fix | Why | Code | What changes for you | Commit |
|---|---|---|---|---|
| Report an account the server no longer knows | When the server knows no user with the key, the browser extension removes its iframe from the browser tab. The desktop has no tab, so it crashed on `this.worker.tab.id` with a `TypeError`. | `DesktopServerKeyVerifier` in `apps/background-webview/src/controllers/authVerifyServerKeyDesktopController.js`, wired into `passbolt.auth.verify-server-key` in `apps/background-webview/src/events/authEvents.js` | The user gets an `AccountNotFoundError` ("Import the account again") instead of a crash. Every other path is the one of passbolt-desktop. | `1ca92e6` on master, wired alone on this branch |

## Logs

| Fix | Why | Code | What changes for you | Commit |
|---|---|---|---|---|
| IPC message contents out of the logs | Both `IPCHandler`s logged every message: the passphrase and the private key in Background, decrypted secrets in Rendered; the auth Background logged the account kit. | `describeMessage` in `apps/background-webview/src/shared/IPCHandler.js` and `apps/rendered-webview/src/shared/IPCHandler.js`; `main-auth.js` | The console shows the topic and the shape and size of the message, such as `string(12)` or `response(status 200, body 1234B)`. It no longer holds the 14 MB resources response. | `3659cfb` on master |
| Tray payloads out of the logs | The tray listener of passbolt-desktop logged each raw payload at `debug`, passphrases and decrypted secrets included. | `register_tray_listener` in `src-tauri/src/services/ipc_listener_service.rs` | Logs the payload size only. Written for this branch. | this branch |

:::caution
One log path still prints a whole payload: the `error!` on a parse failure in
`ipc_listener_service.rs`, on each of the three channels, in every build. See
[Security hardening](../roadmap/security-hardening.md).
:::

## Related

- [Reverted in favour of desktop](reverted-in-favour-of-desktop.md)
- [Security hardening](../roadmap/security-hardening.md): the list of done and next items.
- [IPC whitelisting](../security/ipc-whitelisting.md)
