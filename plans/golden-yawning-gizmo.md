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

## Approche : désactiver le plugin global-shortcut + hotkey_service

L'utilisateur confirme que tray-popup + tray-icon marchaient avec yubikey. Donc tout ce qui a été ajouté pour le tray (création du 3ème webview, tray-popup capability, tray IPC listener) est innocent.

Le seul reste autofill-spécifique non-tray qui touche le run loop / l'event handling système : **`tauri-plugin-global-shortcut`** + son init dans `hotkey_service::init`.

### Hypothèse

`tauri-plugin-global-shortcut` sur macOS appelle `RegisterEventHotKey` (Carbon) qui installe un handler d'événements clavier process-wide. Bien que documenté comme bien intégré, ça peut interférer avec :

- Le WKWebView quand il essaie de faire une nav top-level vers un autre origin
- Le focus / la délivrance des keystrokes (la yubikey envoie son OTP comme keystrokes)
- L'event loop principal lors d'une nav cross-scheme

C'est le seul candidat raisonnable qui touche l'OS à un niveau bas et qui a été ajouté pour l'autofill.

### Fix proposé

Désactiver temporairement le plugin et son init dans `main.rs`. Tester yubikey. Si OK → coupable confirmé.

#### Modification dans `src-tauri/src/main.rs`

**Avant** (lignes ~32-33) :
```rust
tauri::Builder::default()
    .plugin(tauri_plugin_opener::init())
    .plugin(tauri_plugin_global_shortcut::Builder::new().build())
    .manage(AppState::default())
```

**Après** :
```rust
tauri::Builder::default()
    .plugin(tauri_plugin_opener::init())
    // .plugin(tauri_plugin_global_shortcut::Builder::new().build())  // bisect: suspected to break yubikey MFA
    .manage(AppState::default())
```

**Et** dans `.setup()`, lignes ~57-59 :

```rust
// if let Err(hotkey_error) = hotkey_service::init(&app.handle().clone()) {
//     error!("[Setup] Hotkey init failed: {}", hotkey_error);
// }
```

**Et** retirer l'import en haut s'il devient orphelin :

```rust
// use passbolt::services::hotkey_service;  // bisect
```

C'est tout. Strictement 3 lignes commentées + 1 import. Aucun autre fichier touché.

### Conséquence

L'autofill par hotkey est désactivé (Cmd+Shift+Space ne déclenchera plus rien). Le reste de l'autofill (tray popup, click sur l'icône tray) continue de marcher. Yubikey doit re-fonctionner.

Si Yubikey re-marche, on a confirmé que `tauri-plugin-global-shortcut` est le coupable. Décision à prendre :
- Sacrifier le déclenchement par hotkey (l'utilisateur clique sur l'icône tray pour autofill)
- Ou chercher une init différée (registrer la shortcut seulement après que le user soit en mode workspace, pas en mode auth)
- Ou utiliser une autre crate de global-shortcut

## Fichiers à modifier

| Fichier | Modification |
|---|---|
| `src-tauri/src/main.rs` | Commenter `.plugin(tauri_plugin_global_shortcut::Builder::new().build())` + le bloc `hotkey_service::init(...)`. Optionnellement commenter l'import `use passbolt::services::hotkey_service;`. |

C'est tout. Une seule modif chirurgicale.

## Vérification

1. `cargo check --manifest-path=src-tauri/Cargo.toml` clean (warning unused-import sur `hotkey_service` possible, ignorable)
2. `npm run tauri:dev:debug`
3. Login + yubikey
4. **Attendu** : la nav vers `/mfa/verify/yubikey` aboutit, le formulaire yubikey s'affiche dans le webview, l'utilisateur touche la clé, transition workspace
5. **Si toujours bloqué sur "Signing in"** : le plugin global-shortcut n'est pas le coupable. On creuse autre chose (Cargo.lock dep updates, autres effets de bord d'autofill).

## Hors-scope

- Pas de refonte React, pas de rewrite cross-scheme nav.
- L'autofill par hotkey est temporairement désactivé. Le reste de l'autofill (UI tray-popup, click sur icône tray) reste fonctionnel.
- Si le test confirme le coupable, on décide ensuite : sacrifier le hotkey, init différé, ou autre crate global-shortcut. À scoper séparément.
