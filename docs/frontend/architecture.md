# Frontend architecture

This document records the frontend's architectural direction and the decisions made so far. It distinguishes settled decisions from implementation details that should emerge as the frontend takes shape.

The frontend uses browser-native technologies rather than a UI framework. Project-wide frontend guidance and document ownership are described in [agent.md](agent.md).

## Technology

The intended frontend technology is:

- HTML for document structure and native controls.
- CSS for layout and styling.
- Vanilla JavaScript with ES modules for application logic.
- SVG for scalable graphics and map-related visuals where appropriate.

The goal is to use native browser capabilities for modularity, reuse, encapsulation, and testing without introducing a frontend framework.

### Browser support

Assume users run an up-to-date browser with current support for the web platform features AP Mapper uses. Do not add compatibility work for outdated browsers pre-emptively.

When considering a feature whose support is uneven across current browsers, evaluate that specific feature and its practical impact before adopting it. Browser compatibility is handled case by case rather than through a broad legacy-browser support policy.

## Hosting

The Axum application serves the contents of `frontend/` as its website, with
`frontend/index.html` as the root document. The static website has its own
router in `src/frontend.rs`; `src/app.rs` composes it with the API router,
floor-plan file service, and Swagger UI. All endpoints share the same origin
and HTTP listener:

- `/` serves the frontend.
- `/api` serves the REST and SSE API.
- `/floorplans` serves uploaded floor-plan images.
- The Swagger UI and OpenAPI document remain available at their existing paths.

There is no separate frontend server, listener, or production port. The backend
process must run with the repository's `frontend/` directory available at the
configured relative path. During development, use the backend server to inspect
the frontend over HTTP rather than opening `index.html` with `file://`.

## Modularity

Organize the frontend into modules and meaningful UI components. A modular structure should make the application easier to reason about, allow parts to be developed and tested in isolation, and reduce unintended interactions.

JavaScript ES modules and Web Components solve related but different problems:

- **ES modules** organize JavaScript code and define module boundaries.
- **Web Components** provide reusable custom HTML elements with their own lifecycle and, optionally, encapsulated DOM and styles.

