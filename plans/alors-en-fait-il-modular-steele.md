# Plan — Diagnostiquer pourquoi `.search-wrapper` n'est pas dans le DOM

## Contexte

État courant :
- ✅ Le crash `focusSearch` (this.searchRef.current sur null) est patché côté `index-tray.js` via override de `ExtQuickAccess.prototype.focusSearch`.
- ❌ La search bar n'apparaît toujours pas. Diagnostic du user dans la console DevTools :
  ```js
  document.querySelector('.search-wrapper')  // null
  location.pathname                          // "/apps/rendered-webview/index-tray.html"
  ```
- `location.pathname` retourne l'URL du webview Tauri (où le bundle est servi), pas le pathname du `MemoryRouter` de React Router. Donc cette donnée ne nous dit rien sur l'URL interne de React Router.
- `.search-wrapper === null` confirme que `<Search>` n'est pas rendu dans le DOM (pas juste caché en CSS — `visually-hidden` ne le retirerait pas du DOM).

## Hypothèses restantes

Le `<Route path={SEARCH_VISIBLE_ROUTES}>` ne match pas → Search pas rendu. Causes possibles :

1. **Le focusSearch crash arrive encore** : le rebuild webpack n'a pas été pris en compte (Tauri devCommand n'a pas reload le bundle), donc la version sans le patch tourne. React unmount tout l'arbre du `<Route path="/">` → ni Search ni HomePage ne sont dans le DOM. Le user verrait alors juste le `<Header>` + un `<div>` vide.
2. **L'URL de React Router n'est pas dans `SEARCH_VISIBLE_ROUTES`** : par exemple URL est `/webAccessibleResources/quickaccess.html` (jamais redirect vers home) ou `/login`. Ceci se produirait si `getBootstrapRoute()` est évalué quand `state.isAuthenticated === null` ou `false`.
3. **HomePage n'est pas réellement rendu** dans le screenshot du user — peut-être que ce qu'on prend pour "Suggested / Browse / Filters / Groups / Tags" vient d'un autre composant qu'un autre `<Route>` rend pour `/login` ou pour le state intermédiaire (peu probable mais à exclure).

## Stratégie

Plutôt que de continuer à deviner, instrumenter la popup avec des logs ciblés et exposer l'objet React Router history sur `window.__qa__` pour interrogation depuis la console.

### Patch dans `apps/rendered-webview/index-tray.js`

**1. Logger chaque appel de `focusSearch`** (déjà patché) avec l'état de `this.searchRef` et le pathname React Router :

```js
ExtQuickAccess.prototype.focusSearch = function focusSearch() {
  const ref = this.searchRef;
  console.log('[QA] focusSearch called', {
    searchRefShape: ref === null ? 'null'
                  : ref?.current !== undefined ? 'RefObject'
                  : typeof ref?.focus === 'function' ? 'Instance'
                  : 'unknown',
    routerPath: window.__qa_history__?.location?.pathname,
  });
  if (!ref) return;
  if (ref.current && typeof ref.current.focus === 'function') {
    ref.current.focus();
    return;
  }
  if (typeof ref.focus === 'function') {
    ref.focus();
  }
};
```

**2. Exposer le `history` du MemoryRouter** sur `window.__qa_history__` pour que le user puisse l'inspecter depuis la console. On hook dans `componentDidMount` de `ExtQuickAccess` via prototype :

```js
const originalCDM = ExtQuickAccess.prototype.componentDidMount;
ExtQuickAccess.prototype.componentDidMount = async function patchedCDM() {
  // The MemoryRouter creates its own history; we grab it from the React tree
  // when the app finishes its initial mount. We can't access it directly here,
  // so we use a window-level capture trick: monkey-patch
  // `react-router-dom`'s MemoryRouter on the prototype to expose its history.
  // Simpler: defer to the user inspecting via React DevTools.
  console.log('[QA] ExtQuickAccess componentDidMount fired, props:', this.props);
  if (originalCDM) await originalCDM.call(this);
};
```

Plus simple : utiliser un hook ResizeObserver-style sur `document.title` ou poll le history via React DevTools — mais ça reste compliqué côté production. **Solution pragmatique** : l'override `focusSearch` ci-dessus log déjà le state du searchRef à chaque appel, ce qui suffit pour conclure.

**3. Logger l'erreur React** : ajouter un Error Boundary minimal autour de `<ExtQuickAccess>` qui log toute exception avant que React ne bouffe l'arbre :

```js
class TrayErrorBoundary extends React.Component {
  state = { error: null };
  static getDerivedStateFromError(error) { return { error }; }
  componentDidCatch(error, info) {
    console.error('[QA ErrorBoundary] caught:', error, info);
  }
  render() {
    if (this.state.error) {
      return <div style={{padding: 16, color: 'red'}}>
        ExtQuickAccess crashed: {String(this.state.error)}
      </div>;
    }
    return this.props.children;
  }
}

ReactDOM.render(
  <TrayErrorBoundary>
    <ExtQuickAccess port={...} ... />
  </TrayErrorBoundary>,
  domContainer,
);
```

L'Error Boundary :
- Empêche React de unmount tout l'arbre quand un sous-composant throw → le Header + autres composants resteraient visibles.
- Loggue l'erreur explicitement → on saura si ça crash encore et où.

## Fichiers touchés

- `apps/rendered-webview/index-tray.js` :
  - Enrichir le log dans l'override `focusSearch` (ajouter le `searchRefShape`).
  - Wrapper `<ExtQuickAccess>` dans un `<TrayErrorBoundary>`.

## Vérification

```bash
cd apps/rendered-webview && npx webpack
```

Puis killer + relancer `tauri:dev` (le bundle JS étant servi en cache par Tauri, il faut une reload complète du webview).

Test :
1. Click tray icon
2. DevTools → Console
3. Chercher les logs `[QA] focusSearch called` :
   - Si plusieurs apparaissent avec `searchRefShape: 'null'` → le crash arrive encore et le patch ne s'applique pas (le user n'a pas rebuilt → relancer cleanly)
   - Si `searchRefShape: 'RefObject'` ou `'Instance'` → focusSearch est OK, le bug est ailleurs
4. Chercher `[QA ErrorBoundary] caught:` :
   - Si ça apparaît → React a attrapé une autre exception, le message exact pointe vers le composant fautif
   - Si ça n'apparaît pas → pas d'exception, le problème est purement de routing
5. Si pas d'exception et focusSearch OK : alors `<Route path={SEARCH_VISIBLE_ROUTES}>` ne match juste pas. Demander au user de regarder dans React DevTools le state de `ExtQuickAccess` et la valeur de `history.location.pathname` du MemoryRouter (visible en sélectionnant n'importe quel composant React Router et en lookant ses props).

## Critère de succès

- On a une trace concrète qui dit lequel des 3 hypothèses est vraie.
- À partir de là, le fix réel se résume à 1 ou 2 lignes de code.

## Hors scope

Pas de tentative de fix du routing tant qu'on n'a pas confirmé l'hypothèse. On a déjà trop tâtonné.
