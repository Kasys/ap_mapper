# OpenSpot reference

> Status: External project reference. This document records areas worth studying; it does not propose adopting OpenSpot or copying its implementation.

[OpenSpot repository](https://github.com/hanzlahabib/openspot)

OpenSpot is a Rust-based, cross-platform Wi-Fi analyzer and site-survey application for Windows, Linux, and macOS. Its scope is broader than AP Mapper's current scanner: it combines live network inspection, 802.11 information-element decoding, floor-plan surveys, signal heatmaps, planning, and reporting.

The project is useful as a reference for how a Rust application can organize Wi-Fi discovery and site-survey features.

## Areas worth investigating

When returning to this reference, inspect the current repository rather than relying on this summary:

- **Platform scanning:** How Windows, Linux (`nl80211`), and macOS (CoreWLAN) scanning are separated and exposed to shared application code.
- **Shared data model:** How scan results represent BSSIDs, frequencies, channels, channel widths, signal measurements, and platform-specific fields.
- **802.11 information elements:** How the project parses advertised capabilities and security information.
- **Survey workflow:** How floor plans, calibration, walked paths, and signal samples are represented.
- **Heatmap generation:** How measurements become coverage and interference visualizations.
- **Validation:** Which platform and hardware features are verified, partially implemented, or unverified.
- **Crate boundaries:** Which UI-independent crates could offer useful architectural ideas.

Useful starting points in the repository include its README, architecture documentation, validation notes, and the platform scanning implementations.

## Relevance to AP Mapper

AP Mapper currently uses `kawaiifi` for cross-platform network discovery and sends complete scan snapshots to its frontend. OpenSpot may provide ideas for future survey workflows, richer scan metadata, and a more explicit boundary between platform-specific scanning and shared application logic.

Do not assume its current platform support is equally mature on every operating system. The project README describes Windows scanning as verified on a real adapter, while Linux and macOS hardware behavior has not yet been fully verified.

## Reference links

- [OpenSpot repository](https://github.com/hanzlahabib/openspot)
- [OpenSpot README](https://github.com/hanzlahabib/openspot#readme)
- [OpenSpot documentation directory](https://github.com/hanzlahabib/openspot/tree/main/docs)
