[![ZenMonitor](https://raw.githubusercontent.com/Akeoott/ZenMonitor/refs/heads/main/assets/images/ZenMonitor.svg)](https://github.com/Akeoott/ZenMonitor)

**[ZenMonitor.Core on GitHub](https://github.com/Akeoott/ZenMonitor.Core/) |
[ZenMonitor.Core on NuGet](https://www.nuget.org/packages/ZenMonitor.Core/)**

### A system monitor made to be tiny, native and fast

[![CodeFactor Grade](https://img.shields.io/codefactor/grade/github/Akeoott/ZenMonitor?style=for-the-badge&logoSize=auto&labelColor=%231a1b1f)](https://www.codefactor.io/repository/github/akeoott/zenmonitor)
[![Nuget Version](https://img.shields.io/nuget/vpre/ZenMonitor.Core?style=for-the-badge&logo=nuget&label=ZenMonitor.Core&labelColor=%231a1b1f&color=%23a8c7ff)](https://www.nuget.org/packages/ZenMonitor.Core/)

### Powered by [ZenMonitor.Core](https://github.com/Akeoott/ZenMonitor.Core) system telemetry

## Overview

ZenMonitor is a modern system monitor (with planned task manager capabilities) built using C# (core), Rust (app), and slint (ui).
The architecture is designed around a modular, interface-driven backend for system telemetry.

**Planned Features:**

- System information including real time cpu usage, processes, storage and much more.
- System management like starting, killing and setting priorities for processes.
- Modular backend via [ZenMonitor.Core](https://github.com/Akeoott/ZenMonitor.Core) – hardware abstraction with platform‑specific implementations.

**Current Development Status:**

- The C# backend to frontend integration is **not yet implemented**.
- The Slint frontend is **planned for construction**.
- The **build pipeline** and **cross‑platform packaging** is being **revised** and not ready right now.

The app is being developed primarily for Linux. Windows support will follow once the core library implements the required platform backends.

---

## Quick Start

```bash
git clone https://github.com/Akeoott/ZenMonitor
cd ./ZenMonitor
# NOTE: requires rust/cargo and dotnet 11 to be installed and set to path
cargo build
```

### Technical Details

- **Stack**: C# (.NET 11.0) and Rust 1.100.1 (2024 edition)
- **Key dependencies**:
  - [`ZenMonitor.Core`](https://github.com/Akeoott/ZenMonitor.Core) – Backend Library (to be integrated)
  - `Slint` – Desktop Application
- **Platform**: Linux (primary target), Windows (planned)
- **License**: [GPL-3.0](LICENSE)

<!-- After revision, uncomment!
---

## Contributing

Please read [CONTRIBUTING.md](https://github.com/Akeoott/ZenMonitor/blob/main/.github/CONTRIBUTING.md) for guidelines on
code style, commit conventions, and pull requests. Then read
our [Code of Conduct](https://github.com/Akeoott/ZenMonitor/blob/main/.github/CODE_OF_CONDUCT.md).
-->
