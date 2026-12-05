# Frontend architecture

> Working notes from the initial frontend architecture discussion. This document intentionally collects ideas before they are organized into a finalized design. Examples are illustrative; names, APIs, folder structure, and exact implementation details should be adapted to AP Mapper's actual requirements.

## Technology

The intended frontend technology is:

- HTML
- CSS
- Vanilla JavaScript
- SVG

The goal is to build the interface without introducing a frontend framework. Native browser capabilities should provide the structure for modularity, reuse, encapsulation, and testing.

## Modular interface

The frontend should be built from clearly separated modules and components. A modular structure should make the application easier to reason about, allow parts to be developed and tested in isolation, and reduce unintended interactions.

JavaScript ES modules and Web Components solve related but different problems:

- **ES modules** organize JavaScript code and define module boundaries.
- **Web Components** provide reusable custom HTML elements with their own lifecycle and, optionally, encapsulated DOM and styles.

They can be used together. A component can be implemented in an ES module and registered as a custom element.

## Web Components

The current preference is to use Web Components for most meaningful, reusable UI components, while keeping basic HTML elements native.

Examples of components that could be Web Components:

- A scan list.
- A BSSID entry shown in a scan list, an access-point detail view, or a history view.
- An access-point marker on the floor-plan map.
- A dialog.
- A toolbar, sidebar, or notification container.

Basic elements inside these components should generally remain ordinary HTML:

- Buttons inside a dialog.
- Labels and inputs.
- Small layout wrappers.
- Other elements that do not have meaningful independent behaviour or reuse requirements.

The intention is not to turn every HTML element into a custom element. A Web Component should represent a meaningful UI responsibility or reusable unit.

### Why Web Components?

Potential benefits:

- **Encapsulation:** A component can own its internal markup, behaviour, and styles.
- **Fewer accidental interactions:** Component styles and implementation details are less likely to interfere with unrelated parts of the application.
- **Clear boundaries:** Each component has a defined responsibility and interface.
- **Reuse:** A component can be used in different views without duplicating its implementation.
- **Independent testing:** Components can be tested without having to instantiate the entire application.
- **Native platform:** Web Components are browser capabilities and do not require a UI framework.

Potential costs and considerations:

- Shadow DOM creates styling boundaries. Ordinary global CSS selectors do not reach into a component's shadow tree.
- Components need explicit interfaces for configuration and communication.
- Custom events can become cumbersome if component communication is not designed deliberately.
- Component lifecycle and rendering code add some boilerplate.
- Components that interact with SVG, maps, positioning, or overlays need clear boundaries between their internal presentation and the layout controlled by their parent.

The working preference is to use Shadow DOM for Web Components to benefit from strong encapsulation. Components should be understandable and testable in isolation as far as practical.

Shadow DOM does not require every component to be completely independent of its environment. Components still need intentional contracts for configuration, data, events, slots, and layout.

## Styling and a shared design system

Shadow DOM introduces the main styling challenge: how to keep all components visually consistent while their internal styles remain encapsulated.

The preferred direction is to combine globally defined design tokens with local component styles.

### Global CSS custom properties

Define shared design tokens as CSS custom properties in global stylesheets. Components can use inherited custom properties even inside their Shadow DOM.

Tokens could cover:

- Colors: background, surfaces, text, muted text, primary, danger, success, borders, hover and focus states.
- Spacing: a small, consistent spacing scale.
- Typography: font family, sizes, weights, and line heights.
- Borders: widths, colors, and radii.
- Other shared visual values such as shadows and transitions.

Illustrative example:

```css
/* styles/tokens.css */

:root {
    --color-background: #181a1b;
    --color-surface: #242729;
    --color-surface-hover: #303536;

    --color-text: #f0f0f0;
    --color-text-muted: #a0a5a8;

    --color-primary: #4a90e2;
    --color-danger: #d9534f;
    --color-success: #4caf50;

    --spacing-xs: 4px;
    --spacing-sm: 8px;
    --spacing-md: 16px;
    --spacing-lg: 24px;

    --border-radius-sm: 4px;
    --border-radius-md: 8px;
    --border-color: #3b4144;

    --font-family: system-ui, sans-serif;
    --font-size-sm: 0.875rem;
    --font-size-md: 1rem;
    --font-size-lg: 1.25rem;
}
```

