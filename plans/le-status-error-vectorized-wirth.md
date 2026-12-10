# Plan — Garder `SameSite::Strict` pour les cookies MFA via reverse proxy `passbolt://`

## Contexte

Suite au diagnostic du loop MFA (cause : `SameSite::Strict` bloque les cookies sur la nav cross-scheme `passbolt://` → `https://passbolt-api.<domain>/mfa/verify/...` depuis macOS 26.5), le fix appliqué est `SameSite::Strict` → `SameSite::Lax` dans `cookie_service.rs:67`. Ce plan documente l'alternative : **garder `Strict` en refactorant l'archi pour éliminer la nav cross-scheme**.

Choix éditorial : ce plan n'est pas une recommandation, c'est une description de ce qu'il faudrait faire si on tient absolument à `Strict`. La conclusion en bas explique pourquoi ça n'en vaut probablement pas la peine.

## Principe du fix

Aujourd'hui, le rendered webview a son origine sur `passbolt://<uuid>.passbolt.localhost/`, et pour faire MFA il navigue **top-level** vers `https://passbolt-api.<domain>/mfa/verify/yubikey`. Cette nav est cross-scheme et cross-site → `Strict` bloque l'envoi des cookies.

Solution alternative : **rendre le scheme `passbolt://` reverse-proxy transparent** pour toute requête vers le serveur Passbolt. Le rendered webview reste alors **toujours** sur `passbolt://`, donc toutes les nav internes sont same-site, et `Strict` est respecté.

Chaîne reformulée :
- Avant : rendered nav top-level `https://passbolt-api.<domain>/mfa/verify/yubikey` → cross-scheme → Strict bloque
- Après : rendered nav top-level `passbolt://<uuid>.passbolt.localhost/_proxy/mfa/verify/yubikey` → same-scheme/same-site → Strict autorise → `protocol_service` côté Rust intercepte le path `/_proxy/...`, fait la requête HTTPS au serveur via reqwest, et retourne le contenu au webview comme si c'était un asset local

## Changements concrets

### 1. Étendre `protocol_service.rs` pour intercepter `/_proxy/*`

Fichier : `src-tauri/src/services/protocol_service.rs` (routing actuel : lignes 41-109).

