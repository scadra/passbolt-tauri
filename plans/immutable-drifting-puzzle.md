# GitLab CI/CD Pipeline for Passbolt Desktop

## Context

The project currently uses GitHub Actions (`.github/workflows/sonarqube.yml`) for CI. We need a `.gitlab-ci.yml` that covers: linting, testing with coverage, SonarQube analysis, and platform builds (macOS + Windows) with downloadable artifacts.

The existing `sonar-project.properties` is already configured with all coverage paths — no changes needed there.

## Pipeline Overview

```
lint (3 parallel)  →  test (4 parallel)  →  sonarqube  →  build (2 parallel)
```

| Stage | Jobs | Runner |
|-------|------|--------|
| `lint` | `lint:background-webview`, `lint:rendered-webview`, `lint:rust` | Linux (default) |
| `test` | `test:background-webview`, `test:rendered-webview`, `test:rust`, `build:webview-dist` | Linux (default) |
| `sonarqube` | `sonarqube` | Linux (sonar-scanner-cli image) |
| `build` | `build:macos`, `build:windows` | Tagged runners (`macos`, `windows`) |

## File to Create

**`.gitlab-ci.yml`** at project root — single file, no includes.

## Implementation Details

### Global Config
- Default image: `node:20-bookworm` (Debian with Node 20 LTS)
- `CARGO_HOME: "${CI_PROJECT_DIR}/.cargo"` for cacheable Rust deps
- Triggers: merge requests + pushes to `main`, `tauri`, `tauri-2`

### Caching Strategy (3 independent caches)
1. **npm background-webview** — keyed on `apps/background-webview/package-lock.json`, caches `node_modules/`
2. **npm rendered-webview** — keyed on `apps/rendered-webview/package-lock.json`, caches `node_modules/`
3. **Cargo** — keyed on `src-tauri/Cargo.lock`, caches `.cargo/{bin,registry,git}` + `src-tauri/target/`
   - Platform builds get separate cache keys (`cargo-macos`, `cargo-windows`)

### Stage 1: Lint
- **`lint:background-webview`** — `npm ci && npm run lint` (ESLint + lockfile-lint)
- **`lint:rendered-webview`** — `npm ci && npm run lint` (ESLint + lockfile-lint)
- **`lint:rust`** — Install Linux system deps + Rust, then `cargo clippy -- -D warnings`

Linux system deps (for Tauri/WebKit compilation):
```
libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf
libssl-dev libdbus-1-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev
```

### Stage 2: Test
- **`test:background-webview`** (needs lint:background) — `npm run test:coverage`
  - Artifacts: `coverage/lcov.info`, `coverage/cobertura-coverage.xml`, `junit.xml`
  - GitLab reports: `junit`, `cobertura`
- **`test:rendered-webview`** (needs lint:rendered) — `npm run test:coverage`
  - Same artifact/report pattern
- **`test:rust`** (needs lint:rust) — `cargo llvm-cov --lcov` + Python LCOV→Sonar XML conversion
  - Artifacts: `src-tauri/coverage/lcov.info`, `src-tauri/coverage/sonar-coverage.xml`
  - Uses exact same Python converter from existing GH Actions workflow
- **`build:webview-dist`** (no lint dependency, runs in parallel) — `npm ci && npm run build` for both webviews
  - Artifacts: `apps/*/dist/` directories needed by `rust-embed` at compile time

### Stage 3: SonarQube
- Image: `sonarsource/sonar-scanner-cli:latest`
- Needs all 3 test jobs (downloads their coverage artifacts)
- `GIT_DEPTH: "0"` for full clone (blame data)
- Reads existing `sonar-project.properties` — no extra `-D` flags needed
- `allow_failure: true` — quality gate doesn't block builds
- Required CI/CD variables: `SONAR_TOKEN`, `SONAR_HOST_URL`

### Stage 4: Build
Both jobs need `build:webview-dist` artifacts (webview dist must exist for `rust-embed`).

- **`build:macos`** (tag: `macos`)
  - Install Rust via rustup, install root npm deps (for Tauri CLI)
  - `npx tauri build --config '{"build":{"beforeBuildCommand":""}}' --bundles dmg,app`
  - Override `beforeBuildCommand` to skip redundant `npm run build:all` (webviews already built)
  - Artifacts: `src-tauri/target/release/bundle/dmg/*.dmg`, `src-tauri/target/release/bundle/macos/*.app` (7 day retention)
  - Only on pushes to protected branches (not MRs — builds are expensive)

- **`build:windows`** (tag: `windows`)
  - Install Rust, install root npm deps
  - `npx tauri build --config '{"build":{"beforeBuildCommand":""}}' --bundles msi,nsis`
  - Artifacts: `src-tauri/target/release/bundle/msi/*.msi`, `src-tauri/target/release/bundle/nsis/*.exe` (7 day retention)
  - Only on pushes to protected branches

### Key Design Decision: Skipping `beforeBuildCommand`

`tauri.conf.json` sets `"beforeBuildCommand": "npm run build:all"` which would redundantly reinstall and rebuild both webviews during `tauri build`. In CI, webviews are pre-built and passed as artifacts. We override with `--config '{"build":{"beforeBuildCommand":""}}'` to skip it. This works because `rust-embed` only needs the `dist/` directories to exist at Rust compile time.

## Verification

1. Push to a branch and open an MR → lint + test + sonarqube jobs should run
2. Check GitLab MR widget for: JUnit test results, Cobertura coverage visualization
3. Push to `main` → all stages run including macOS/Windows builds
4. Download build artifacts from the pipeline page (DMG, MSI, EXE)
5. Verify SonarQube dashboard shows JS + Rust coverage

## Prerequisites (GitLab Admin)

- Configure CI/CD variables: `SONAR_TOKEN`, `SONAR_HOST_URL`
- Register tagged runners: `macos` (with Xcode CLT), `windows` (with VS Build Tools)
- Both platform runners need: Rust (or internet access for rustup), Node 20, npm
