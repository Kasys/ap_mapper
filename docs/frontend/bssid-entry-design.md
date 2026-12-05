# BSSID entry design

This document defines the agreed visual design for the reusable BSSID entry component. It is the design reference for its implementation.

The component supports three presentation views: `full`, `summary`, and `tag`. All views represent the same BSSID data:

- **MAC address** — colon-separated six-octet address.
- **SSID** — network name.
- **Band** — wireless band, for example `2.4 GHz` or `5 GHz`.
- **Frequency** — operating frequency in MHz, for example `2412 MHz`.

## Full view

The full view displays all four properties.

- MAC address and SSID are presented as two labeled properties.
- When the component has enough horizontal space, MAC address and SSID sit side by side.
- When horizontal space is insufficient, the two properties stack vertically.
- Band and frequency are displayed as badges in a vertical stack on the right.
- Each property can be copied independently:
  - MAC address has a copy button beside its value.
  - SSID has a copy button beside its value.
  - Each badge has a copy button positioned at the end of the badge.

The layout responds to the component's available width, not the viewport width. The badges remain grouped on the right; the MAC and SSID arrangement adapts to the remaining space.

## Summary view

The summary view is a compact, single-line representation containing:

- MAC address.
- SSID.
- Band badge.
- Frequency badge.

Only the MAC address has a copy button. The summary is intended for compact list entries where the full property layout would take too much space.

## Tag view

The tag view displays only the MAC address. It has no additional properties or copy controls.

## Shared presentation behaviour

- An empty SSID must not result in an unexplained blank value. Display it as **Hidden network**.
- Keep the MAC address visually distinct and easy to scan.
- Copy controls must be real buttons with accessible names that identify the value being copied.
- Copy icons inside badges are positioned after the badge text and must remain independently interactive; clicking the badge text itself should not trigger copying.
- The component only presents the supplied BSSID data. It does not retrieve BSSID data itself.

## Illustrative examples

The examples use representative values and describe layout, not final colors, spacing, typography, or exact dimensions.

### Full

```text
┌──────────────────────────────────────────────────────────────┐
│ MAC address                 SSID                  ┌─────────┐ │
│ 02:00:00:00:00:01  [copy]    AP Mapper Lab [copy]  │ 2.4 GHz │ │
│                                                    │  2412 MHz│ │
│                                                    └─────────┘ │
└──────────────────────────────────────────────────────────────┘
```

At narrower component widths, the MAC and SSID properties stack while the badges remain grouped to the right as space permits.

### Summary

```text
02:00:00:00:00:01 [copy]  AP Mapper Lab  [2.4 GHz] [2412 MHz]
```

### Tag

```text
02:00:00:00:00:01
```
