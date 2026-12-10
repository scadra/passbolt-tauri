# Fix : IPCHandler.emit défensif contre `ipc` undefined

## Context

Dans la console webkit, on observe une unhandled rejection :

```
[Error] Unhandled Promise Rejection: TypeError: undefined is not an object (evaluating 'ipc.status')
    emit (background-auth.js:162661)
    _exec (background-auth.js:160856)
```

Origine : un controller du bundle (`passbolt-browser-extension`) appelle `worker.port.emit(...)` avec des args qui résolvent à `ipc === undefined` (probablement `emit(undefined)` ou `emit()` sans argument). Dans `IPCHandler.emit`, la branche `else { ipc = requestArgs[0]; }` assigne donc `undefined`, puis l'accès `ipc.status` crashe.

Hypothèse de l'utilisateur (à valider en aval, pas couvert par ce plan) : cette rejection casse silencieusement la transition post-login (workspace ou MFA), l'app retombe sur auth, et un re-login génère un 409 "already logged in" qui fait rollback de l'import → boucle.

L'objectif de ce plan est étroit : **stopper l'unhandled rejection sans masquer le bug racine**, pour qu'on puisse identifier le controller fautif et observer si la suppression de la rejection débloque le flow.

## Files

| Fichier | Rôle |
|---|---|
| `apps/background-webview/src/shared/IPCHandler.js` | `emit()` non défensif sur `ipc` undefined |

À noter : `apps/rendered-webview/src/shared/IPCHandler.js` a la même structure de `emit()`. Hors-scope ici (le crash est observé côté background uniquement), mais à garder en tête si le pattern se reproduit côté rendered.

## Approach

Dans `apps/background-webview/src/shared/IPCHandler.js::emit`, juste après le branchement string/objet (donc juste avant `if (ipc.status)`), insérer un guard :

```js
async emit(...requestArgs) {
  let ipc;

  if (typeof requestArgs[0] === 'string') {
    // ... existant (construit ipc à partir du topic + args)
  } else {
    ipc = requestArgs[0];
  }

  if (!ipc) {
    Logger.warn("[IPCHandler]", "emit() called with invalid args, dropping:", requestArgs);
    return;
  }

  if (ipc.status) {
    await window.chrome?.storage?.local?._flush?.();
  }

  await tauriEmit('background-ipc-message', ipc);
}
```

Points clés :

- **Logger, pas console.\*** — règle projet (`use-logger-not-console.md`). Importer `Logger` depuis `./Logger.js` (déjà utilisé ailleurs dans le webview).
- **Tag `[IPCHandler]`** en premier argument du warn, conforme à la convention.
- **Inclure `requestArgs`** dans le message pour qu'on puisse identifier le controller appelant. Sans ça on ne saura jamais qui émet le mauvais payload.
- **Return, pas throw** — ne pas re-propager. L'objectif est de neutraliser l'unhandled rejection.
- Ne pas toucher la branche string : si `requestArgs[0]` est un string, `ipc` est toujours construit avec un topic défini, donc le guard ne trigger pas.

## Verification

1. `cd apps/background-webview && npm test` — les tests existants doivent rester verts (la branche string ne change pas).
2. `npm run build:webviews` — bundle sans erreur.
3. `npm run tauri:dev` (RUST_LOG=debug).
4. Reproduire le scénario import + login.
5. Dans la console webkit, vérifier :
   - **Plus de** `Unhandled Promise Rejection: TypeError: undefined is not an object (evaluating 'ipc.status')`.
   - **Présence d'un nouveau warn** `[IPCHandler] emit() called with invalid args, dropping: [...]` qui révèle les `requestArgs` malformés.
6. Noter le contenu de `requestArgs` dans le warn — ça pointera vers le controller du bundle qui appelle `emit()` avec un payload undefined. Investigation racine à faire dans un fix séparé.
7. Observer si la suppression de la rejection change le comportement de la transition post-login (workspace/MFA navigue correctement, ou l'app retombe toujours sur auth → ça confirmera/infirmera l'hypothèse de cause racine).
