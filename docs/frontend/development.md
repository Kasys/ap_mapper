# Frontend development

This document defines frontend development conventions that apply across the application. The project-wide guidance is in [../agent.md](../agent.md), and the frontend's architectural decisions are collected in [architecture.md](architecture.md).

## Logging

Start with the browser's native logging facilities. The browser DevTools already provide console output, stack traces, breakpoints, and network inspection. The frontend does not need a logging framework or custom logging abstraction at this stage.

Use the console deliberately:

- `console.debug()` for temporary, detailed diagnostics during development.
- `console.info()` only for noteworthy lifecycle information that is useful to developers.
- `console.warn()` for unexpected but recoverable situations.
- `console.error()` for unexpected failures that need diagnostic attention.

These levels are guidance, not a requirement to log every event. Avoid logging routine control flow, successful API requests, every render, or high-frequency scan updates. Remove temporary debugging output before committing changes.

### Errors and user feedback

Logging and user feedback serve different purposes:

- Show users a concise, actionable message when an error affects their task.
- Keep technical details, such as stack traces, in developer diagnostics.
- Do not rely on a console message as a substitute for handling an error.
- Do not catch and silently discard unexpected errors.
- Avoid logging the same failure repeatedly at multiple layers. Prefer logging at a boundary where the failure can be meaningfully diagnosed.

Expected failures should be handled according to the operation's requirements. They do not automatically need to be logged as errors if the application handles them normally and provides appropriate feedback.

### Sensitive data

Do not log credentials, authentication tokens, secrets, or complete request/response payloads by default. Avoid logging user-entered values and wireless network observations such as SSIDs and BSSIDs unless there is a specific, justified debugging need and the data is appropriately protected.

### Future production reporting

Centralized error reporting, telemetry, and a dedicated logging abstraction are deliberately out of scope for the initial frontend. Revisit them only when deployment and operational requirements make their value clear.
