---
paths:
  - "crates/shell/src/overlay/**"
---

# shell overlay

`overlay/`: `Layer` (window mode; `inside.rs` its IN-GAME side), `InGame`, `Hud`, `Glance`, `Docks`, the OVERLAY tab.

## Surface
- `Layer`: `toggle`, `enter`, `leave`, `is_over`, `exclusive`, `hotkey`, `key(Slot)`, setters. Emits `Playing` (on change only) and `Pressed(Slot)`; tells `Input` its `input::Hud` (`Off`, `Over`, `Inside` once the layer takes keys in the game, cleared first on the way out).
- `InGame`: the one owner of the live run's canvas and the one resolution of its mode (`mode`: the game's `GameProfile::overlay`, else the tab's; OVER THE GAME reads as IN-GAME under Wine). Emits `InGameEvent`; `veil` hides its layers for a shot (a `Veiled` guard). Layer 0 is the HUD's, 1 `Glance`'s.
- `Hud`: the overlay's view, drawn by the page in its place while `Layer::is_over`; makes the `Docks`, the dock's `Minimap`, the `Glance` and the `Warning`; emits `Entered`.
- `Glance`: the HUD minimap window, a `PopUp` that never takes input.
- A new dock is a `Spec` static listed in `DOCKS` (`hud.rs`) and an arm in `Hud::render`.

## Rules
- Hotkey, foreground events, activation loss and UI asks are `Ask`s run one at a time by the one `switch` task. Win32 calls that move, show, raise, lower or cloak our window run there (or in `Glance`'s call task), never inside a GPUI update: they run GPUI's callbacks at once.
- The window stays cloaked until a frame of the new layout shows (`reveal`, 500 ms at most).
- The overlay goes over the live game only, never the desktop or another app; a window hidden or minimized before goes back so as it leaves. If it does not get the foreground, it leaves again.
- Its keys (`Slot`s too) are bound in `Input` as `Scope::Hud`: they act, hidden from other apps, only while the live game is in front or the HUD is up. A `KeyCap` binds them through `Hotkeys`' capture; refused when another overlay key or a cheat holds the chord.
- The same keys work in both modes: over the game the HUD has the focus; inside, `Input` sends each key to `inside::type_keys`, which makes a keystroke in the game's layout and dispatches it outside any update. While typing the window is held active (`hold_active`). Key-ups, IME and dead keys do not come.
- OFF: no canvas, no keys bound, no entering, `Glance` hidden.
- `InGame` asks for the canvas (`Registry::enter`) off the UI thread on `Live` or a switch to IN-GAME; any `Err` falls back to over the game quietly. The first ask waits (60 s at most) for the game's window to be of a game's size: an Unreal game holds a hidden window in front while it loads. A generation number bumps whenever the canvas drops, so a late answer is dropped; one ask at a time, and one that lands stale asks again for the run live then.
- Inside: the main window, cloaked and never activated, sits frameless right behind the game at its client origin, mirrored into layer 0 with the global block. The game keeps the focus. Mouse input is posted (`topmost::post_input`), which carries no modifiers.
- Under Wine the overlay never goes over the game (no input, no transparency there): it waits for the canvas's size, and a canvas refused or not ready 10 s after it came is the `Unavailable` dialog and OFF for that game.
- `Glance` is `pass_through` before its first show. It draws inside the game's frame when the canvas is `Ready`, else as a topmost window: it stays topmost until a frame reached the canvas; leaving stops the mirror, hides the layer, then uncloaks. Its rect is read on the mirror's start, `Resized` and `Playing` changes, never per frame. Mode, rect and visibility are placed together.
- `exclusive` is read once per entry, before our window covers the game (Windows answers for the whole session, seconds late).
- Entering closes the cheat list's menu, editor and capture; the page closes its parts on `Entered`. The `Hud` takes the focus back from a closed dialog, never from one still open (`Dialogs::refocus`).
- The MAP dock shows the page's `MapView`; the `Hud` places it on each `Docks` and `Maps` change, so the focus never stays in a gone map. The overlay tells `Maps` whether the MINIMAP dock shows (`set_minimap`).
- PIN HERE WITH A SHOT: the `Hud` gives `Maps::pin_here` the shot (`shot.rs`), so the map never names the overlay; the layers are veiled 120 ms before the capture.
- Dock layout is one for all games (`docks.json`), saved on toggle, raise and release; `fit` keeps a dock on screen.

## Traps
- Windows refuses `SetForegroundWindow` without the last input, and a hooked press gives none: `take_input` sends an empty input and attaches to the front window's input for the call.
- Raise only after GPUI's fullscreen switch, or the layer's rect is saved for the way back. Restore first: a minimized or hidden window has no rect. The switch is set, never toggled blind. `lower` never goes behind a topmost window.
- Never read the foreground from a foreground event: it may be late; `switch` reads `topmost::foreground()`.
- `give_back` restores a minimized game with `ShowWindowAsync`: a hung game must not hang the caller.
- Windows skips our keyboard hook while we are in front if we registered raw input: tao's raw input stays off (`DeviceEventFilter::Always` in `wand`'s webview).
- Over the game the window is transparent and the kit's `Surface` paints a background too: `see_through` clears both.
