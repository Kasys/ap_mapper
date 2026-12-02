# Floor-plan endpoints implementation plan

## Scope

Implement the existing floor-plan upload, retrieval, and deletion endpoints, expose uploaded images through a static URL, and keep floor-plan files consistent with the database during normal request failures.

The work follows the agreed three-step workflow:

1. Clarify the HTTP and storage contracts.
2. Record the implementation plan.
3. Implement after the plan has been reviewed and approved. (Completed.)

This document records the agreed implementation plan. The user approved implementation on 2026-12-02; the implementation and verification status are tracked in `api_implementation.md`.

## Agreed contracts

### Storage

- Store image files on the server's filesystem under `/data/floorplans`.
- Generate a UUID for each stored filename.
- Derive and preserve the file extension from the uploaded image's `Content-Type`.
- Store only the public URL in `floors.floor_plan_url`, not the absolute filesystem path.
- Public URLs use the form `/floorplans/<uuid>.<extension>`.
- Uploading a new plan replaces the previous plan for that floor.

### Upload

- Accept image media types (`image/*`); reject non-image content types with HTTP 415.
- Determine the stored file extension from the request's `Content-Type`.
- Limit the request body to 100 MiB.
- The request body remains binary data; no multipart form is introduced.

The `Content-Type` header is supplied by the client and is not proof that the bytes actually contain a valid image. The initial implementation will use it to classify and name the upload, as agreed. It will not claim to validate image contents.

### Retrieval and static serving

- Keep `GET /api/floors/{id}/plan`; callers need only the floor ID.
- Return the image bytes with a matching image `Content-Type`.
- Also serve the same file directly from `/floorplans/<uuid>.<extension>`.
- A missing floor, missing floor-plan reference, or missing file returns 404 from the API retrieval endpoint.
- Static serving is mounted at the application root, outside the `/api` prefix.

### Deletion

- Deleting a floor plan with no database reference returns 404, as already documented.
- If the database contains a floor-plan reference but the referenced file is already missing, deletion still clears the reference and succeeds with 204.
- Deleting a floor also removes its associated floor-plan file.

## Filesystem and database consistency

SQLite transactions cannot make filesystem operations truly atomic. Use compensating filesystem operations so ordinary request failures roll back both sides as far as possible.

Use the standard-library `std::mem::DropGuard` for synchronous cleanup actions; no additional guard crate is needed. Set `rust-version = "1.100"` in `Cargo.toml` to declare the required minimum supported Rust version. Disarm guards only after the database transaction commits successfully.

### Upload or replacement

1. Begin a database transaction and load the floor's current plan reference. Return 404 if the floor does not exist.
2. Validate the media type and request size before persisting the upload.
3. Ensure `/data/floorplans` exists.
4. Generate a UUID filename and write the new file.
5. If an old file exists, rename it to a temporary/tombstone filename on the same filesystem.
6. Update `floors.floor_plan_url` to the new public URL.
7. Commit the database transaction.
8. After commit, disarm the new-file rollback guard and remove the staged old file.

If any operation before a successful commit fails, guards remove the newly written file and restore the old file to its original name. A missing old file is treated as an absent filesystem object; the database reference can still be replaced.

### Retrieval

1. Look up the floor and its `floor_plan_url`.
2. Return 404 if the floor or reference does not exist.
3. Resolve the stored URL to a filename under `/data/floorplans`; do not accept a client-supplied path.
4. Read the file and return its bytes with the media type inferred from its stored extension.
5. Return 404 if the referenced file is missing.

### Standalone deletion

1. Begin a database transaction and load the floor's plan reference.
2. Return 404 if the floor or plan reference does not exist.
3. If the referenced file exists, rename it to a temporary/tombstone filename and register a guard that restores it on failure. If it is already missing, continue.
4. Clear `floors.floor_plan_url`.
5. Commit the transaction.
6. After commit, disarm the restore guard and remove the staged file, if any.

### Floor deletion

Extend the existing floor deletion transaction rather than creating a separate deletion path:

1. Load the floor's plan reference within the existing transaction.
2. If the referenced file exists, stage it with a same-filesystem rename and register a rollback guard.
3. Keep the existing access-point/BSSID deletion behavior unchanged.
4. Delete the floor row and commit the transaction.
5. After commit, disarm the guard and remove the staged file.

If the referenced file is already missing, floor deletion continues normally. A failed database operation restores any staged file.

### Failure boundary

These compensating operations protect against ordinary handler and database errors while the process remains alive. They do not provide crash-safe atomicity across SQLite and the filesystem. A process or machine crash between filesystem changes and transaction completion can leave an orphaned or temporarily renamed file. Do not describe this design as a distributed transaction.

