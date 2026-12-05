# AP Mapper

This is the central entry point for project-wide guidance. The repository is the source of truth for AP Mapper's architecture, conventions, implementation, and collaboration workflow. Start here, then consult the documentation for the area being changed.

## Project premise

AP Mapper is a WLAN Access Point Survey and Mapping Application. It combines wireless-network discovery with a visual mapping interface. Users can identify individual access points, assign names and descriptions, and position them on floor plans or other background images.

The project distinguishes between:

- **Access points (APs):** Physical wireless devices managed by the application.
- **BSSIDs:** Individual wireless interfaces belonging to access points.
- **Floors:** Locations on which access points can be positioned.
- **Floor plans:** Images associated with floors and used as the background for the mapping interface.
- **Scan results:** Temporary observations of wireless networks discovered during scans.

Keep temporary scan observations separate from persistent network-map configuration. A discovery operation must not silently create or modify persistent AP or BSSID records.

## Technology

- **Backend:** Rust application and HTTP API. See [backend guidance](backend/agent.md) for the current stack, persistence model, and backend sources of truth.
- **Frontend:** HTML, CSS, vanilla JavaScript, and SVG. See [frontend guidance](frontend/agent.md) for frontend-specific sources of truth and [frontend architecture](frontend/architecture.md) for the current design direction.

Do not infer that a planned feature is already implemented. Inspect the current source and the relevant contract before relying on behavior.

## Documentation map

| Area | Source / guidance |
|---|---|
| Backend architecture, technology, persistence, and backend sources of truth | [backend/agent.md](backend/agent.md) |
| API contract: paths, methods, parameters, schemas, statuses, documented errors | [backend/openapi.json](backend/openapi.json) |
| API domain concepts and design principles | [backend/api.md](backend/api.md) |
| API implementation progress | [backend/api_implementation.md](backend/api_implementation.md) |
| API handler and shared type reference | [backend/api_types.md](backend/api_types.md) |
| Endpoint implementation guidance | [backend/Implement-an-Axum-API-Endpoint.md](backend/Implement-an-Axum-API-Endpoint.md) |
| Rust documentation conventions | [backend/documentation.md](backend/documentation.md) |
| Backend integration testing infrastructure and coverage | [backend/tests.md](backend/tests.md) |
| Backend logging | [backend/logging.md](backend/logging.md) |
| Wi-Fi scanning design | [backend/scan_design.md](backend/scan_design.md) |
| Frontend architecture, modules, components, and styling | [frontend/architecture.md](frontend/architecture.md) |
| Frontend API and scan integration | [frontend/api.md](frontend/api.md) |
| Frontend component and integration testing | [frontend/testing.md](frontend/testing.md) |
| Frontend development conventions, including logging | [frontend/development.md](frontend/development.md) |
| JavaScript and Web Component documentation conventions | [frontend/documentation.md](frontend/documentation.md) |
| General branch, commit, push, and pull-request workflow | [development-workflow.md](development-workflow.md) |
| Backend build, database, Cargo, and OpenAPI workflow details | [backend/development.md](backend/development.md) |

## General development principles

- Inspect the current implementation before proposing or making changes.
- Follow the established project structure and conventions for the relevant area.
- Prefer small, focused changes over unnecessary refactoring.
- Avoid duplicating existing functionality.
- Keep implementation, contracts, tests, and relevant documentation consistent.
- Do not silently introduce behavior that changes an established contract.
- Do not invent missing requirements. Ask when an important design decision is unclear.
- Distinguish verified facts from assumptions and report checks accurately.

Follow [development-workflow.md](development-workflow.md) for repository collaboration and Git operations.
