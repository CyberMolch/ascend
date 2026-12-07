---
paths:
  - "crates/shell/src/map/**"
---

# shell map

The map's model, the modal, the minimap and their parts. The `Tracker` and the `Run` they follow are `run`'s. The state and heading are `client::map`.

## Surface
- `Maps`: the open game's offers, the chosen map, its load, the runs both boards follow; `is_open`, `mapped`, `live_map`, `set_minimap`, `pin_here`, `open_new_pin`, `refresh`, `import`. Emits `MapsEvent` (`Retile`, `PinWithShot`, `Imported`).
- `Titles`: every source's titles in the content locale; `ready`, `refresh`.
- `MapView`: the modal (`show`, `hide`, `set_docked`), `linker` (LINK A MAP), `make_room` (the map tour's route); emits `MapEvent` (`Close`, `Up`, `Tour`). `map_panel` is the page's preview.
- `Board`: one map's model, shared by its parts. `Minimap`: a mini `Stage` over the live board. `LiveMap`: the live game's map for it.
- `Tracker` (`run/`): `next_fix`, a `Lease`. `bind_keys`.

## Owners and flow
- `Maps` follows `RunEvent`s itself; `map` never names the overlay. It gathers offers on `LibraryEvent`, `TitlesEvent` and a language change, asks a source again only when the game, the title or the locale changed, and replaces the task so nothing of another game lands.
- A link wins over a match unless its source is gone; a game with maps of its own takes a link only. A match waits for `Titles` `ready` in the content locale. The chosen map is kept by `Ref`; one withdrawn while open closes.
- `Titles` reads the disk copies alone at start and on a language change; `refresh` goes past them. On `SourcesChanged` it drops a gone source's titles before `Maps` gathers; a changed source's open map loads again, else `MapsEvent::Retile`.
- Each part is its own entity drawn `cached`, observing the `Board`. The board notifies on what a person does, never per frame; the player's moves are `BoardEvent::Moved`, which only the stage hears. The camera is the stage's; `Maps` keeps it on the board before the board lets go of the map.
- Dialogs (packs, views, groups, LINK A MAP) send `Board`'s commands; the board does the file work off the UI thread and acts only on the map the dialog opened on (`Board::map_target`, `shown`), waiting while it loads again.

## State
- Only the big board writes the user's state: `Board::live` (the minimap's) has `saves` off and adopts the big board's `Rc<Saved>`. Map state is written blocking, on each change, in order. A board saves before it swaps or closes a map; `forget` does not.
- The user's pins are addressed by id, never by index; a deleted one is a tombstone `Saved::pins` skips.
- A pack is a layer: a change reaches My map's records only (`target_pin`, the Alt drag, the group picker leave a pack's alone); its pin is read-only with MAKE MY OWN COPY. Import takes a pack only on the map it opened on, one at a time. COMPARE ON MAP's ORIGINAL (`Saved::set_original`) is memory only.
- The counts are `Layers`', made again on every state change (`Board::recount`). A user group's index lies past the map's; icons go by `Face`, never a group's index.
- A hidden map pin never shows, not even to a search, and leaves its group's count; its copy (`clone_pin`) stands in for it and its FOUND is the original's.
- An account import (`Board::import`) lands only while that map is on screen. Media go through `Board::attach` with a `Target` taken when asked, off the UI thread, only while the board holds that map and the pin lives.
- PIN HERE writes on the big board only, for the live run of the game whose maps are listed, at the tracker's next fix for the same run, map and frame.
- A closed map forgets its pins after 3 minutes unless a trainer is live in its game; `open` cancels that.

## Loading
- Snapshots reach a board through `board::show`; a `Cached` one is skipped when the board holds a shared copy. A copy is shared only between the same map and locale (`asked`); a board taking the other's copy before it `settled` loads its own too.
- Tiles, icon sheets and clips load through `client::media`. A tile is asked only when `Tiles::covers` it; the backdrop first, then the view from the middle out. `Absent` (403, 404, 410, bad bytes) is not asked again while the map shows; `Retry` waits from 1 s doubling to 64 s, with no timer.
- The stage drops its tiles when `View::tile_set` changes. `Tiles` and `Images` drop the least recently drawn, never what the last frame drew or needed or a load just brought, through `window.drop_image` in the window it was drawn in (`hide(window)`).
- Picture icons are cut once per copy (`Icons`) and travel with it; views make device-sized images in `Images` by `Face`.
- The `Tracker` asks only while a `Lease` is held or a `next_fix` waited for, one question at a time. The board holds its lease only while open with a tracker and a map with a `Frame`. The minimap follows a record's maps only.

## Rules
- What needs the trainer to place the player or teleport shows only where the open game's copy can (`Board::tracks`, `teleports`) and works only while the game runs (`Board::running`), saying why. TELEPORT HEIGHT and TELEPORTABLE ONLY work without a run.
- The map's keys are fixed (`keys.rs`): Escape, Ctrl+F, Ctrl+B anywhere in it; the rest only on the canvas's layer, so a field never takes them. Escape closes the top thing first (menus, card, group, search, compare, then the map).
- A right-click menu row names itself (`MenuTarget`); each item is offered only while it changes something; a delete asks first (`ui::dialog::ask`).
- Paint allocates nothing per pin or label: per-map data is made once (`Shown::of`, `Images`). Ask for frames only while something moves (`animate`).
- Anything laid over the stage calls `occlude()`: pins hover only while the stage's own hitbox is hovered. `Stage::mini` takes the wheel only.
- Clips decode with `video` on the window's D3D11 device and paint with `paint_surface`, never the atlas; one no frame asked for stops.
- Pin links: only `http(s)` opens; any other, `wemod:` included, does nothing.
- A lightbox takes the focus as it opens and gives it back as it shuts.

## Traps
- The tracker keeps the heading for the whole run on the leaseholder's `Frame`; a lease with another frame starts it over.
- Tiles are decoded with a 1 px border: the atlas filters across an image's edge.
- Closed, a board shows the tracker's last fix; its bearing goes stale.
- Hidden regions are saved by `Region::id`, groups by id; titles older builds saved are `hidden_labels` until `View::resolve` names them.
