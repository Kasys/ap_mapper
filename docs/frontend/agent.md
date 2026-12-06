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
| Web Awesome design foundation, self-hosting, theming, and required AI skill references | [web-awesome.md](web-awesome.md) |
| Backend HTTP contract consumed by the frontend | [backend OpenAPI specification](../backend/openapi.json) |
| Backend API domain behaviour | [backend API design](../backend/api.md) |
| REST and SSE integration responsibilities | [api.md](api.md) |
| Component and integration testing direction | [testing.md](testing.md) |
| Frontend logging and development conventions | [development.md](development.md) |
| JavaScript and Web Component documentation conventions | [documentation.md](documentation.md) |
| Backend scanner lifecycle and SSE event contract | [backend scan design](../backend/scan_design.md) |

The backend OpenAPI specification is authoritative for the HTTP contract. The backend scan design describes scanner lifecycle and event semantics. Frontend documents explain how the frontend consumes these contracts; they must not redefine them.

The current implementation determines what is actually implemented. These documents record decisions and working direction, not proof that a feature already exists.

## Web Awesome documentation requirements

Web Awesome is the current frontend design foundation. Before building or
styling UI, read the local
`frontend/vendor/webawesome/dist-cdn/skills/webawesome-design/SKILL.md`
and its relevant design references. Before using a Web Awesome component,
also read
`frontend/vendor/webawesome/dist-cdn/skills/webawesome/SKILL.md`
and the component's reference under
`frontend/vendor/webawesome/dist-cdn/skills/webawesome/references/components/`.

Use the Default theme and Default palette. Prefer Web Awesome components,
layout utilities, and semantic tokens over custom styling. The detailed
integration and Shadow DOM follow-up notes are in
[web-awesome.md](web-awesome.md).

## Frontend development principles

- Keep application logic modular and responsibilities explicit.
- Prefer browser-native capabilities and existing project conventions.
- Start with cohesive components that own the behaviour and data retrieval needed for their feature; extract responsibilities only when a concrete reuse or separation need emerges.
- Avoid global application state by default; keep state with the component or feature that owns it.
- Keep temporary scan observations separate from persistent AP and BSSID configuration.
- Keep component interfaces explicit: attributes, properties, methods, events, and slots each have a purpose.
- Keep source documentation useful and focused on public interfaces and non-obvious implementation decisions.
- Avoid introducing frameworks, dependencies, or infrastructure without a concrete need.
- Distinguish settled decisions from working preferences and open questions.

Follow [project-wide development workflow](../development-workflow.md) for branch, commit, push, and pull-request conventions.
