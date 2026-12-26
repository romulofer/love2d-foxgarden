# love2d-foxgarden

[LÖVE](https://love2d.org) support for [FoxGarden](../foxgarden), as an
extension on top of [`lua-foxgarden`](../lua-foxgarden), the way
[`kmp-foxgarden`](../kmp-foxgarden) sits on top of `spring-foxgarden`.

It reaches the editor only through `fg-extension`. This checkout must sit
beside `foxgarden`, which compiles it in.

## What it contributes today

- A `love` build tool, found by `conf.lua` or `main.lua` in the project root.
  Running the project runs the game, whichever of its files is open: the
  project itself, or the one game in a folder below it, however deep.
- A run marker (▶) on `love.load`, or on the first `love.*` callback when
  there is none, in a project of any kind (a library's `examples/`). It runs
  the game folder, the nearest one holding `main.lua`,
  with the `love` on `PATH` (or the macOS app bundle's). The game's `print`
  reaches the run panel as it is printed (through `stdbuf -oL` when it is on
  `PATH`), and LÖVE's `Error: <file>:<line>: <message>` lines are clickable.
- LÖVE's API for `lua-language-server`, which completes and describes `love.*`
  without a `.luarc.json`. What a `.luarc.json` of the project says wins.
- A new-project template: a window with a square that the arrow keys move.

## Development

```sh
cargo test --workspace
```
