# TangramBox

> English | [中文](README.md)
>
> An open-source, **offline-first** toolbox of small office utilities — built with Tauri 2 + Rust, **everything is a plugin**.
> Designed for Chinese office workflows. Every tool runs locally and fully offline — **usable on intranets and in classified environments**, portable and green (no install footprint).
> Target platforms: **Windows 10 / 11** and **Ubuntu 22.04+ (x64)**; macOS is second-tier — contributions welcome, but not a release gate.

**About the name**: the seven pieces of a tangram can be assembled into anything — just as a single host (a harness) plus one plugin contract can assemble anyone's own toolbox; a small tool you write yourself, packaged to the contract, is one more piece of that puzzle. The repository is named `tangrambox` (verified via GitHub Search API on 2026-11-23: zero exact-name collisions; it avoids both the `Tangram` name already taken by Alibaba/a map engine, and the `万彩 / OfficeBox / 办公大师` family of names and their variants). Trademark and domain checks remain an open S0 item, see [docs/POSITIONING.md](docs/POSITIONING.md#命名与商标s0-收尾待办).

## Design philosophy: everything is a plugin

The host is a thin harness — it provides the base plate, the plugin contract, the permission boundary and the lifecycle, and nothing else. Every tool, whether a built-in PDF merger, a community-contributed plugin, or a small utility you hacked together yourself, is an **equal plugin**: the same manifest, the same IPC message, the same form protocol — no backdoors, no privileged channels. This idea continues an established harness tradition — the harness only handles scheduling and contracts; the content grows from everyone.

## Why this exists

- Wanhui Office Master (OfficeBox) **shut down on 2026-05-26** and is no longer maintained; its offline package is now orphaned.
- Existing open-source toolboxes (Stirling PDF, toolknit-desktop, jt-doc-tools, etc.) none of them combine "fully offline + intranet-usable + Chinese office workflows" — a vacuum.
- TangramBox re-implements that proven "toolbox" product shape from scratch via a **clean-room** approach, and hands it to the community to maintain together.

## Compliance

This project is an independent clean-room implementation and has **no affiliation with Guangzhou Wanhui Information Technology Co., Ltd. or its OfficeBox product**. It contains none of their code, icons, copy or assets; the names "万彩办公大师" and "OfficeBox" appear only as historical background in plain text. The red lines and legitimate paths are documented in [docs/POSITIONING.md](docs/POSITIONING.md), and hard constraints are written into [GOVERNANCE.md](GOVERNANCE.md).

## Current status

**S1: the skeleton and plugin discovery are up and running** — the Tauri 2 + React/Vite host is in place: three commands (`greet` / `host_info` / `list_plugins`), frontend `pnpm build` / `pnpm lint`, and Rust `cargo test` / `clippy` / `fmt` all pass; `tauri dev` successfully created a window and enumerated `examples/hello-world` in the UI. Governance files, plugin contract v0.1 (with a runnable reference plugin), the first batch of tools and the compliance boundary were completed earlier. Remaining S0 items (trademark/domain checks, the GitHub username in `MAINTAINERS.md`) are being wrapped up in parallel. No business tools yet. Progress: [docs/PLAN.md](docs/PLAN.md#s0-收尾清单阻塞-s1-的事项) and [ROADMAP.md](ROADMAP.md).

> **Note**: the full documentation set is currently written in Chinese (the primary audience is Chinese office users). English documentation will follow. See the index below.

## Documentation index

| Document | Contents |
|---|---|
| [ROADMAP.md](ROADMAP.md) | S0–S4 overview, cadence, gates |
| [docs/PLAN.md](docs/PLAN.md) | Full phased plan (deliverables, task tables, change log) |
| [GOVERNANCE.md](GOVERNANCE.md) | Roles, decision process, breaking changes, compliance hard rules |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Two contribution paths (plugin / core), PR conventions |
| [MAINTAINERS.md](MAINTAINERS.md) | Who is responsible for what |
| [PLUGIN_CONTRACT.md](PLUGIN_CONTRACT.md) | **Plugin contract v0.1 draft (the project's core asset)** |
| [examples/hello-world/](examples/hello-world/README.md) | Runnable reference plugin for the contract (copy it and be up in a day) |
| [docs/POSITIONING.md](docs/POSITIONING.md) | Target users, competitive landscape, differentiation, compliance boundary |
| [docs/TOOLS.md](docs/TOOLS.md) | First 4 core tools + optional OCR, each with its own "minimum viable definition" |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Tauri 2 layering, plugin isolation, S1 tasks and decision points |

## License

[Apache-2.0](LICENSE) — includes an explicit patent grant, permissive for both personal and commercial use, avoiding the uncertainty AGPL creates around network-distribution clauses.
