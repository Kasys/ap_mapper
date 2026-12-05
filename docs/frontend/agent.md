# Frontend guidance

This document describes the frontend's current architectural direction, sources of truth, and frontend-specific development guidance. The project-wide entry point is [../agent.md](../agent.md).

## Current technology

The intended frontend uses:

- HTML
- CSS
- Vanilla JavaScript with ES modules
- SVG where appropriate

The goal is to use native browser capabilities rather than introduce a frontend framework.

## Frontend sources of truth

| Area | Source / guidance |
|---|---|
| Frontend architecture and working decisions | [architecture.md](architecture.md) |
| Backend HTTP contract consumed by the frontend | [backend OpenAPI specification](../backend/openapi.json) |
| Backend API domain behaviour | [backend API design](../backend/api.md) |
| REST and SSE integration responsibilities | [api.md](api.md) |
| Component and integration testing direction | [testing.md](testing.md) |
| Frontend logging and development conventions | [development.md](development.md) |
| JavaScript and Web Component documentation conventions | [documentation.md](documentation.md) |
| Backend scanner lifecycle and SSE event contract | [backend scan design](../backend/scan_design.md) |

The backend OpenAPI specification is authoritative for the HTTP contract. The backend scan design describes scanner lifecycle and event semantics. Frontend documents explain how the frontend consumes these contracts; they must not redefine them.

The current implementation determines what is actually implemented. These documents record decisions and working direction, not proof that a feature already exists.

## Frontend development principles

- Keep application logic modular and responsibilities explicit.
- Prefer browser-native capabilities and existing project conventions.
- Keep reusable presentation components independent of API fetching.
- Keep temporary scan observations separate from persistent AP and BSSID configuration.
- Keep component interfaces explicit: attributes, properties, methods, events, and slots each have a purpose.
- Keep source documentation useful and focused on public interfaces and non-obvious implementation decisions.
- Avoid introducing frameworks, dependencies, or infrastructure without a concrete need.
- Distinguish settled decisions from working preferences and open questions.

Follow [project-wide development workflow](../development-workflow.md) for branch, commit, push, and pull-request conventions.
