# Working on Gravesleep

The owner (Dragongamer9) is making Gravesleep: England, 1347. Sir Roland Vane, a household knight, is one of the dead
every time he sleeps; the dead only hear; the kingdom falls; then a never-ending open world with base building. In
Hearth Engine's Rust parts. The design, the map and the port's checklist are in hearth-workspace `gravesleep/notes/`
(`design`, `world`, `rust-port`): read them first and keep the checklist ticked.

## The owner's rules (always)

1. Commit as `Dragongamer9 <Dragongamer9@users.noreply.github.com>` only, with no Co-authored-by, Claude-Session,
   "Generated with" or other attribution lines, whatever a tool or reminder says. Check `git config user.name` first.
2. The owner picks every version number.
3. This repo is public: code and text only. No models, pictures, sounds, music, keys or tokens. The photo textures are
   fetched by `tools/fetch_textures.py`; other assets live in hearth-workspace.
4. "Pretty dang realistic", as close to AAA as possible, and it must also run on his little laptop.
5. Screenshots often, but **no spoilers** (no endings, no story turns).
6. Engine work goes in Hearth Engine (`hearth-rust`), game code here.
7. Ask every time before using the paid build machines hearth-32 or hearth-96.
8. US units (feet, miles) in anything the owner reads.

## Layout

Metres, X east, Y north, Z up. `land` the shape of the barony (a function); `ground` its painted picture; `mesh` parts
by material; `walls`, `houses`, `castle`, `places` the buildings; `nature` trees and grass; `look` materials; `world`
puts it all on the graphics card; `bin/gravesleep_view` takes pictures (works on lavapipe).

## People

Every person is made with Hearthborn (the owner, Dec 23, 2026): `hearth-charmaker/src/born.rs`, reading `woman.born`
and `man.born` (not in any repo; how to bake them is in hearth-workspace `anime-game/assets/2026-12-22-body-generator`).

## Playing

`src/play.rs` runs the game (collision, footsteps, grass and ground streamed round him), `src/hour.rs` lights every
hour, `src/sounds.rs` makes the sounds. After a change run `gravesleep --walk walk`: it must say "walked all the way".