A component can consume these tokens from its Shadow DOM:

```css
:host {
    display: block;
    color: var(--color-text);
    font-family: var(--font-family);
}

.entry {
    padding: var(--spacing-md);
    background: var(--color-surface);
    border-radius: var(--border-radius-md);
}
```

This gives the application a shared visual language without requiring global selectors to penetrate component boundaries.

The design principle is:

**Global consistency, local implementation.**

A component owns its internal layout and component-specific styling, but should derive shared visual decisions from the common design tokens rather than inventing its own values.

### Shared stylesheets

In addition to tokens, some reusable CSS patterns may be shared between components. Examples include common button variants, form controls, cards, and typography rules.

One option is to use constructable stylesheets and `adoptedStyleSheets`. A stylesheet can be created once and adopted by multiple shadow roots.

Illustrative example:

```javascript
// shared-styles.js

const sharedStyles = new CSSStyleSheet();

sharedStyles.replaceSync(`
    .card {
        background: var(--color-surface);
        border: 1px solid var(--border-color);
        border-radius: var(--border-radius-md);
    }
`);

export default sharedStyles;
```

```javascript
import sharedStyles from "./shared-styles.js";

class ScanList extends HTMLElement {
    constructor() {
        super();

        this.attachShadow({ mode: "open" });
        this.shadowRoot.adoptedStyleSheets = [sharedStyles];
    }
}
```

This is a possible way to share actual CSS rules while preserving Shadow DOM boundaries. Browser support requirements should be checked before adopting this approach.

Fetching shared CSS at runtime from every component is another possibility, but it introduces asynchronous loading and runtime requests. It is not the preferred initial approach.

### Themes

Global design tokens can also provide the basis for themes. A theme can change the values defined at the application root, and components that consume those tokens inherit the updated values.

The exact theme mechanism and whether multiple themes are needed remain open.

## Component configuration and composition

Configuration and composition should be treated as two different concepts.

- **Configuration** tells a component how to behave or present the data it owns.
- **Composition** supplies content that the component should host but does not need to understand.

### Configuration: attributes, properties, and methods

A component should expose a clear interface that works both from HTML and JavaScript.

The intended division is:

| Mechanism | Intended use |
|---|---|
| HTML attributes | Simple, declarative configuration |
| JavaScript properties | Complex values, objects, arrays, and data |
| Methods | Explicit operations or actions |
| Custom events | Communicating changes or actions to consumers |

For example, a BSSID entry might support different layouts and data modes:

```html
<bssid-entry
    layout="full"
    data-mode="live"
></bssid-entry>
```

It could also be configured from JavaScript:

```javascript
const entry = document.querySelector("bssid-entry");

entry.layout = "full";
entry.dataMode = "live";
entry.bssid = {
    mac: "AA:BB:CC:DD:EE:FF",
    signal: -54,
    frequency: 5180
};
```

Simple values such as layout and data mode are suitable for attributes. The BSSID object itself should be a JavaScript property because HTML attributes are strings and are not a suitable representation for complex data.

### Attribute reflection

A useful pattern is to reflect simple JavaScript properties to HTML attributes and observe attribute changes.

This provides both declarative HTML configuration and a convenient JavaScript API:

1. HTML can set an attribute when declaring the component.
2. JavaScript can set a property.
3. The property setter updates the corresponding attribute.
4. The component observes changes to that attribute.
5. The component updates its internal presentation.

Web Components provide:

- `static observedAttributes` to declare which attributes should be observed.
- `attributeChangedCallback(name, oldValue, newValue)` to react to changes.

Illustrative example:

```javascript
class BssidEntry extends HTMLElement {
    static observedAttributes = ["layout", "data-mode"];

    constructor() {
        super();
        this.attachShadow({ mode: "open" });
    }

    get layout() {
        return this.getAttribute("layout") ?? "full";
    }

    set layout(value) {
        this.setAttribute("layout", value);
    }

    get dataMode() {
        return this.getAttribute("data-mode") ?? "saved";
    }

    set dataMode(value) {
        this.setAttribute("data-mode", value);
    }

    attributeChangedCallback(name, oldValue, newValue) {
        if (oldValue !== newValue) {
            this.render();
        }
    }

    render() {
        // Update the component's internal presentation.
    }
}

customElements.define("bssid-entry", BssidEntry);
```

