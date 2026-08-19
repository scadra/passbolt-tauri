/**
 * Tray quick-access popup entry point.
 *
 * Mounts the existing `ExtQuickAccess` React app from `passbolt-styleguide`,
 * which already implements: login, home with suggestions, search, browse by
 * favorite/group/tag/owner/recent/shared, resource view, create — everything
 * the browser-extension popup does. The desktop just provides the host
 * environment (port + storage polyfills + Tauri webview).
 *
 * `detached={true}` tells `ExtQuickAccess` we're not attached to a browser
 * tab, so it skips the `passbolt.active-tab.close` round-trip and the
 * "detect current page URL" logic at boot.
 *
 * See `tauri/features/14 - System Tray.md` and the project's quick-access
 * routing for the IPC topic surface.
 */

import "./src/polyfill/browserPolyfill";
import "./src/polyfill/browserSecurityPolyfill";
import IPCHandler from "./src/shared/IPCHandler";
import WebviewStorage from "./src/shared/WebviewStorage";
import React from "react";
import ReactDOM from "react-dom";
import ExtQuickAccess from "passbolt-styleguide/src/react-quickaccess/ExtQuickAccess";
import ResourceViewPage from "passbolt-styleguide/src/react-quickaccess/components/ResourceViewPage/ResourceViewPage";

/*
 * Race-condition workaround for the create flow. After
 * `passbolt.resources.create` resolves, the popup pushes /resources/view/:id
 * and `ResourceViewPage.loadResource` reads the new resource from
 * `renderedStore`. On desktop, BG emits LOCALSTORAGE_UPDATE and the SUCCESS
 * response back-to-back but Rust forwards them via separate
 * `tauri::async_runtime::spawn` tasks, so order of arrival at the popup
 * isn't guaranteed. If SUCCESS lands first, `find()` returns undefined,
 * `setState({resource: undefined})` lands, and the next render crashes on
 * `this.state.resource.metadata`.
 *
 * Override `loadResource` to skip the bad setState when resource isn't found
 * yet, and listen for the next `storage` event on `resources` to retry.
 */
const originalLoadResource = ResourceViewPage.prototype.loadResource;
ResourceViewPage.prototype.loadResource = async function loadResource() {
  const storageData = await this.props.context.storage.local.get(["resources"]);
  const resources = Array.isArray(storageData?.resources) ? storageData.resources : [];
  const resource = resources.find((item) => item && item.id === this.props.match.params.id);
  if (resource) {
    this.setState({ resource });
    return;
  }
  const onStorageEvent = (event) => {
    if (event.key === "resources") {
      window.removeEventListener("storage", onStorageEvent);
      ResourceViewPage.prototype.loadResource.call(this);
    }
  };
  window.addEventListener("storage", onStorageEvent);
};
// keep original referenced for tooling/debug, suppress unused-var lint
void originalLoadResource;

/*
 * Defensive override for a styleguide bug. ExtQuickAccess initializes
 * `this.searchRef = React.createRef()` (a RefObject) but later mounts the
 * Search component with a callback ref `<Search ref={(el) => this.searchRef = el}>`
 * which OVERWRITES `this.searchRef` with the component instance — or `null`
 * during the brief window where React detaches the old ref before attaching
 * the new one on parent re-render. The original `focusSearch` blindly does
 * `this.searchRef.current.focus()` and crashes when `this.searchRef` has
 * been set to `null` by the callback ref. The crash propagates out of
 * `HomePage.componentDidMount` → React unmounts the entire HomePage subtree
 * → search bar disappears.
 *
 * We patch `focusSearch` to handle all three possible shapes of
 * `this.searchRef`: null (no-op), RefObject (use `.current`), or component
 * instance (call `.focus()` directly). The Search component exposes `focus()`
 * as a public method (Search.js:47), so the instance branch is correct.
 */
ExtQuickAccess.prototype.focusSearch = function focusSearch() {
  const ref = this.searchRef;
  const shape = ref === null
    ? 'null'
    : ref?.current !== undefined
      ? 'RefObject'
      : typeof ref?.focus === 'function'
        ? 'Instance'
        : 'unknown';
  console.log('[QA] focusSearch called', { searchRefShape: shape });
  if (!ref) {
    return;
  }
  if (ref.current && typeof ref.current.focus === 'function') {
    ref.current.focus();
    return;
  }
  if (typeof ref.focus === 'function') {
    ref.focus();
  }
};

/*
 * Error Boundary so that any uncaught render/lifecycle exception in the
 * styleguide tree (e.g. another stale callback-ref bug) doesn't tear down
 * the whole popup React tree and leaves diagnostics visible in DevTools.
 */
class TrayErrorBoundary extends React.Component {
  constructor(props) {
    super(props);
    this.state = { error: null };
  }

  static getDerivedStateFromError(error) {
    return { error };
  }

  componentDidCatch(error, info) {
    console.error('[QA ErrorBoundary] caught:', error, info);
  }

  render() {
    if (this.state.error) {
      return React.createElement(
        'div',
        { style: { padding: 16, color: 'red', fontFamily: 'monospace', fontSize: 12 } },
        'ExtQuickAccess crashed: ' + String(this.state.error),
      );
    }
    return this.props.children;
  }
}

export async function main() {
  // Dedicated IPC channel for the tray popup. The main rendered webview uses
  // 'rendered-ipc-*' (defaults). Sharing a channel caused every emit to fire
  // both listeners → duplicated controllers (e.g. login stage2 → 409). See
  // `tauri/architecture/04 - IPC Layer.md`.
  const channel = new IPCHandler({
    forwardEvent: 'tray-ipc-forward',
    messageEvent: 'tray-ipc-message',
    debugLabel: 'tray',
  });

  /*
   * Wait for the inbound listener to be subscribed before signalling tray
   * readiness, otherwise the localStorage drain Rust emits in response can
   * fire before our listener exists and we'd boot with empty
   * `_passbolt_data` → `ExtQuickAccess` crashes on `.config` access.
   */
  await channel.ready;

  /*
   * Register the BG-ready listener BEFORE emitting tray-ready, so we don't
   * miss the signal if Rust answers immediately (which it does whenever BG
   * was already ready before the popup loaded). Rust sends
   * `passbolt.background.is-ready` either when both are ready (from
   * `handle_background_ready`) or when the popup signals tray-ready while BG
   * was already ready (from `handle_tray_ready`).
   */
  const bgReadyPromise = new Promise(resolve => {
    channel.once('passbolt.background.is-ready', resolve);
  });

  await channel.emit('passbolt.tray.is-ready');

  /*
   * Block React mount until BG has registered its IPC listeners, otherwise
   * `ExtQuickAccess` constructor fires `getAccount()` (and other context
   * providers fire their requests) before BG's `AuthEvents`/`AccountEvents`
   * are wired and the responses never arrive.
   */
  await bgReadyPromise;

  const storage = new WebviewStorage().storage;
  const domContainer = document.createElement("div");
  document.body.appendChild(domContainer);
  ReactDOM.render(
    <TrayErrorBoundary>
      <ExtQuickAccess
        port={channel}
        storage={storage}
        bootstrapFeature="default"
        detached={true}
      />
    </TrayErrorBoundary>,
    domContainer,
  );
}

main();
