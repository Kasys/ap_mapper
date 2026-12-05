# Frontend testing

This document records the initial frontend testing direction. The test runner, browser automation framework, and exact tooling have not yet been selected.

## Component tests

A major motivation for using modular components and Web Components is to make them testable without booting the entire application.

A component should expose a defined interface that can be exercised independently. Relevant checks include:

- Instantiate the custom element.
- Set attributes and properties.
- Verify rendered output for supported configurations.
- Change observed attributes and verify that the component updates.
- Supply slotted content and verify composition behaviour.
- Trigger interactions and verify emitted events.
- Test defaults and invalid configuration.

Tests should focus on observable behaviour and public interfaces rather than private implementation details. Tests may deliberately access `element.shadowRoot` when inspecting internal rendering or verifying implementation-specific behaviour. Keep that access in test code; it must not become a production integration mechanism.

## Integration tests

Feature and application integration tests should verify that components work together and that data flows correctly across component boundaries. This includes component-owned API or SSE behaviour and coordination by a higher-level component when multiple children need shared state or data.

Examples include:

- Loading a resource and displaying it in the appropriate view.
- Performing a user action and sending the expected API request.
- Handling API failures and presenting appropriate feedback.
- Opening and closing the scan subscription with the scan view lifecycle.
- Processing complete scan snapshots and updating the visible results.

## Tooling

No frontend testing dependencies or runner are selected yet. Choose tooling when the first frontend implementation is ready, taking into account the required browser APIs, Web Components, Shadow DOM, and whether tests need a real browser environment.

Avoid adding test infrastructure before there is a concrete need, but establish tests alongside the components and feature workflows they cover.