This is an illustrative pattern, not a finalized component implementation.

Important considerations:

- Do not reflect complex objects into attributes. Use JavaScript properties for objects and arrays.
- Avoid redundant state. If an attribute is the source of truth for a simple configuration value, derive the property getter from that attribute rather than maintaining a second copy.
- Validate attribute values and define sensible defaults.
- Avoid unnecessary rendering when an attribute has not actually changed.
- Methods should represent meaningful operations rather than merely duplicating property setters. For example, `refresh()` or `select()` may be meaningful methods; a `setLayout()` method is usually unnecessary if a `layout` property already exists.
- Define which configuration combinations are valid and what happens for invalid values.

### BSSID component example

A reusable BSSID component could have multiple presentation variants:

- `full`: Show the complete BSSID representation.
- `mac`: Show only the MAC address.
- Additional layouts can be introduced when real views require them.

It could also distinguish the kind of data it represents:

- `live`: A temporary observation from a scan, potentially including signal strength and other live scan data.
- `saved`: A configured BSSID belonging to the persistent network map.

Possible combinations:

| Layout | Data mode | Meaning |
|---|---|---|
| `full` | `live` | Full live scan result |
| `full` | `saved` | Full configured BSSID |
| `mac` | `live` | MAC address only, from a scan |
| `mac` | `saved` | MAC address only, from configuration |

These values are examples. The actual variants should be based on the needs of AP Mapper's views. If some combinations do not make sense, the component should reject them or define clear fallback behaviour.

The component should own the representation of a BSSID, not the process of retrieving it from the API. It should receive the relevant BSSID data and configuration from its consumer. This allows the same component to be reused in scan results, AP details, and history views without coupling it to a particular data source.

### Composition: slots

Slots should be used when a component needs to host arbitrary external elements, not as the default way to configure a component's own representation.

A generic scrollable list is a good example. It owns scrolling and list layout but should not need to know what its children represent.

```html
<scrollable-list>
    <bssid-entry></bssid-entry>
    <access-point-entry></access-point-entry>
    <some-other-component></some-other-component>
</scrollable-list>
```

A component can expose named slots for structured composition. For example, a dialog might provide header, default-content, and footer slots:

```html
<div class="dialog">
    <header>
        <slot name="header"></slot>
    </header>

    <main>
        <slot></slot>
    </main>

    <footer>
        <slot name="footer"></slot>
    </footer>
</div>
```

Consumers can provide the content:

```html
<app-dialog>
    <h2 slot="header">Delete access point?</h2>

    <p>Are you sure you want to delete this access point?</p>

    <div slot="footer">
        <button>Cancel</button>
        <button>Delete</button>
    </div>
</app-dialog>
```

Slotted content remains in the consumer's DOM and styling context. The component's Shadow DOM styles do not automatically apply to the internals of slotted elements. This can be useful: the component controls its structure, while the consumer supplies and styles the content.

## Component responsibilities and data flow

Components should generally present data supplied by their consumers rather than fetching their own data from the API.

For example:

- A BSSID entry receives a BSSID object and displays it.
- A scan-list feature obtains scan observations and supplies them to the list and its entries.
- An access-point detail feature obtains the relevant AP data and supplies it to the appropriate components.

This keeps reusable presentation components independent of API endpoints and makes them easier to test.

Feature-level modules can coordinate data retrieval, application state, and interactions. Presentation components should expose clear properties, methods, and events for their consumers.

Custom events can be used when a component needs to report an interaction or change to its parent. Event names and payload conventions should be defined consistently.

## Layout boundaries and the map

The floor-plan map will have special layout requirements. Access-point markers may use Web Components, but the map must remain responsible for positioning them relative to the floor plan.

A marker can encapsulate its internal appearance and interaction. Its parent map should control its position, coordinate conversion, and relationship to the floor-plan coordinate system.

Shadow DOM encapsulates styles; it does not remove the need for a clear layout contract between a component and its parent.