Ajouter dans `handle_webview_request` une branche qui détecte le préfixe `/_proxy/` et délègue à un nouveau handler proxy. Cette branche doit :
- Reconstruire l'URL cible : `https://<trusted-domain>/<path-après-_proxy>`
- Valider que le domaine cible est bien le `trusted_domain` du `NavigationState` (anti-SSRF — réutiliser `url_validation::is_trusted_origin`)
- Faire la requête HTTPS via une logique inspirée de `http_fetch_service::handle_fetch` (`src-tauri/src/services/http_fetch_service.rs:71-178`)
- Récupérer la réponse, harvest les `Set-Cookie` dans `CookieState` (logique déjà à `http_fetch_service.rs:140-151`)
- Renvoyer le body au webview avec les headers appropriés (Content-Type, ne pas relayer Set-Cookie au webview puisqu'on les garde côté Rust)

**Nouveau fichier suggéré** : `src-tauri/src/services/proxy_service.rs` pour héberger la logique proxy, et le `protocol_service` l'appelle. Ça permet de réutiliser `http_fetch_service` sans gonfler le `protocol_service`.

### 2. Modifier la construction de l'URL MFA

Fichier : `src-tauri/src/services/mfa_service.rs:7-15` (build_mfa_url) et son call-site dans `auth_service.rs:65`.

Avant :
```rust
let mfa_url = format!("https://{}/mfa/verify/{}?redirect=/", domain, provider);
```

Après :
```rust
let uuid = state.navigation.get_rendered_uuid();
let mfa_url = format!("passbolt://{}.passbolt.localhost/_proxy/mfa/verify/{}?redirect=/", uuid, provider);
```

### 3. Adapter la nav guard

Fichier : `src-tauri/src/services/navigation_service.rs:67-117`.

Aujourd'hui, le guard autorise la nav top-level vers le trusted domain uniquement pendant le flow MFA (lignes 109-115). Avec le proxy, le rendered webview ne navigue **jamais** hors de `passbolt://<uuid>.passbolt.localhost/`. Donc :
- Retirer la branche « autoriser nav externe pendant MFA » (mfa_service.rs:7-15 `is_mfa_url` devient obsolète)
- Garder uniquement l'autorisation same-origin (ligne 73)
- Simplifier le path session-expiry : aujourd'hui le guard détecte un 302 → `/auth/login` ; demain c'est `protocol_service` qui voit la réponse 302 et peut déclencher `handle_session_expiry` directement côté Rust

### 4. Supprimer `inject_cookies_into_webview` et `extract_cookies_from_webview`

Fichier : `src-tauri/src/services/cookie_service.rs`.

Avec le proxy :
- Les cookies ne sont **jamais** poussés dans WKHTTPCookieStore — ils vivent dans `state.cookies` (CookieState) côté Rust
- `proxy_service` les attache aux requêtes HTTPS sortantes (déjà fait par `http_fetch_service.rs:116-118`)
- Le serveur set-cookie via header HTTP normal → `proxy_service` les harvest dans `state.cookies` (déjà fait par `http_fetch_service.rs:140-151`)
- WKWebView n'a plus besoin d'avoir les cookies dans son store → on supprime `inject_cookies_into_webview` et `extract_cookies_from_webview`, et donc tout le call dans `auth_service.rs:48-58` + `auth_service.rs:170-186`
- Le bug racine (`Strict` bloqué) **n'existe plus** parce que WKWebView n'a plus de rôle dans la transmission des cookies

Bonus : la race async sur `webview.set_cookie()` (qu'on a confirmée innocente mais qui restait théoriquement présente) disparaît.

### 5. Gérer les POST + form data du yubikey

Côté serveur Passbolt, la page MFA yubikey est un formulaire HTML qui POST l'OTP vers `/mfa/verify/yubikey` au submit. Avec le proxy, ce POST doit :
- Être intercepté par `protocol_service` quand le webview le déclenche
- Être relayé par `proxy_service` avec son body (content-type `application/x-www-form-urlencoded` typiquement)
- La réponse 302 doit être suivie côté Rust (`reqwest` le fait par défaut) ou propagée au webview avec le bon `Location` réécrit en `passbolt://...`

Subtilité : pour suivre le 302 vers `/` (redirect post-MFA-success), il faut soit suivre côté Rust et déclencher la transition workspace en interne, soit réécrire le `Location` pour que le webview navigue vers `passbolt://<uuid>.passbolt.localhost/_proxy/` (et le `protocol_service` détecte que c'est la fin du MFA).

### 6. Réécriture des URL absolues dans les HTML proxifiées

Si la page MFA contient des `<a href="https://passbolt-api.<domain>/...">`, ou des `<script src="...">` qui pointent en absolu, il faut soit :
- Réécrire ces URLs à la volée dans le proxy pour les pointer vers `passbolt://<uuid>.passbolt.localhost/_proxy/...`
- Ou ajouter un `<base href="passbolt://<uuid>.passbolt.localhost/_proxy/">` dans le HTML proxifié

Sans ça, certaines ressources de la page MFA (CSS, images, fetch JS) seraient demandées sur le `https://` direct, recréant le cross-scheme.

## Fichiers touchés

| Fichier | Modif |
|---|---|
| `src-tauri/src/services/proxy_service.rs` | **Nouveau** — logique reverse proxy |
| `src-tauri/src/services/mod.rs` | Déclarer `pub mod proxy_service` |
| `src-tauri/src/services/protocol_service.rs` | Détecter `/_proxy/` dans `handle_webview_request` (ligne ~102) et déléguer |
| `src-tauri/src/services/mfa_service.rs` | `build_mfa_url` → URL `passbolt://.../_proxy/mfa/verify/...` |
| `src-tauri/src/services/auth_service.rs` | Retirer l'appel à `inject_cookies_into_webview` (lignes 48-58), retirer l'extraction post-MFA (lignes 170-186) |
| `src-tauri/src/services/cookie_service.rs` | Supprimer `inject_cookies_into_webview` et `extract_cookies_from_webview` (deviennent inutiles) |
| `src-tauri/src/services/navigation_service.rs` | Retirer la branche « nav externe autorisée pendant MFA » (lignes 109-115), simplifier le guard |
| `src-tauri/src/services/cookie_service.rs:67` | Revert : `SameSite::Lax` → `SameSite::Strict` (dernière étape) |

Plus les tests à ajuster, et probablement `webview_security.rs` pour le CSP du shell qui doit autoriser le proxy.

## Coût estimé

Environ **300-500 LOC** côté Rust (proxy service + adaptations) + **rework de plusieurs tests** + **session de debug pour les edge cases** (réécriture HTML, redirects, content-types, headers à filtrer, POST form data, fichiers statiques de la page MFA, etc.).

Pas trivial. Possiblement 1-2 jours de boulot, plus la maintenance future à chaque nouvelle feature serveur-rendered (SSO redirect, OAuth, password reset email links, etc. devraient tous passer par le proxy).

## Tradeoffs vs le fix `Lax`

| Critère | Fix `Lax` (actuel) | Refacto Strict (ce plan) |
|---|---|---|
| Lignes de code | 1 | ~300-500 |
| Risque de régression | quasi-nul | élevé (edge cases proxy) |
| Maintenance future | nulle | toute nouvelle nav serveur-rendered = travail proxy |
| Robustesse aux futurs changements WebKit | bonne (Lax est web default) | très bonne (pas de cross-scheme du tout) |
| WebAuthn/FIDO2 si jamais ajouté | OK | **cassé** — l'origine WebAuthn devient `passbolt://...` au lieu du serveur, le relying party server-side rejette |
| SSO/OAuth si jamais ajouté | OK | nécessite proxy aussi, sinon cross-scheme revient |
| Sécurité CSRF | équivalente (cf. analyse) | équivalente |

**La conclusion honnête** : le surcoût de cette refacto pour gagner `Strict` n'est pas justifié par un gain de sécurité réel dans ce contexte. La défense CSRF ici est portée par 4 couches indépendantes (webview verrouillé, CSP, csrfToken synchronizer, HttpOnly+Secure) ; `Strict` vs `Lax` ne change rien à la posture sécu effective. Et la refacto introduirait un risque immédiat (régression proxy) et un coût récurrent (chaque feature serveur-rendered).

**Si tu veux quand même le faire**, l'ordre d'exécution propre serait :
1. Implémenter `proxy_service` avec tests unitaires sur des cas GET simples
2. Migrer le flow MFA pour utiliser le proxy
3. Confirmer end-to-end (login + MFA yubikey + nav workspace) que tout passe
4. Revert `SameSite::Lax` → `SameSite::Strict` en dernier
5. Retirer `inject_cookies_into_webview` et `extract_cookies_from_webview`
6. Bench la latence : un GET via proxy = aller-retour reqwest, ~50-150ms additionnels vs nav directe — à mesurer pour s'assurer que ça reste acceptable

## Verification end-to-end

1. `cargo test --manifest-path=src-tauri/Cargo.toml` — tests Rust passent (les tests cookie_service à adapter / supprimer)
2. `npm run tauri:dev:trace` — login passphrase → MFA yubikey doit fonctionner avec `SameSite::Strict`
3. Confirmer dans les logs qu'il n'y a **plus aucun** `[NAV] rendered-webview → https://...` (le webview ne quitte jamais `passbolt://`)
4. Confirmer que les cookies vivent uniquement dans `state.cookies` côté Rust (lecture via `[CookieService]` logs si tu remets l'instrumentation)
5. Logout + re-login + MFA — pas de régression
6. Tester TOTP MFA en plus du yubikey pour confirmer que le proxy gère bien les deux providers

## Hors-scope

- Ne pas réécrire le bundle JS `passbolt-browser-extension` pour qu'il sache parler à un proxy — il continue d'utiliser ses URLs normales, c'est le `protocol_service` qui rewrite côté Rust
- WebAuthn / FIDO2 ne fait pas partie de ce plan ; si ces flows arrivent un jour, ils nécessiteront une approche différente (le proxy casse l'origine WebAuthn, donc retour au cross-scheme inévitable pour ces cas, et `Lax` redeviendra obligatoire pour eux)
