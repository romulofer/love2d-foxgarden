# love2d-foxgarden

[LÖVE](https://love2d.org) support for [FoxGarden](../foxgarden), as an
extension on top of [`lua-foxgarden`](../lua-foxgarden), the way
[`kmp-foxgarden`](../kmp-foxgarden) sits on top of `spring-foxgarden`.

It reaches the editor only through `fg-extension`. This checkout must sit
beside `foxgarden`.

## What it contributes today

Nothing yet: it is a scaffold that registers under the id `love2d`.

## Not here yet

A build tool that runs the game with `love .` (found by `conf.lua` or
`main.lua`), a run marker on `love.load`, the LÖVE API for
`lua-language-server`, a new-project scaffold, and registration in
`foxgarden`'s `crates/languages`.

## Development

```sh
cargo test --workspace
```
