# Frontend documentation

This document defines how JavaScript source code should be documented. It complements the project-wide guidance in [../agent.md](../agent.md) and the frontend architecture in [architecture.md](architecture.md).

JavaScript documentation should support understanding and using code without repeating what the implementation already makes obvious. Use JSDoc comments where they add useful information, especially at public interfaces.

## Public interfaces

Document functions, classes, and components that are intended to be used by other modules or by application code.

For public functions and methods, describe:

- What the operation does and any relevant behaviour or side effects.
- Parameters, including their types and meaningful constraints.
- The return value, including asynchronous results.
- Errors or exceptional conditions callers may need to handle.
- Important preconditions or lifecycle requirements.

Use the relevant JSDoc tags, such as:

- `@param` for parameters.
- `@returns` for return values.
- `@throws` when callers need to know about an exception.
- `@example` when a short example makes the interface easier to use.
- `@deprecated` when an interface should no longer be used.

Example:

```javascript
/**
 * Loads the access point with the given identifier.
 *
 * @param {number} id - Identifier of the access point.
 * @returns {Promise<AccessPoint>} The loaded access point.
 * @throws {ApiError} If the request fails or the access point does not exist.
 */
export async function getAccessPoint(id) {
    // ...
}
```

The example illustrates the documentation style; use the actual types and error behaviour of the implementation.

### Web Component interfaces

Treat a Web Component's externally visible interface as public API. Document meaningful:

- Attributes and their accepted values and defaults.
- Properties, including the shape of complex values.
- Public methods and their effects.
- Custom events, including when they are dispatched and the structure of their `detail` payload.
- Slots and the content expected in them.

Keep the interface documentation close to the component implementation. Use JSDoc comments for JavaScript APIs and concise comments near the relevant declarations for HTML-facing details where appropriate.

Example:

```javascript
/**
 * Displays a configured BSSID.
 *
 * @fires bssid-select - Dispatched when the user selects this BSSID.
 */
class BssidEntry extends HTMLElement {
    // ...
}
```

For custom events, document the event name and payload explicitly. Do not assume consumers can infer the event contract from the dispatch call alone.

## Private implementation details

Private functions and methods do not need JSDoc comments by default.

Their names, parameters, and implementation should normally make their purpose clear. Add an ordinary explanatory comment when it helps explain:

- Why a non-obvious approach is necessary.
- An invariant or constraint that must be preserved.
- A browser behaviour or workaround that is not apparent from the code.
- A subtle interaction between asynchronous operations or component lifecycle stages.

Prefer explaining *why* something is done over restating *what* the next line does. Avoid comments that merely translate the code into prose or become stale when the implementation changes.

If a private helper has complex behaviour that is difficult to understand, simplify or split it where practical instead of relying on extensive documentation.

## Types in JSDoc

Use JSDoc type annotations where they improve editor support and make public contracts clearer. This is particularly useful in plain JavaScript for function parameters, return values, object shapes, and shared data structures.

Do not duplicate type information unnecessarily. When a type is already defined in a shared place, reference it rather than repeatedly describing its fields.

The exact approach to shared frontend types and API response types should follow the frontend architecture and API contract decisions as those are worked out. The backend's [OpenAPI contract](../backend/openapi.json) remains the reference for HTTP request and response schemas.

## Documentation maintenance

- Update public API documentation whenever its behaviour or contract changes.
- Keep comments close to the code they describe.
- Remove or revise comments that no longer match the implementation.
- Do not document speculative interfaces as if they already exist.
- Do not add comments solely to increase documentation coverage.

There is no requirement to generate a separate JSDoc website at this stage. Revisit generated API documentation if the frontend develops a sufficiently large public module or component API to justify it.
