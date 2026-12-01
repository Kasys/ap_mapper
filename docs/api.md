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
- Supplying a BSSID as part of AP creation or replacement, or through the dedicated assignment endpoint, explicitly assigns it to the target AP. If the BSSID already exists, the operation moves it from its previous AP and updates its metadata.
- Reject duplicate MAC addresses within a single request after normalization. Deleting an individual assignment unlinks the BSSID by default; the caller can explicitly request deletion of the BSSID record as well.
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

### Keeping feature branches up to date

`master` is the integration branch and the source of truth for shared changes. When a feature branch should include changes that have landed on `master`, merge `master` into the feature branch:

```sh
git fetch origin
git switch <feature-branch>
git merge origin/master
git push
```

Do not rebase the feature branch as the normal synchronization method. Pull requests are squash-merged, so any merge commit used to bring `master` into the feature branch remains on that feature branch; the squash merge adds the feature's final changes to `master` without carrying over the feature branch's merge history.

There is no need to merge `master` into a feature branch after every change on `master`. Do it when those changes affect the feature, and again before final review or merge if the branch needs to include the latest shared changes. Resolve conflicts on the feature branch and push the resulting merge commit. Do not merge feature branches directly into `master`; complete the pull request using the repository's squash-merge workflow.

### Automatic generation

The `Generate OpenAPI` workflow runs on pushes to branches other than `master` when Rust source files, Cargo manifests, or `build.rs` change. It can also be started manually.

To avoid redundant work during rapid development, it:

1. Waits 20 seconds for a quiet period.
2. Cancels an older run when a newer commit arrives on the same branch.
3. Checks out the latest branch state after the delay.
4. Regenerates `docs/openapi.json`.
5. Commits the generated file only when its contents changed.

Commits made with GitHub Actions' `GITHUB_TOKEN` do not automatically trigger another push or pull-request workflow. After committing an updated specification, the generation workflow therefore explicitly starts OpenAPI validation for the new branch head. It also starts the Tests workflow when `workflow_dispatch` is available on the default branch. The guard is needed because GitHub only allows manual dispatch of workflows that are present on the default branch. The generated OpenAPI file is documentation-only, but rerunning the tests gives the latest branch head a fresh test result.

### Pull request validation

The `Validate OpenAPI` workflow runs for pull requests targeting `master`. It waits for a 20-second quiet period, cancels older runs for the same pull request, and checks the latest pull-request merge ref. It regenerates the specification and fails if that changes `docs/openapi.json`. It can also be started manually through GitHub Actions.

The `Tests` workflow runs `cargo test --locked` for pull requests targeting `master`. It uses the same quiet-period debounce and cancellation behavior before checking out the latest pull-request state. It also supports manual dispatch so a generated-file commit can be tested even though the `GITHUB_TOKEN` push does not trigger a new pull-request run.

The expected feature-branch workflow is:

1. Create a feature branch from the latest `master`.
2. Implement and commit changes on that branch.
3. Merge `origin/master` into the feature branch when relevant changes land on `master`.
4. The generation workflow updates `openapi.json` after a short quiet period, if needed.
5. Open a pull request targeting `master`. OpenAPI validation and tests run for the pull request.
6. Review and squash-merge only after the required checks pass.

The `Protect master` repository ruleset requires the `Check generated OpenAPI specification` status check before merging. It also requires linear history and prevents force pushes and branch deletion. Repository settings allow squash and rebase merges, but not merge commits. GitHub automatically deletes the remote feature branch after a successful merge.

Do not use this document as a second API specification.
