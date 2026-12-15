# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.17](https://github.com/so1ve/inkcairn/compare/v0.1.16...v0.1.17) - 2026-12-15

### Added

- add collapsible code blocks, language icons, and English-only UI
- redesign theme with humanist editorial layout

### Other

- format dates at build time instead of in client JS
- publish nightly prerelease binary on main

## [0.1.16](https://github.com/so1ve/inkcairn/compare/v0.1.15...v0.1.16) - 2026-12-10

### Other

- bump limn to 0.9

## [0.1.15](https://github.com/so1ve/inkcairn/compare/v0.1.14...v0.1.15) - 2026-12-01

### Other

- bump limn
- *(deps)* update rust crate blake3 to v1.8.9 ([#45](https://github.com/so1ve/inkcairn/pull/45))
- *(deps)* lock file maintenance ([#42](https://github.com/so1ve/inkcairn/pull/42))

## [0.1.14](https://github.com/so1ve/inkcairn/compare/v0.1.13...v0.1.14) - 2026-11-29

### Added

- migrate highlighter from syntaxmate to limn-hl

### Other

- *(deps)* update rust crate blake3 to v1.8.8 ([#40](https://github.com/so1ve/inkcairn/pull/40))
- *(deps)* update rust crate clap to v4.6.10 ([#39](https://github.com/so1ve/inkcairn/pull/39))
- *(deps)* update rust crate anyhow to v1.0.105 ([#38](https://github.com/so1ve/inkcairn/pull/38))
- *(deps)* lock file maintenance ([#36](https://github.com/so1ve/inkcairn/pull/36))

## [0.1.13](https://github.com/so1ve/inkcairn/compare/v0.1.12...v0.1.13) - 2026-11-23

### Fixed

- *(git)* follow file history across renames for creation date
- *(theme)* keep heading anchor links visible

### Other

- pin firn@v1 and push explicit build outputs

## [0.1.12](https://github.com/so1ve/inkcairn/compare/v0.1.11...v0.1.12) - 2026-11-22

### Added

- *(theme)* render descriptions directly as lead and refine excerpts

### Other

- migrate binary cache from oranc to firn
- *(deps)* update rust crate clap to v4.6.9 ([#34](https://github.com/so1ve/inkcairn/pull/34))
- *(deps)* update rust crate clap to v4.6.8 ([#33](https://github.com/so1ve/inkcairn/pull/33))
- *(deps)* lock file maintenance ([#31](https://github.com/so1ve/inkcairn/pull/31))

## [0.1.11](https://github.com/so1ve/inkcairn/compare/v0.1.10...v0.1.11) - 2026-11-15

### Added

- *(theme)* set reading text in serif and bundle Latin fonts

### Other

- migrate Nix cache to GHCR
- *(deps)* update rust crate ureq to v3.5.2 ([#30](https://github.com/so1ve/inkcairn/pull/30))
- *(deps)* lock file maintenance ([#29](https://github.com/so1ve/inkcairn/pull/29))
- *(deps)* update rust crate notify to v8.2.2 ([#28](https://github.com/so1ve/inkcairn/pull/28))
- *(deps)* update rust crate ureq to v3.5.1 ([#27](https://github.com/so1ve/inkcairn/pull/27))
- *(deps)* lock file maintenance ([#25](https://github.com/so1ve/inkcairn/pull/25))
- *(deps)* lock file maintenance ([#24](https://github.com/so1ve/inkcairn/pull/24))
- *(deps)* update rust crate notify to v8.2.1 ([#23](https://github.com/so1ve/inkcairn/pull/23))
- *(deps)* update all non-major dependencies ([#22](https://github.com/so1ve/inkcairn/pull/22))
- *(deps)* update rust crate tokio to v1.54.0 ([#20](https://github.com/so1ve/inkcairn/pull/20))
- *(deps)* lock file maintenance ([#19](https://github.com/so1ve/inkcairn/pull/19))
- *(deps)* update all non-major dependencies to v1.0.154 ([#11](https://github.com/so1ve/inkcairn/pull/11))

## [0.1.10](https://github.com/so1ve/inkcairn/compare/v0.1.9...v0.1.10) - 2026-10-12

### Added

- bump deps

### Fixed

- move scrollbar padding to `<code>` instead of `<pre>`

### Other

- fix clippy
- move structs
- unify post and page rendering context

## [0.1.9](https://github.com/so1ve/inkcairn/compare/v0.1.8...v0.1.9) - 2026-10-10

### Added

- display a collapsed description on article page

### Fixed

- match corresponding discussion through sha1 matching

### Other

- configure renovate ([#10](https://github.com/so1ve/inkcairn/pull/10))

## [0.1.8](https://github.com/so1ve/inkcairn/compare/v0.1.7...v0.1.8) - 2026-08-28

### Added

- use RFC3339 by default

### Fixed

- prefer post description when possible

## [0.1.7](https://github.com/so1ve/inkcairn/compare/v0.1.6...v0.1.7) - 2026-08-28

### Fixed

- inherit code font family

## [0.1.6](https://github.com/so1ve/inkcairn/compare/v0.1.5...v0.1.6) - 2026-08-28

### Added

- minimal image lightbox
- drop code line number

### Fixed

- adjust code block z-index

### Other

- reorder code

## [0.1.5](https://github.com/so1ve/inkcairn/compare/v0.1.4...v0.1.5) - 2026-08-28

### Added

- optimize scrollbar visual effects
- use a fixed bar instead of floating tips for code blocks
- dropped line break
- improve codefence display
- use `syntaxmate` for highlighting

### Fixed

- add description when `GITHUB_TOKEN` not set

### Other

- split file registration
- use macros for resource registration

## [0.1.4](https://github.com/so1ve/inkcairn/compare/v0.1.3...v0.1.4) - 2026-08-28

### Added

- discus comments
- publish full content in feed
- repost

### Fixed

- make copy botton visually centered

### Other

- fix
- link to demo

## [0.1.3](https://github.com/so1ve/inkcairn/compare/v0.1.2...v0.1.3) - 2026-08-27

### Fixed

- optimize code tip

## [0.1.2](https://github.com/so1ve/inkcairn/compare/v0.1.1...v0.1.2) - 2026-08-27

### Other

- add binstall metadata

## [0.1.1](https://github.com/so1ve/inkcairn/compare/v0.1.0...v0.1.1) - 2026-08-27

### Added

- use onehalf theme for less italic
- remove blockquote margin
- allow ordering posts by filename
- introduce `devices` card
- use catppuccin themes
- automatically pick available port
- friend links
- allow syntect highlight `diff` syntax type
- introduce `two_face` for more syntaxes
- provide nix flake
- link to inkcairn
- implement inkcairn

### Fixed

- ensure display consistency across different systems
- apply css prefix to every generated classes
- allow building in repositories that have 0 commit
- correct updated detection logic
- adjust Draft badge position

### Other

- update demo
- replace demo post with a markdown showcase
- just use cargo to build demo site
- update cargo description
- update demo site
- deploy demo site
- add license and credits
- add one-line description
- configure release
- use while-let loops
- update
- add a draft demo
- apply automatic fixes
- init
