---
paths:
  - "crates/client/**"
---

# client

The app's logic without GPUI: what `shell`'s entities hold and decide, and the files that keep it. Data in, data out; the UI and the tasks stay in `shell`.

## Surface
- `Registry`: the sources, each with its `Capabilities` (`add`, `remove`, `changes`). A `Ref` goes to the source it names; an unknown one answers `Fresh(Err)`. `download(url)` routes `<source>:...` like a `Ref`. `consent`: until the user agreed, `sign_in`, `log_in`, `trainer`, `map` and `account_map` are not polled, so no source touches an account. `games`, `sign_in`, `form`, `log_in` are the first source's.
- `storage`: `Paths` names every app file and folder; `Stored<T>`; `migrate` (v1 to v2, run by `app` before the window); `name` (an id as a file name).
- `media`: the media cache (`load`, `tile`, `path`, `cached`, `forget_missing`, `limit`, `sweep`). `http(s)://` from the CDN, anything else through `Registry::download`. Absent (404; a tile's 403 or 410 too) is kept as an empty file, never asked again.
- `trainer` (`Sheet`, `Shelf`, `settle`, `step`), `library` (`Game`, `Library`, `scan`, `kept`, `browse`, `Links`, `titles`, `rank`), `profile` (`games.json`), `bindings` (`hotkeys.json`, `rebind`, `shared`), `looks`, `locales`, `run`, `api`, `remote`, `plugins`, `Load`, `wine`.
- `map`: `state` (`Saved`, the user's state of a map), `pack` (the `.impack` file), `media` (pins' pictures and clips, named `<sha256>.<format>`), `heading`.

## Map state
- `Saved` holds the view and filters, the user's views (this device's, never merged), found flags, hidden map pins, the user's pins, categories, groups and icons (`mine`), and the packs taken in.
- Records merge one by one later (sync, imports): a found flag and a user's record carry a `stamp` (ms, past its last), a delete is a tombstone, the rules live in `state/records.rs`. Change a pin only through `PinEdit`, `move_pin`, `place_pin`, `delete_pin`.
- A pack is a layer: in memory its records are keyed `<pack id>/<id>` (`pack_of`, `Link::pack`), never written into My map's files. Every change reaches My map's records only. A pack's file is replaced whole, never edited; removed, it is a tombstone first.
- `Pack::parse` checks a pack wherever it is read (format, unique short ids, finite places, `canonical` file names); `pack::read` is bounded. `Export` and `PackFile` hold no `Rc`, so they cross threads.
- `pack::read` keeps a media file only if its bytes are its name's (`take`); `install` writes the media, then `pack.json`, only while the zip still holds the one read.
- `export` holds no account id and `reserve`s its revision at once, written or not, so two exports never share one.
- `restore` (My map's own export) puts My map back: what it lacks a tombstone, what changed stamped again, icons and views only added, found only added. An account import adds found (never removes) and keeps the account's pins by `UserPin::account`, updated unless deleted here.
- `Layers`: the map's categories and groups, then My map's, then the packs', counted (a copy counts once, through its original), made from the map and `Saved` on every change.
- A map's first load takes over 0.7's folder or the older file, staged and renamed whole; one not taken over keeps the state in memory only until the next load. The older files are never written or removed.

## Rules
- A plugin enters and leaves the registry only through `plugins::Plugins`.
- `client::run` is the only code here that reaches `agent`, and names no source. Order: `Runner::prepare` (refuse before any game starts), the plan's `Rival` (`WaitingForApp` until its processes exit; only `close` ends them), `agent::settled`, else `launchers::start` and `agent::wait`, then `Elevation` when the game runs as administrator and the app does not, else `attach` with the process as found.
- `Launch::Required`: a running game of any age is refused as `Restart` before `before_start` touches the install. Otherwise a game younger than `minimum_age` is waited for, never started twice; `Launch::User` with none running is `ExternalLaunch` at once. `before_start` comes before the launch, even one the launcher cannot make, and lives until `start` ends. Dropping the future abandons the run.
- A registration's streams end when it is removed or replaced. The registry's lock is let go before a source is asked.
- No GPUI and no executor: blocking functions run off the UI thread (`blocking::unblock`) and return data.
- An app file is a `Stored<T>` opened from its `Paths` entry by its owner; a constructor takes `&Paths`, never the data folder. `edit` saves at once, blocking: tiny files only. Missing or damaged means the defaults, so a new field is `#[serde(default)]`; a file of another version is never written.
- Keys are the source's ids: no code here splits a `Ref` or names a source. A change of a file's keys or shape is a new version with its step in `migrate`. An id reaches a file name only through `storage::name`.
- Strings a frame prints are made once (`Game::name`, `Game::store`, `Pack::badge`); `shell` turns them into `SharedString` without a copy.
- A rebind answers a held chord with its `Clash`; `reserved` chords are never bound; `Take` unbinds every holder.
- A protocol change bumps `api::VERSION` and regenerates `web/panel/src/api.ts` (`IMPULSE_BLESS=1 cargo test -p client api`). No source id or name goes into a view.
- `Devices` keeps token hashes only, never a token.
- A game on another record's trainer keeps its `GameId`, install and launcher; its build outside the trainer's list is `Unverified`, never `UpdatePending`.
- Stepping follows Wand's, except that `round_to` keeps the decimals of `min` too.
