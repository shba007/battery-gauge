# battery-gauge

> ESP32 firmware in Rust (ESP-IDF), scaffolded from [iotemplate](https://github.com/shba007/iotemplate).

## Quick Start

```bash
scripts/dev.sh setup   # tooling, git hooks, creates .env
scripts/dev.sh flash   # build + flash + serial monitor (ESPFLASH_PORT=COM3 to pick a port)
```

Configuration lives in `.env` (git-ignored, created from `.env.example` by `scripts/dev.sh setup`) and is injected at build time by `firmware/build.rs`.

## Schematic

A resistor divider scales the battery voltage into the ESP32 ADC range. The firmware reads `GPIO34` (ADC1) and maps raw
`430 … 600` to `0 … 100 %`. **Choose R1/R2 for your battery** so a full battery lands near raw 600 and re-tune
`min_raw` / `max_raw` in `firmware/src/main.rs`; the divider values are not stored in this repo.

![battery-gauge wiring schematic](./assets/schematic.svg)

Source: [`assets/schematic.dot`](./assets/schematic.dot) ([Graphviz](https://graphviz.org), plain text). Edit it, then re-render with
`dot -Tsvg assets/schematic.dot -o assets/schematic.svg`. Blue = logic, red = power, black = ground, orange = motor,
purple dashed = wireless.

![battery-gauge pinout](./assets/pinout.svg)

Pinout overlay on the ESP32-DevKitC board art ([`assets/pinout.svg`](./assets/pinout.svg), editable SVG; open it full size to zoom).

| Pin    | Use                                                        |
| :----- | :--------------------------------------------------------- |
| GPIO34 | ADC1_CH6 (input-only), reads the divider tap; raw 430–600 → 0–100 % |
| GND    | Battery − (common ground)                                  |
| 5V     | USB / charger power for the ESP32                          |

## Layout

```text
├── .cargo-husky/     # git hooks (`pre-commit`, `commit-msg`) installed by cargo-husky
├── .github/          # CI/CD workflows (`integrate`, `release`, `deploy`)
├── firmware/         # the ESP32 crate (target `xtensa-esp32-espidf`, toolchain `esp`)
├── hooks/            # empty host crate whose only job is to install the git hooks
├── scripts/          # setup / build / flash / monitor / check / release helpers
├── web/              # Svelte + TypeScript + Tailwind frontend
├── cog.toml          # commit types, bump + changelog rules
└── .env.example      # copy to .env (git-ignored)
```

## Scripts

| Script                     | Purpose                                                                   |
| :------------------------- | :------------------------------------------------------------------------ |
| `scripts/dev.sh setup`     | Install tooling, install git hooks, create `.env`                       |
| `scripts/dev.sh build`     | Build `web/` (if present) and the firmware (`--release` supported)        |
| `scripts/dev.sh flash`     | Build, flash, open the serial monitor                                     |
| `scripts/dev.sh monitor`   | Serial monitor only                                                       |
| `scripts/dev.sh check`     | What CI runs: fmt, clippy `-D warnings`, release build                    |
| `scripts/release.sh`       | Version sync and release notes (used by `cog bump` and CI)                |

Build output stays in the project: `firmware/target` and `firmware/.embuild` (both git-ignored). See the
[template README](https://github.com/shba007/iotemplate#troubleshooting) if a Windows path-length error appears.

## Git hooks and CI/CD

- `pre-commit`: gitleaks, then rustfmt on staged files (`HUSKY_CLIPPY=1` adds clippy).
- `commit-msg`: [Conventional Commits](https://www.conventionalcommits.org), checked by `cog verify`.
- GitHub Actions: `integrate.yml` (checks + release PR), `release.yml` (GitHub Release), `deploy.yml` (firmware assets).

## Releasing

Work on `develop` with Conventional Commits. A green push opens a `ci(release): update version` PR (`cog bump`); merge it,
then promote `develop` to `main` with a **merge commit**. `release.yml` publishes the GitHub Release and `deploy.yml`
attaches the firmware (`.elf`, merged `.bin`, checksums). One-time setup: a `GH_PAT` secret and "Allow GitHub Actions to
create pull requests". Full description: [iotemplate README](https://github.com/shba007/iotemplate/blob/main/README.md#releasing).
