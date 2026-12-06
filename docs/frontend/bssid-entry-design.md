# BSSID entry design

This document defines the agreed visual design and public data contract for the reusable BSSID entry component.

The component supports three presentation views: `full`, `summary`, and `tag`. All views receive normalized BSSID data through the JavaScript `bssid` property:

```javascript
{
    mac: "02:00:00:00:00:01",
    ssid: "AP Mapper Lab",
    band: "2.4 GHz",
    frequency: 2412
}
```

The frequency is expressed in MHz. Consumers normalize backend data before assigning the property. For now, live scan observations provide `bssid` and frequency in kHz but no band; the consumer maps `bssid` to `mac`, converts frequency to MHz, and derives the band. When the live scan contract later includes band, the consumer can pass it through.

The `view` attribute accepts `full`, `summary`, or `tag`. It defaults to `full`; invalid values also fall back to `full`.

## Full view

The full view displays all four properties.

- MAC address and SSID are presented as two labeled properties.
- When the component has enough horizontal space, MAC address and SSID sit side by side.
- When horizontal space is insufficient, the two properties stack vertically.
- Band and frequency are displayed as Web Awesome badges in a vertical stack on the right.
- Each property can be copied independently using a Web Awesome copy button:
  - MAC address has a copy button beside its value.
  - SSID has a copy button beside its value.
  - Each badge has a copy button at the end of the badge.

The outer container is a Web Awesome card. Its appearance and the badge and copy-button feedback are provided by Web Awesome rather than recreated with custom CSS.

The layout responds to the component's available width, not the viewport
width. Web Awesome's layout utilities arrange the properties and badges:
the property grid adapts to its available width, while the badge group moves
below the properties when the available space is insufficient. The component
loads Web Awesome's focused utility stylesheet inside its Shadow DOM.

The component has no custom CSS. Each BSSID property, badge, and copy control
exists only once in the Shadow DOM. When the `view` changes, the component
moves those shared elements into the active view's layout and updates which
labels and copy controls are visible.

The three view containers are plain wrapper elements. The native `hidden`
attribute is applied to those wrappers rather than to elements whose display
is set by Web Awesome, so the browser's built-in hiding behavior works without
a CSS override.

## Summary view

The summary view is a compact representation containing:

- MAC address.
- SSID.
- Band badge.
- Frequency badge.

Only the MAC address has a copy button. The summary wraps its items onto additional lines when its contents do not fit; it does not introduce a horizontal scrollbar.

## Tag view

The tag view displays only the MAC address. It has no additional properties or copy controls.

## Shared presentation behaviour

- An empty or missing SSID is displayed as **Hidden SSID**.
- Missing band or frequency values are shown as **Unknown band** or **Unknown frequency**.
- Keep the MAC address visually distinct and easy to scan.
- Copy controls use Web Awesome's built-in clipboard handling and success/error feedback. The feedback duration is two seconds.
- Copy controls are disabled when the corresponding source value is unavailable.
- Copy controls have accessible labels that identify the value being copied.
- The component only presents the supplied BSSID data. It does not retrieve BSSID data itself.

## Illustrative examples

The examples use representative values and describe layout, not final colors, spacing, typography, or exact dimensions.

### Full

```text
┌──────────────────────────────────────────────────────────────┐
│ MAC address                 SSID                  ┌─────────┐ │
│ 02:00:00:00:00:01  [copy]    AP Mapper Lab [copy]  │ 2.4 GHz │ │
│                                                    │  2412 MHz│ │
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
