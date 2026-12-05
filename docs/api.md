# API design

This document records API design principles and domain behavior. It does not define the current HTTP contract.

**The authoritative API contract is [`openapi.json`](openapi.json).** It defines the current paths, methods, parameters, request and response schemas, status codes, and documented errors. Do not copy endpoint inventories or schema definitions into this document. If this document and the OpenAPI specification disagree about the API contract, follow the OpenAPI specification.

For implementation progress, see [`api_implementation.md`](api_implementation.md).

## Domain model

AP Mapper manages persistent network-map configuration and, separately, temporary observations from wireless scans.

### Persistent resources

- **Floor:** A physical location on which access points can be positioned. A floor may have an associated floor-plan image.
- **Access point (AP):** A physical wireless device. An AP may be assigned to a floor and may have a position on that floor.
- **BSSID:** A wireless interface identified by its MAC address. MAC identity is case-insensitive in the database, so differences in letter casing do not create distinct BSSIDs. A BSSID stores configured metadata such as its SSID, band, and frequency. It may be assigned to an AP.
- **Floor plan:** Binary image data associated with a floor. It is a separate resource, not part of the ordinary floor JSON representation.

### Temporary observations

A scan result describes a BSSID observed during a scan. It is not automatically a configured BSSID.

Keep discovery separate from persistent configuration:

1. A scan discovers BSSIDs through the selected local Wi-Fi adapter.
2. The frontend presents the observations.
3. The user decides which observations belong in the managed network map.
4. Only an explicit user action creates or changes persistent BSSID configuration and assignments.

The `GET /api/scan` endpoint exposes live observations through Server-Sent Events. It does not persist observations or change configured APs and BSSIDs.

## Resource and relationship principles

- Treat an AP as a physical device and a floor as its location. Removing a floor preserves and unlinks its APs by default; the floor deletion endpoint offers an explicit option to delete those APs. If APs are deleted, their BSSIDs are preserved and unlinked by default, with a second explicit option to delete them as well. The database schema supports the default unlinking behavior with `ON DELETE SET NULL`.
- Treat a BSSID as an independently stored wireless interface. Removing an AP should normally unlink its BSSIDs rather than delete them. The AP deletion operation exposes an explicit option for deleting associated BSSID records instead.
- A BSSID must not be assigned to multiple APs at the same time.
- Supplying a BSSID as part of AP creation or replacement, or through the dedicated assignment endpoint, explicitly assigns it to the target AP. If the BSSID already exists, the operation moves it from its previous AP and updates its metadata.
- Reject duplicate MAC addresses within a single request after normalization. Deleting an individual assignment unlinks the BSSID by default; the caller can explicitly request deletion of the BSSID record as well.
- Keep floor-plan binary data separate from floor metadata. Ordinary floor responses should expose metadata or a URL, not embed image bytes.

## Representation principles

Use compact representations for collections and relationship summaries, and complete representations when retrieving an individual resource. The exact fields and nesting are defined by the schemas in `openapi.json`.

Avoid adding nested data when the caller does not need it. In particular, a floor representation can include compact AP information needed to display the floor, while an AP representation can include its associated BSSIDs.

## Floor-plan coordinates

Access-point positions use coordinates normalized to the floor-plan image dimensions. The origin `(0, 0)` is the top-left corner; `(1, 1)` is the bottom-right corner. The x-axis increases to the right and the y-axis increases downward.

Coordinates outside the `[0, 1]` range are explicitly allowed. Negative values place an access point beyond the top or left edge, while values greater than `1` place it beyond the bottom or right edge. The API stores and returns these values without clamping them, allowing access points to be positioned slightly outside the floor-plan image.

## Partial updates

PATCH requests must distinguish three states for nullable fields:

1. The field is omitted: leave the stored value unchanged.
2. The field is present with `null`: clear the stored value.
3. The field contains a value: replace the stored value.

Use the established `serde_with::rust::double_option` approach where appropriate. The request schema and behavior must remain consistent with `openapi.json`.

## Keeping the contract consistent

When changing API behavior:

1. Update the handler implementation and its Utoipa documentation.
2. Regenerate or update `openapi.json`.
3. Update integration tests to cover the observable behavior.
4. Update this document only when a domain principle or intended resource behavior changes.

Regenerate the OpenAPI specification locally with:

```sh
cargo run --bin export_openapi
```
