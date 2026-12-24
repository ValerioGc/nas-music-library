# Development of nas-music-library

The Vue/TypeScript UI is in `src/` and the Rust/Axum backend is in `backend/`. The shared scripts are in the library `@valeriogc/nas-base-app`, while manifest and version are in `nas-app.json`, `package.json` and the Cargo metadata. `src/assets/logo.svg` is the source of the logo and the UI icons are in `src/assets/icons/`.

## Conventions

Use the Composition API with `<script setup lang="ts">`, imports through the `@/` alias, scoped SFC styles, CSS names with `_` and UI texts in the catalogues `src/i18n/locales/en.ts` and `it.ts`. Code, method names, test descriptions, this document and the README are in English. The NAS theme comes from the context of the iframe, and palette, SCSS partials and shared components come from `@valeriogc/nas-base-app`. `src/services/nasShell.ts` adapts the answers of the bridge to the screens and `src/composables/useNasLauncherContext.ts` binds it to the catalogue of the app. The form fields share the `%field_control` placeholder of `src/styles/global.scss`.

The FE tests are in `src/tests/unit`, `component`, `scripts` and `e2e`, with sub-paths mirroring `src/`, and `src/tests/helpers` holds the fake backend and the fake audio element. The Rust tests are in `backend/tests`, in the same folders as `backend/src`. `tests/audio/fixtures.rs` builds a small file of each format, so no audio file is kept in the repository. The E2E tests start the real backend on temporary storage and database (`playwright.config.ts`) and play real files.

## Interface

- `stores/libraryStore.ts` holds the open library and asks for its status at intervals. The tracks are read again only when the revision changes. During a scan they are read only once they have grown by half.
- `stores/playerStore.ts` holds the queue and the state of the playback, and is the only user of `services/audioEngine.ts`, which wraps the audio elements.
- `services/tracks.ts`, `duplicates.ts` and `trackList.ts` search, sort, group, compare and export the tracks in memory, without requests.
- `composables/useVirtualList.ts` renders only the rows in view. The list and the covers both use it, so a library of tens of thousands of tracks scrolls like a small one.
- `composables/usePreferences.ts` keeps view, order, columns, volume and last library in a document of the backend.

## Backend

- `library/` keeps the libraries. `store.rs` is the database and `routes.rs` answers the interface. `scan.rs` compares the followed folders with the database and reads only the files whose size or date changed. `watcher.rs` starts a scan three seconds after the last change of a folder, and reads again every ten minutes the folders of the network disks, which announce no change.
- `audio/` works on the files. `tags.rs` reads and writes the tags with `lofty`, and `covers.rs` keeps the reduced covers, small for the lists and large for the rest.
- `storage.rs` resolves the logical paths on the disks of the launcher registry and refuses a disk that is not mounted and a path that leaves it.
- `gzip.rs` compresses the list of the tracks, the only long answer.
- `documents.rs` keeps the preferences and `caches.rs` answers the cache page of the launcher.

An edit of the tags is made on a hidden copy beside the file. The copy is read again, its audio is compared with the original, and only then it takes the place of the original with its permissions. An interrupted write leaves the original as it was, and a later scan removes a copy left behind. An edit is refused when the file changed in the meantime.

The interface is sent with a content policy, `CONTENT_POLICY` in `main.rs`, so that a script slipped into the page is not run and nothing is loaded from another site. A new source of scripts, pictures or data has to be added there. The policy is not applied by the development server, so a change of this kind is tried with the backend.

The work on files runs on blocking threads, never on the workers of the server. The errors go to the interface as a code, which the catalogues translate, and never carry a path of the system.

## Dependencies and shared library

Dependencies, lockfiles and the use of `@valeriogc/nas-base-app` follow the section "For the
applications" of `DEVELOPMENT.md` in nas-base-app. In short, run `pnpm run lock:npm` after
`pnpm add`, `update` or `remove`, and keep a token with `read:packages` in `~/.npmrc` to install
the library.

`lofty` must stay at 0.26 or later. The 0.25 versions damage a file whose tags reach its end and write a wrong size in the WAV files.

## Checks

```bash
pnpm install
pnpm run format:check
pnpm run lint
pnpm run type-check
pnpm test
pnpm run test:e2e
pnpm run test:coverage
cargo fmt --manifest-path backend/Cargo.toml --all --check
cargo clippy --manifest-path backend/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path backend/Cargo.toml
pnpm run nas:package
pnpm run nas:test
```

`pnpm run format` applies Prettier, ESLint and the spacing of the components, while `pnpm run format:sfc` runs only the last step. The E2E tests start their own Vite on port 14231 and Axum on `nas-music-library-e2e.sock`, with temporary storage and database, and never reuse a development server. `release:merge` creates commit and tag, so try it only in an isolated temporary Git repository.

The package must work even when moved out of the checkout, so do not reference `external-apps/` or files of the launcher. For the full contract see [APPS.md](APPS.md).
