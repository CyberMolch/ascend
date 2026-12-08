---
paths:
  - "crates/{keyhook,topmost,tray,video,sound,capture,firewall,journal,disk,fetch,pe,updater}/**"
---

# Platform leaves

Small Windows and I/O crates with no dependency on our other crates but `model` (`keyhook`). Each is data in, data out; blocking calls run off the UI thread.

## keyhook
- `Matcher` over `Trigger`s: a `model::Chord` (as Wand: the longest active chord wins, a chord bound twice fires both) or a `Key` (exact modifiers of either side and one key, as `RegisterHotKey`). `replace` keeps the keys held.
- `Hook` runs on its own thread, never the tao/WebView2 thread: Windows removes a hook that stalls. Its handler returns at once; true on a down hides the key from every app. The keys down at its start come first as `held`. A key the system has up at the next press (lock screen, UAC) is released then.
- The mouse hook runs on every move: on only while asked (`set_mouse`).

## topmost
- `Watch` (the foreground hook's thread; its sink forwards to a channel) and raw-HWND calls taking `isize` handles, made outside GPUI updates. `raise` says whether the window took the foreground; `take_input` first, since a hooked press gives no right to it.
- `cloak` is DWM's; where it cannot be read (Wine) a layered window with no opacity stands in.
- `exclusive(game)`: D3D fullscreen and the game covering its monitor; the state is the session's and lags. `post_input` posts mouse messages only; a wheel's client point becomes the screen point Win32 wants.

## tray
- `Tray` lives on GPUI's main thread; dropping it removes the icon. `claim(after)` is the single-instance mutex: a second start wakes the first; `after` (an update's restart) is waited for, not woken. `app` skips it in a debug build. `notify` is Windows' own note from the icon (ASCEND: the close button that hides the window says where it went).

## video, sound, capture
- `Playback::start(file, device)`: MP4 decoded on its own thread to NV12 textures on the window's D3D11 device (multithread protected); `frame` never blocks; a `Frame` returns its texture to the pool when dropped.
- `sound::play`: async `PlaySoundW`, one at a time, never waits; WAVs made in memory once, no files ship; a missing user file plays the built-in tone. `is_clip` reads the file.
- `capture::window`: one frame through Windows.Graphics.Capture, blocking, its own D3D11 device; a topmost window over the target is not in it, a layer drawn into its frame is.

## firewall
- `reach(program, port)` reads the policy without admin; a Block rule wins over an Allow; a rule scoped to a service, package, user, address or interface counts for nothing (a VPN's allow-all must not read as open).
- `allow(program)`: an elevated hidden PowerShell through UAC adds the rule for Private and Domain only, never Public. The path goes in as base64, never into the script's text.

## journal
- `init` first in `main`. `OURS` lists the workspace crates (a test fails when one is missing). Messages are one line, the profile path scrubbed.

## disk
- `replace` writes every app file (a temp file named from `TEMP`, then a rename). `rename` retries briefly past an antivirus lock, for the update's swap. `stage` for a file written as a stream (`Staged::publish`, removed if dropped).
- `Stored<T>`: missing means the defaults, not JSON moves aside, an object carries `VERSION` and one of another version is never written. `get_mut` marks it dirty and `flush` saves; `try_edit` publishes only what saved. The default has no file and never saves.

## fetch
- `get(url, etag)`: blocking GET for public CDNs only; the WeMod API goes through `wand`'s bridge. https only (plain http to this machine for a test feed, never after an https hop). Body capped at `MAX_BODY` (64 MiB), left unread on a 304 (GitHub's names an encoding with no body) and on a 4xx or 5xx. Fails on a 30 s stall, never on the whole time. An error names the host, never the URL. `name_as(domain, agent)` sets a domain's User-Agent once.
- `open`, `range` (exactly the asked bytes as a 206, else an error), `get_bare`. Redirects are followed by hand, 5 at most.
- `guarded` for plugins: https only, every hop passes `allowed(host)`, public addresses only, no proxy, no headers but the user agent; out of scope or past `limit` is an error carrying `Refused`.

## updater
- `check` reads a GitHub-shaped release list; a draft, a non-semver tag or a release without an asset with a SHA-256 `digest` and an https address is dropped, so nothing unverified is offered. Releases carry `ASCEND.zip` and `ASCEND.exe`: an Impulse release (`Impulse.*`) is never an ASCEND update. `newer` never offers a downgrade or the skipped version.
- The feed is the publisher: the digest vouches for the transport, not the feed. ASCEND's own is `about::feed()`, from `ASCEND_REPO` at build time; none, and nothing is asked (`Status::NoFeed`), never Impulse's in its place. Another feed is the user's choice (`update_feed`).
- `download` writes `<exe>.new` after the digest matches; a zip's digest is checked before it is parsed, then its one `ASCEND.exe` entry is extracted up to `MAX_BODY`. `swap` renames the running exe to `.old`, then `.new` into place, and puts the old one back on failure. `cleanup` at start; `restart` passes `--restarted <pid>` for `tray::claim`.
- `sections(CHANGELOG.md)`: `## [x.y.z] - YYYY-MM-DD`; a `-pre` shares its release's section.

## pe
- `header`, `export`, `export_slot`, `code`. `header` reads headers only: executables can be gigabytes.
