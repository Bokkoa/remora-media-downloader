# Remora

Desktop media downloader that wraps yt-dlp. For the author and a few friends. Windows only.

Tauri 2 + React 19 + TypeScript, organized with Clean Architecture. Built with Spec-Driven Development (GitHub Spec Kit).

Project rules: [`.specify/memory/constitution.md`](.specify/memory/constitution.md). Specs: [`specs/`](specs/).

## Run

```bash
npm install
npm run tauri dev     # dev
npm run tauri build   # release bundle
cd src-tauri && cargo test
```

## Architecture

Dependencies point inward only: `presentation -> application -> domain <- infrastructure`.

The core (domain + application) imports neither Tauri nor yt-dlp. Per the constitution, the downloader is the only port; the repository trait in the current scaffold predates that rule.

### Backend (`src-tauri/src`)

| Layer | Path | Role |
|---|---|---|
| Domain | `domain/` | Entities, repository traits (ports), domain errors. No framework deps. |
| Application | `application/` | Use cases + DTOs. Depends only on domain. |
| Infrastructure | `infrastructure/` | Implements domain ports (persistence, fs, http, external tools). |
| Presentation | `presentation/` | Tauri commands, managed state, error mapping to frontend. |
| Composition root | `lib.rs` | Wires concrete impls into use cases. |

### Frontend (`src`)

| Layer | Path | Role |
|---|---|---|
| Domain | `domain/` | Entity types, repository interfaces. |
| Application | `application/useCases/` | Use case classes. |
| Infrastructure | `infrastructure/tauri/` | Repositories calling Rust via `invoke`. |
| Presentation | `presentation/` | React pages, components, hooks, styles. |
| DI | `di/` | Container + React context (swap impls for tests/mocks). |

Import alias: `@/` -> `src/`.

## Adding a feature

1. Domain: entity + repository trait/interface.
2. Application: use case.
3. Infrastructure: implement the port.
4. Presentation: Tauri command (register in `lib.rs`) / React hook + component.
5. Wire it in `lib.rs` and `di/container.ts`.
