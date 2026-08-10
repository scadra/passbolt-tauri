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
