# Plan — Bisect dans le code autofill pour trouver ce qui casse yubikey MFA

## Contexte

L'utilisateur confirme : yubikey MFA fonctionnait sur `fix-pipeline` **avant les changements autofill**. Donc une des additions autofill (dépendance, plugin, service, hook, capability) casse le flow.

Le revert MFA-side qu'on a fait ne touchait que les fichiers où j'avais fait des fixes locaux (cookie_service, auth_service, navigation_service, auth_state). **Tout le reste de l'autofill est encore en place** :

- `tauri-plugin-global-shortcut` dans Cargo.toml + dans main.rs builder
- `hotkey_service::init()` dans main.rs setup
- `webview_service::create_tray_popup` créé un 3ème webview
- `AppState.autofill` (nouveau field)
- `AutofillTopics` dans `AllowedTopics`
- Capability `tray-popup.json`
- Tray IPC listener (`tray-ipc-message` channel)
- `local_folder_service` charge un CSS extra en mode Tray (mais ça n'affecte que Tray, pas Auth)

Un de ces ajouts brise probablement le flow MFA. Sans bisect on ne peut pas savoir lequel.

### Suspects principaux par ordre de probabilité

1. **`tauri-plugin-global-shortcut`** — installe un event tap clavier process-wide via Carbon `RegisterEventHotKey` sur macOS. Pourrait interférer avec WKWebView ou le run loop. **Suspect #1**.

2. **Création du tray-popup webview** — un 3ème WKWebView dans le même processus. Pourrait affecter le partage de cookies WKHTTPCookieStore (les WKWebView dans le même processus partagent normalement le store, mais des configurations particulières peuvent isoler). Si la création du tray-popup modifie la config par défaut, ça pourrait casser le partage cookies entre rendered + tray (et le state lors de l'inject_cookies).

3. **`AppState.autofill: AutofillState`** — additif, pas de comportement nouveau. Pas suspect.

4. **`AutofillTopics` dans `AllowedTopics`** — additif, pas de blocage. Pas suspect.

5. **Capability `tray-popup.json`** — scopée à la window `tray-popup`, ne devrait pas affecter les autres webviews. Pas suspect.

6. **Tray IPC listener** — registre un listener sur `tray-ipc-message`. Indépendant du rendered-ipc-message. Pas suspect a priori, sauf si la registration order avec les autres listeners est sensible.

7. **`local_folder_service` extra CSS en mode Tray** — uniquement en mode `AppMode::Tray`. Pas suspect pour Auth/MFA.
