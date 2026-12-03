# kawaiifi fork reference

> Status: Planned external contribution. No fork changes or upstream pull request are part of this AP Mapper documentation task.

## Repositories

- Upstream: [zleytus/kawaiifi](https://github.com/zleytus/kawaiifi)
- Rust crate: [kawaiifi on crates.io](https://crates.io/crates/kawaiifi)
- API documentation: [kawaiifi on docs.rs](https://docs.rs/kawaiifi/latest/kawaiifi/)
- Planned fork: [Kasys/kawaiifi](https://github.com/Kasys/kawaiifi)
- Planned branch: `feature/windows-frequency-offset`

The `kawaiifi` crate provides Wi-Fi scanning for Windows, Linux, and macOS. AP Mapper uses it to enumerate Wi-Fi interfaces and retrieve BSS scan results through a shared API.

## Why a fork may be useful

AP Mapper currently exposes scan frequency in kHz, but the common `Bss::frequency_mhz()` getter returns only whole MHz.

The platform implementations have different precision:

- **Linux:** The implementation already stores the nl80211 `FrequencyOffset` attribute separately and exposes it through a Linux-specific `frequency_offset_khz()` getter.
- **Windows:** Native Wifi provides `WLAN_BSS_ENTRY.ulChCenterFrequency` in kHz. The current implementation rounds this value to MHz before storing it, losing the sub-MHz remainder.
- **macOS:** The current CoreWLAN implementation derives MHz from the channel number and band. It does not currently provide a corresponding sub-MHz offset.

The goal is to preserve the native Windows frequency precision and expose a consistent `frequency_offset_khz()` API across supported platforms. On platforms without an offset, the getter can return `None`.

## Proposed Windows representation

The Windows native value is already in kHz. A straightforward representation is:

- `frequency_mhz = frequency_khz / 1_000`
- `frequency_offset_khz = frequency_khz % 1_000`

This preserves the original value when reconstructed as:

`frequency_mhz * 1_000 + frequency_offset_khz`

This is a proposed representation to verify against the crate's existing Linux offset semantics before implementation. In particular, confirm whether Linux's `Frequency` and `FrequencyOffset` attributes use the same base-plus-offset interpretation.

Avoid rounding the MHz value if the offset is intended to be an unsigned remainder.

## Relevant source locations

Inspect the current upstream source before changing it:

- [BSS common fields and MHz getter](https://github.com/zleytus/kawaiifi/blob/main/lib/src/bss/basic_service_set.rs)
- [Linux BSS parsing and frequency offset getter](https://github.com/zleytus/kawaiifi/blob/main/lib/src/bss/linux.rs)
- [Windows BSS parsing](https://github.com/zleytus/kawaiifi/blob/main/lib/src/bss/windows.rs)
- [macOS BSS parsing](https://github.com/zleytus/kawaiifi/blob/main/lib/src/bss/macos.rs)

The exact source layout may change. Check the current default branch and crate version before relying on these paths.

## Planned workflow

1. Fork the upstream repository to `Kasys/kawaiifi`.
2. Create `feature/windows-frequency-offset` from the current upstream default branch.
3. Confirm the Linux offset semantics and inspect the Windows native field's units.
4. Preserve the Windows frequency in MHz plus its kHz remainder.
5. Expose a cross-platform `frequency_offset_khz() -> Option<u32>` getter, returning `None` where the platform cannot provide an offset.
6. Add or update platform-specific tests and documentation.
7. Verify the supported targets and open a pull request against upstream.
8. Use the fork temporarily in AP Mapper while the upstream change is pending.

This is a plan, not a record of completed fork work or an opened pull request.

## Temporary AP Mapper dependency override

Keep the normal crates.io dependency declaration and add a temporary patch:

```toml
kawaiifi = "0.2.1"

[patch.crates-io]
kawaiifi = { git = "https://github.com/Kasys/kawaiifi", branch = "feature/windows-frequency-offset" }
```

For reproducible builds, consider pinning the patch to a specific Git revision once the fork implementation is ready.

After the upstream change is released and AP Mapper can use the crates.io version again, remove the patch and update the dependency as appropriate.

**Cargo.lock must be updated by the AP Mapper maintainer.** The AP Mapper development workflow prohibits automated or manual edits to that file by contributors working on the repository.

## AP Mapper integration

Once the fork exposes the getter on every target, AP Mapper can construct its kHz value consistently:

```rust
frequency: bss.frequency_mhz() * 1_000
    + bss.frequency_offset_khz().unwrap_or(0),
```

This assumes the getter represents a non-negative remainder added to the whole-MHz value. Confirm that contract in the fork before integrating it.
