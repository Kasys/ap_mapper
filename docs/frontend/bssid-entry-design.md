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

The frequency is expressed in MHz. Consumers normalize backend data before assigning the property. Live scan observations include a `band` field alongside `bssid` and frequency in kHz. The scan consumer maps `bssid` to `mac`, passes through the backend-provided band, and converts frequency to MHz.

The `view` attribute accepts `full`, `summary`, or `tag`. When the attribute is absent, the component uses the `full` view without adding an attribute to the element. Setting `view="full"` explicitly has the same presentation. Invalid non-empty values are normalized to `full`; removing the attribute restores the implicit default. The boolean `stale` attribute and property control the stale presentation independently of the selected view.

## Shared structure

Every view uses the same Web Awesome card and the same set of field elements. The component does not create separate view containers or move elements when the view changes.

The static markup uses a semantic description list (`dl`). Each property is represented by a `dt` term and `dd` description; related term/description pairs are grouped where needed for layout. Web Awesome layout utilities are used on the nested property groups. The description list itself uses component-local grid rules for each view. The component uses stable internal hooks:
- `data-role` identifies structural property groups.
- `data-field` identifies dynamic value elements.

These hooks are implementation details, not public configuration.

The `view` attribute is the single source of presentation state:
- CSS selects the layout and visibility of fields and copy buttons based on the host's `view` attribute. The absence of the attribute is styled as the full view.
- JavaScript updates field values and copy-button values and disabled states. The copy buttons are selected directly by their Web Awesome element type.
- JavaScript does not construct or move elements, manage field visibility, or configure the card appearance; the card's default outlined appearance is used in every view.
- Changing the view updates the presentation through CSS without reconstructing the component's DOM.

Copy-button visibility is fixed by the selected view: all four properties in `full`, only MAC in `summary`, and none in `tag`. There is no separate public option to customize individual copy buttons; add one only if a concrete consumer requirement emerges.

All views use the outlined card appearance. Summary sets the card's documented `--spacing` custom property to zero to keep its contents compact.

## Full view

The full view displays all four properties.

- MAC address and SSID are presented as two labeled properties.
- When the component has enough horizontal space, MAC address and SSID sit side by side, with the badges stacked vertically to their right.
- When horizontal space is insufficient, the properties stack vertically and the badges move below them in a horizontal, wrapping row.
- Band and frequency are displayed as Web Awesome badges.
- Each property can be copied independently using a Web Awesome copy button:
  - MAC address has a copy button beside its value.
  - SSID has a copy button beside its value.
  - Each badge has a copy button at the end of the badge.

Nested property groups use Web Awesome layout utilities for common spacing and alignment. The description list uses component-local grid rules and Web Awesome spacing tokens; its browser-default margin is reset. A small amount of component-local CSS also defines view-specific visibility and the container-width breakpoint.

## Summary view

The summary view is a compact representation containing:

- MAC address.
- SSID.
- Band badge.
- Frequency badge.

All four values share a single horizontal row: SSID, MAC address, band, and frequency. The summary card retains its outline and keeps a small horizontal inset while removing vertical body padding; its fields have no labels. The SSID takes the flexible space while the MAC and badges remain compact. Only the MAC address has a copy button.

## Tag view

The tag view displays only the MAC address inside the card. It has no additional properties or copy controls. The component host and card both shrink to the MAC address content width instead of occupying the full available row.

## Stale presentation

The boolean `stale` attribute is reflected by the JavaScript `stale` property. Setting it mutes the entry content and starts a translucent red overlay that fills the card's inner surface from left to right over ten seconds, matching the scan list's stale-retention period. The overlay is inset by Web Awesome's panel border width and uses the card's inner corner radius. Its full-size surface is revealed with an animated rounded `clip-path`, keeping the moving edge rounded instead of scaling the corner radius with the fill. Removing the attribute immediately clears and resets the overlay so a later stale period starts from empty. Reduced-motion preferences disable the transition.

The scan list owns the stale timing. When an observation is no longer present in a scan snapshot, it sets `entry.stale = true`; when the BSSID is seen again, it immediately clears the property. The entry owns only the visual presentation. No additional stale-status badge is displayed.

## Shared presentation behaviour

- An empty or missing SSID is displayed as **Hidden SSID**.
- Missing band or frequency values are shown as **Unknown band** or **Unknown frequency**.
- Keep the MAC address visually distinct and easy to scan.
- Copy controls use Web Awesome's built-in clipboard handling and success/error feedback. The feedback duration is two seconds.
- Copy controls are disabled when the corresponding source value is unavailable.
- Copy controls have accessible labels that identify the value being copied.
- The component only presents the supplied BSSID data. It does not retrieve BSSID data itself.