## Routing and configuration

- Add a static file service at `/floorplans`, backed by `/data/floorplans`.
- Use `tower-http`'s `ServeDir` with its filesystem-serving feature if it is not already available as a dependency.
- Mount the static service at the application root, not beneath `/api`.
- Ensure the test application uses the same application-level routing composition so static URLs can be tested.
- Keep the storage directory path in one shared location rather than duplicating string literals across handlers.
- Ensure upload creates the directory when necessary; startup may also prepare it if that fits the existing application setup.

## Error handling and OpenAPI

- Reuse `FloorNotFound` for a missing floor and `InternalServerError` for unexpected filesystem or database failures.
- Add a distinct `FloorPlanNotFound` 404 error for a missing plan reference/file where the endpoint contract distinguishes it from a missing floor.
- Add `PayloadTooLarge` for uploads exceeding the 100 MiB body limit so the 413 response uses the standard API error format.
- Add `UnsupportedMediaType` for uploads whose media type is not `image/*`.
- Keep success statuses at 204 for upload/delete and 200 for retrieval.
- Update the Utoipa declarations and regenerate `docs/openapi.json` so documented responses and actual handler behavior agree.
- Return the project's standard API error response for documented API errors; do not expose filesystem paths or OS error details to clients.

## Implementation sequence

1. **Shared storage and filesystem helpers**
   - Define the storage directory and URL/path conversion in one place.
   - Add UUID filename generation and safe path resolution based only on server-generated filenames stored in the database.
   - Add MIME parsing/extension handling and response content-type inference.
   - Add the cleanup/restore guard mechanism using `std::mem::DropGuard`.
2. **Upload and replacement**
   - Enforce the body-size limit and image media-type contract.
   - Implement new uploads and replacement with staged old-file cleanup.
3. **Retrieval**
   - Implement the API endpoint with correct content type and 404 behavior.
4. **Standalone deletion**
   - Clear the database reference and remove the file with rollback compensation.
5. **Static file serving**
   - Mount `/floorplans` at the application root.
6. **Floor deletion integration**
   - Stage and remove the associated file while preserving the existing AP/BSSID transaction behavior.
7. **Documentation and verification**
   - Update endpoint Rustdoc, Utoipa declarations, generated OpenAPI, implementation roadmap, and test coverage documentation.
   - Run formatting, compilation, and the complete test suite.

## Test plan

Add focused integration coverage for the observable contract:

### Upload

- Upload a supported image and verify 204, stored bytes, generated UUID filename with the expected extension, and the database URL.
- Replace an existing plan and verify the new URL and bytes are served while the old file is removed after commit.
- Reject a non-image media type with 415 and verify no database or filesystem change.
- Reject a request exceeding 100 MiB and verify no partial upload or database change.
- Return 404 for a nonexistent floor.
- Exercise failure/rollback paths where the test infrastructure can reliably induce filesystem or database failures.

### Retrieval

- Return the stored bytes and the matching image content type for an existing plan.
- Return 404 for a missing floor, a floor without a plan, and a referenced file that is missing.
- Verify that the static URL serves the same bytes and content type.

### Standalone deletion

- Delete an existing plan, return 204, clear the database reference, and remove the file.
- Return 404 when the floor or plan reference does not exist.
- When the database reference exists but the file is missing, return 204 and clear the reference.
- Verify rollback restores a staged file if the database operation fails, where reliably testable.

### Floor deletion

- Extend floor-deletion coverage to verify that an associated plan file is removed.
- Verify floor deletion still succeeds when the referenced file is already missing.
- Preserve all existing tests for AP unlinking/deletion and BSSID behavior.

Update `docs/tests.md` to describe the resulting coverage and any new binary-request or filesystem test helpers. In the implementation report, list added, changed, and deleted tests individually with a one-sentence reason, as required by the development workflow.

## Expected files to review or update

Implementation may affect (the final set depends on the inspected code during implementation):

- `Cargo.toml` and `Cargo.lock` for any required dependencies.
- `src/api/floors/plan/*.rs` for the three handlers.
- `src/api/floors/delete.rs` for floor-plan cleanup during floor deletion.
- `src/api/floors/mod.rs` and application router composition for static serving.
- Shared storage/helper code under `src/`.
- `tests/common/mod.rs` for binary requests and test filesystem setup/cleanup.
- `tests/api/floors.rs` and/or a dedicated floor-plan integration test module.
- `docs/openapi.json`, `docs/api_implementation.md`, and `docs/tests.md`.

## Implementation outcome

Implementation is complete in the feature branch. The current source code and generated `openapi.json` are authoritative for the delivered behavior; see `api_implementation.md` and `tests.md` for status and coverage.
