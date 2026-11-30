# Docs index

| File | Holds |
| --- | --- |
| [PLANNING.md](PLANNING.md) | Original planning doc (source of truth for intent) |
| [STATUS.md](STATUS.md) | Current state, task in progress, next step, handoff log |
| [DECISIONS.md](DECISIONS.md) | Dated decision log with reasons |
| [PROJECT.md](PROJECT.md) | Goals, constraints, the five apps |
| [architecture.md](architecture.md) | Repo layout, components, data flow, app ↔ agent |
| [data-and-sync.md](data-and-sync.md) | Local storage, sync protocol, conflicts, bundles |
| [lan-sync.md](lan-sync.md) | Server-less encrypted sync on the local network |
| [security.md](security.md) | Threat model, encryption, keys, TLS/LAN/Android hardening, attack tests, known limits, test key vs release builds |
| [design-system.md](design-system.md) | Layout, themes A/B/D, tokens, departures |
| [conventions.md](conventions.md) | Code style, naming, commits, docs |
| [components/selfkit-core.md](components/selfkit-core.md) | Shared Rust library + code map |
| [components/selfkit-agent.md](components/selfkit-agent.md) | Desktop background service + code map |
| [components/browser-extension.md](components/browser-extension.md) | Chrome/Firefox extension |
| [components/app-lock.md](components/app-lock.md) | App lock (PIN/passphrase, fingerprint, backoff, test builds) in all apps + code map |
| [platforms/linux.md](platforms/linux.md) · [windows.md](platforms/windows.md) · [android.md](platforms/android.md) | Build, test, quirks per platform |
| [KNOWN-ISSUES.md](KNOWN-ISSUES.md) | What is not fixed in the first release, in plain words (user-facing) |
| [release.md](release.md) | How to cut a release: APKs, Windows and Linux installers, draft GitHub release |
| `apps/<app>/README.md` | Per app: purpose, screens, data model, status, code map |
| [templates/](templates/) | Templates for app, feature and handoff entries |
| [../dev/README.md](../dev/README.md) | Local fake Postgres + S3 for testing |
