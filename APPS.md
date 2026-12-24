# Contract of nas-music-library with the NAS launcher

The contract every application shares with the launcher (package, manifest, permissions, frame
protocol, launcher socket and providers) is `docs/development/external_apps/APPS.md` in the
nas-launcher repository, and the bridge is the one of `@valeriogc/nas-base-app`. This file keeps
only what is specific to nas-music-library, which builds and releases on its own.

## Identity

- id `nas-music-library`, category `media`
- permissions `paths` ["/srv/storage"]
- capability `cache`, version 1, at `/internal/cache`

## Specific to this application

Another application opens an audio file with `openApp('nas-music-library', '?path=/disk-id/Music/song.mp3')`. The path is the logical one of the disk registry, absolute and at most 2048 characters long, and the extensions are `mp3`, `flac`, `m4a`, `ogg` and `wav`. The file plays in the full view of the player whether or not it belongs to a library, and it is not added to one. nas-file-manager uses it for the double click on an audio file.

The capability `cache` holds one entry, `covers`, with the reduced covers. Emptying it only makes the covers be read from the files again.

The application does not ask to stay running in the background. The followed folders are read again at every start, so nothing that changed in the meantime is lost.

The commands that check the repository are in [DEVELOPMENT.md](DEVELOPMENT.md).