SVG may be appropriate for map overlays, geometry, and other visual elements. The exact division between HTML, SVG, and Web Components should follow the actual map requirements.

## Testing

A major motivation for this architecture is to make components independently testable.

A component should have a defined interface that can be exercised without booting the entire application:

- Instantiate the custom element.
- Set attributes and properties.
- Verify its rendered output for different configurations.
- Change observed attributes and verify that the component updates.
- Supply slotted content and verify composition behaviour.
- Trigger interactions and verify emitted events.
- Test invalid configuration and default behaviour.

The application and feature modules still need integration tests to verify that components work together and that API data flows correctly.

## Possible project structure

The following is an initial sketch only. It is not a proposed final directory structure.

```text
frontend/
  index.html
  styles/
    tokens.css
    themes.css
    layout.css
    shared/
      typography.css
      forms.css
      buttons.css
      cards.css
  js/
    main.js
    app.js
    api/
      client.js
      floors.js
      access-points.js
      scanning.js
    components/
      dialog/
        dialog.js
        dialog.css
      toolbar/
        toolbar.js
        toolbar.css
      sidebar/
        sidebar.js
        sidebar.css
      notification/
        notification.js
        notification.css
      scrollable-list/
        scrollable-list.js
        scrollable-list.css
      bssid-entry/
        bssid-entry.js
        bssid-entry.css
    features/
      map/
        map.js
        floor-plan.js
        access-point-marker.js
      floors/
        floors.js
        floor-editor.js
      access-points/
        access-points.js
        access-point-editor.js
      scanning/
        scanner.js
        scan-results.js
```

The exact structure should be decided once the real frontend requirements and implementation are clearer. In particular, the distinction between generic reusable components and feature-specific components should remain useful rather than becoming an artificial folder hierarchy.

## Current working direction

The current preferences from the initial discussion can be summarized as follows:

1. Use HTML, CSS, vanilla JavaScript, and SVG.
2. Organize the frontend into ES modules and meaningful UI components.
3. Use Web Components for most reusable interface components, but keep basic HTML elements native.
4. Prefer Shadow DOM for component encapsulation.
5. Use global CSS custom properties as shared design tokens.
6. Consider shared constructable stylesheets for reusable CSS rules, after checking browser support.
7. Use attributes for simple declarative configuration, properties for complex data, methods for explicit operations, and custom events for communication.
8. Reflect simple properties to attributes where this provides a useful interface for both HTML and JavaScript.
9. Use slots for arbitrary external content and composition, not as a substitute for a component's own configuration.
10. Keep presentation components independent of API fetching; supply their data from feature-level code.
11. Test components in isolation as well as testing integration between features.
12. Keep the map responsible for spatial layout and positioning, even when individual map elements are Web Components.

These are working design preferences, not an immutable specification. They should be revisited as concrete frontend features are designed.


## Scan integration

The backend exposes live Wi-Fi observations through the Server-Sent Events endpoint `GET /api/scan`. The detailed scanner lifecycle and event contract are documented in [the backend scan design](../backend/scan_design.md); the generated API contract is [backend/openapi.json](../backend/openapi.json).

The frontend uses the browser's native `EventSource` API to subscribe to the stream:

- Open the subscription when entering the scan view.
- Close it when leaving the scan view.
- Handle the `scan_result` event as a complete snapshot of detected BSSIDs and the selected adapter name.
- Handle the `scan_error` event and present its message to the user.
- Do not treat scan observations as persistent AP or BSSID configuration.

The browser automatically attempts to reconnect after an interrupted SSE connection. A reconnect registers a new scanner subscriber. The frontend must not assume that the browser replays application state; it should synchronize from the next complete scan snapshot.

The frontend owns reconciliation and presentation of snapshots. A possible approach is to:

- Match entries by BSSID MAC address.
- Update existing entries with the latest observation data.
- Add newly discovered BSSIDs.
- Mark BSSIDs absent from a snapshot as temporarily missing.
- Apply delayed removal, for example after a timeout or a number of missed scans.

These are frontend responsibilities and working design considerations. The backend sends complete snapshots and does not retain observation history solely to support delayed frontend removal.
