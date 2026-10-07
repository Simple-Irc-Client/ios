# Simple Irc Client — iOS

Tauri 2 iOS shell for [Simple Irc Client](../). It reuses the canonical
frontend (`../core`) and the Rust IRC transport crate (`../network-rs`, `sic-irc`)
exactly as the desktop and Android apps do — see `../PROJECT_STRUCTURE.md`.

## Architecture

- **UI:** `../core` (React + TS + Vite). The kernel is transport-agnostic;
  `core/src/network/irc/transport.ts` auto-selects the Tauri transport inside a
  Tauri webview (iOS included — `__TAURI_INTERNALS__` is injected there too).
- **Transport:** `../network-rs` (`sic-irc`) via the thin Tauri glue in
  `src-tauri/src/irc/` (shared verbatim with `desktop/` and `android/`).
- No gateway dependency — connects directly to IRC over TCP/TLS.

## Prerequisites

> **macOS only.** `tauri ios init`/`dev`/`build` require Xcode and the Apple
> toolchain; they cannot run on Linux/Windows.

- macOS with **Xcode** (+ Command Line Tools) and the iOS Simulator
- Rust + the iOS targets:
  `aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios`
- **CocoaPods** (`brew install cocoapods`)
- An Apple developer signing identity (for on-device builds / App Store)

## Build & run

```sh
pnpm install
pnpm run core:build      # build ../core into ../core/dist
pnpm run ios:init        # one-time: generate src-tauri/gen/apple (Xcode project)
pnpm run ios:dev         # run on simulator/device
pnpm run ios:build       # release build / archive
```

## Continuous integration (no Mac required)

You don't need a physical Mac: `.github/workflows/release-ios.yml` builds a
signed `.ipa` on a GitHub-hosted **macOS** runner (Xcode + CocoaPods
preinstalled) and uploads it to App Store Connect / TestFlight. It triggers on
`v*` tags and via **workflow_dispatch**, mirroring the desktop release workflow.

The only remaining requirement is Apple **code-signing** material, stored as
repository secrets. Reused from the desktop workflow: `SIC_PAT`,
`VITE_SENTRY_DSN`, `APPLE_API_KEY_ID`, `APPLE_API_ISSUER_ID`, `APPLE_API_KEY_P8`.
Add these iOS-specific ones once:

| Secret | What |
|--------|------|
| `APPLE_DEVELOPMENT_TEAM`   | 10-char Apple Developer Team ID |
| `IOS_CERTIFICATE`          | base64 of the *Apple Distribution* cert (`.p12`) |
| `IOS_CERTIFICATE_PASSWORD` | password set when exporting that `.p12` |
| `IOS_MOBILE_PROVISION`     | base64 of the App Store provisioning profile (`.mobileprovision`) for `com.simpleircclient.ios` |

Creating the distribution certificate and provisioning profile requires a paid
Apple Developer account; that account — not the Mac — is the real gate.
