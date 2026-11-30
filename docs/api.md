# API design

This document records API design principles and domain behavior. It does not define the current HTTP contract.

**The authoritative API contract is [`openapi.json`](openapi.json).** It defines the current paths, methods, parameters, request and response schemas, status codes, and documented errors. Do not copy endpoint inventories or schema definitions into this document. If this document and the OpenAPI specification disagree about the API contract, follow the OpenAPI specification.

For implementation progress, see [`api_implementation.md`](api_implementation.md).

## Domain model

AP Mapper manages persistent network-map configuration and, separately, temporary observations from wireless scans.

### Persistent resources

- **Floor:** A physical location on which access points can be positioned. A floor may have an associated floor-plan image.
- **Access point (AP):** A physical wireless device. An AP may be assigned to a floor and may have a position on that floor.
- **BSSID:** A wireless interface identified by its MAC address. A BSSID stores configured metadata such as its SSID, band, and frequency. It may be assigned to an AP.
- **Floor plan:** Binary image data associated with a floor. It is a separate resource, not part of the ordinary floor JSON representation.

### Temporary observations

A scan result describes a BSSID observed during a scan. It is not automatically a configured BSSID.

Keep discovery separate from persistent configuration:

1. A scan discovers wireless interfaces.
2. The frontend presents the observations.
3. The user decides which observations belong in the managed network map.
4. Only an explicit user action creates or changes persistent BSSID configuration and assignments.

The current OpenAPI specification does not define scan endpoints. Do not assume that scanning is already part of the API.

## Resource and relationship principles

- Treat an AP as a physical device and a floor as its location. Removing a floor should not remove its APs; their floor assignments should become empty. The database schema supports this with `ON DELETE SET NULL`.
- Treat a BSSID as an independently stored wireless interface. Removing an AP should normally unlink its BSSIDs rather than delete them. The AP deletion operation exposes an explicit option for deleting associated BSSID records instead.
- A BSSID must not be assigned to multiple APs at the same time.
- Keep BSSID assignment operations explicit. They are relationship operations and have their own validation and failure cases.
- Keep floor-plan binary data separate from floor metadata. Ordinary floor responses should expose metadata or a URL, not embed image bytes.

## Representation principles

Use compact representations for collections and relationship summaries, and complete representations when retrieving an individual resource. The exact fields and nesting are defined by the schemas in `openapi.json`.

Avoid adding nested data when the caller does not need it. In particular, a floor representation can include compact AP information needed to display the floor, while an AP representation can include its associated BSSIDs.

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

### Pull request validation

The OpenAPI GitHub Actions workflow runs for pull requests targeting `master`. It regenerates the specification and fails if that changes `docs/openapi.json`.

The expected feature-branch workflow is:

1. Create a feature branch from the latest `master`.
2. Implement and commit the API changes on that branch. Pushes to the feature branch do not trigger this workflow.
3. Open a pull request targeting `master`. This triggers OpenAPI validation.
4. If more commits are pushed to the pull request, GitHub runs validation again. An in-progress run for the same pull request is cancelled when a newer run starts.
5. Review and merge only after the required validation check passes.

Configure the OpenAPI check as a required status check in the `master` branch protection rules so that changes cannot be merged without successful validation.

Do not use this document as a second API specification.
