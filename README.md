# nas-music-library

External application for the NAS launcher. It keeps the music of the NAS in one or more libraries, plays it in the browser and edits the tags of the files. Every repository stands on its own and produces an archive the launcher can install.

## What it does

- **Libraries**. A library follows some folders and may also hold files added one by one. New, changed and deleted files of a followed folder update the library by themselves. A folder whose disk is not mounted keeps its tracks, marked as out of reach, until it comes back. Deleting a library or removing a folder never touches the files.
- **Views**. Tracks are shown as a list or as covers, and can be browsed by artist, album and genre. They can be searched, sorted and narrowed to the ones without a cover, a tag or a reachable file. The covers have three sizes. An album follows its discs and track numbers. Tracks that look like copies of each other are listed together. The files added one by one can be removed from there, and all at once when they are out of reach. The file itself is never deleted.
- **Player**. It has a queue, shuffle, repeat, volume, a full view with the next tracks, the keys of the keyboard and the media controls of the device. The next file is opened shortly before the end of the current one. The ReplayGain of a track, when present, only turns the volume down. The music goes on while another application is in front, and stops when the window of the app is closed.
- **Tags**. Title, artist, album, year, genre and cover are written in the original files, for one track or for a selection. A cover can be given to the whole album, and the genres already in the library are suggested.
- **Import and export**. A library is saved to a JSON file and read back, joined to the present one or in its place. The list of its tracks can be saved as CSV or text.

The formats are MP3, FLAC, M4A, OGG and WAV. Files are never converted, so a codec the browser does not know is reported and not played.

On a phone a tap plays a track and a long press selects it. Order, filters, selection and the addition of music are in the options beside the play button, and the player is a single line that opens in the full view.

The keyboard drives the player while no field or button has the focus.

| Key               | Action                    |
| ----------------- | ------------------------- |
| Space             | Play and pause            |
| Left, right arrow | Five seconds back, ahead  |
| `N`, `P`          | Next, previous track      |
| `M`               | Turn the sound off and on |

## Local start

Requires Node.js 24, pnpm and Rust/Cargo.

```bash
pnpm install
pnpm run build
pnpm run backend:dev
```

In a second terminal run the UI.

```bash
pnpm run dev
```

Vite serves the UI on `http://127.0.0.1:1420/` and forwards `api/...` to the backend over a Unix socket. `NAS_APP_SOCKET` changes the path of the socket. In development the files are the ones in `NAS_STORAGE_ROOT`, or in `backend/data/storage` when it is not set. Folders and files are chosen in the Explorer picker opened by the launcher, so outside the launcher they are added through the API.

```bash
curl -X POST -H 'Content-Type: application/json' -d '{"path":"/Music"}' \
  http://127.0.0.1:1420/api/libraries/1/folders
```

The SQLite database uses `NAS_DB_PATH` when set, otherwise `$STATE_DIRECTORY/music-library.sqlite3`, and in development it is created in `backend/data/`. The reduced covers are kept beside it in `covers/`, up to 256 MB, and can be emptied from the launcher without losing anything.

For structure, tests and checks see [DEVELOPMENT.md](DEVELOPMENT.md). The contract for installation and communication with the launcher is in [APPS.md](APPS.md), and packaging and release are in [NAS.md](NAS.md).
