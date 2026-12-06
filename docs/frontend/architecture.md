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

They work together: a component can be implemented in an ES module and registered as a custom element.

Keep module responsibilities clear, but do not split responsibilities prematurely. Start by implementing a component as a cohesive unit, including the behaviour and data retrieval it needs. Extract responsibilities into separate components or modules when a concrete reuse or separation need emerges. Avoid global application state by default: state should live in the component or feature that owns the corresponding responsibility, and higher-level components should coordinate state only when it genuinely needs to be shared.

## Web Components

### Component boundaries

The current preference is to use Web Components for meaningful, reusable UI components, while keeping basic HTML elements native.

Potential Web Components include:

- A scan list.
- A BSSID entry used in a scan list, an access-point detail view, or a history view.
- An access-point marker on the floor-plan map.
- A dialog.
- A toolbar, sidebar, or notification container.

Basic elements inside these components should generally remain ordinary HTML:

- Buttons inside a dialog.
- Labels and inputs.
- Small layout wrappers.
- Elements that do not have meaningful independent behaviour or reuse requirements.

Do not turn every HTML element into a custom element. A Web Component should represent a meaningful UI responsibility or reusable unit.

### Shadow DOM

Use Shadow DOM for Web Components to benefit from encapsulation. A component should own its internal markup, behaviour, and component-specific styles as far as practical.

Potential benefits include:

- Fewer accidental style and implementation interactions.
- Clearer component boundaries and public interfaces.
- Reuse across different views.
- Independent component testing.
- Use of native browser capabilities without a UI framework.

Shadow DOM also introduces costs:

- Ordinary global CSS selectors do not reach into a component's shadow tree.
- Components need explicit contracts for configuration, data, events, slots, and layout.
- Cross-component communication needs deliberate event and ownership design.
- Component lifecycle and rendering code add some boilerplate.
- Map markers and overlays need a clear boundary between internal presentation and parent-controlled positioning.

Shadow DOM does not mean that a component is independent of its environment. Its public contract should make its dependencies and integration points explicit.

Always use open Shadow DOM (`mode: "open"`). The component itself may access its own shadow root as part of its implementation. Code outside the component must never depend on `element.shadowRoot` or inspect or manipulate the component's internal DOM in production. External access is reserved for testing, debugging, and browser inspection. Production consumers interact with components exclusively through their public interfaces: attributes, properties, methods, events, and slots.

Open mode is not a security boundary. Its purpose here is to keep component internals inspectable when developing and testing, not to expose those internals as an application integration point.

### Shadow DOM markup and rendering

For straightforward components, define the static Shadow DOM markup and component-specific CSS as readable JavaScript template strings. Assign the markup to `shadowRoot.innerHTML` and place the CSS in a `<style>` element inside the shadow root. Keeping the structure and styles together in the component module makes the component easy to inspect and discuss without introducing a separate templating system.

Keep dynamic values out of HTML string interpolation. Populate text and other changing content through DOM APIs such as `textContent`, and update attributes or properties deliberately. This avoids treating data as markup and keeps the static template easy to read.

Use a `render()` method when it provides a clear, central place to synchronize the component's internal DOM with its current state. Property setters, observed attribute changes, and lifecycle callbacks can call it when appropriate. This pattern is useful when several parts of the presentation depend on the same state, but it is a convention to use when it simplifies the component—not a requirement for every component or every small DOM update.

The `render()` method should remain ordinary DOM update logic. Do not introduce a virtual DOM, rendering framework, or templating library for this pattern.

## Styling and design system

Web Awesome is the frontend's design foundation. Use the unmodified Default
theme and Default palette as the baseline:

- wa-theme-default defines the overall visual language.
- wa-palette-default provides the color palette.
- wa-light and wa-dark select the active color scheme.
- Web Awesome semantic tokens provide colors, typography, spacing, borders,
  radii, and other shared visual values.
- Web Awesome components and layout utilities provide common UI and
  composition patterns.

Every document that uses the design system loads the self-hosted
Web Awesome stylesheet and applies the theme and palette classes to its
root element. The application selects wa-light or wa-dark from the user's
theme choice, falling back to the operating-system preference.

Do not maintain a parallel AP Mapper token system for values already
provided by Web Awesome. Do not introduce a custom brand override, theme
stylesheet, or global reset unless a concrete requirement is agreed later.
Prefer semantic tokens such as --wa-color-surface-default,
--wa-color-surface-border, --wa-color-text-normal,
--wa-color-text-quiet, and the --wa-color-{variant}-* families. Use
Web Awesome components and layout utilities before writing custom visual
CSS. Consult the local Web Awesome skills and component references; see
[Web Awesome integration](web-awesome.md).

There is currently no frontend-wide CSS directory. The former reset,
layout, and custom token stylesheets have been removed. Keep any necessary
custom CSS local to the document or component that owns it. Such CSS should
handle genuine structural requirements and use Web Awesome tokens for
visual values rather than creating another design language.

### Shadow DOM styling

Theme classes and token definitions remain on the document root. CSS custom
properties inherit through the host into AP Mapper Shadow DOMs and onward
into nested Web Awesome component Shadow DOMs. Components therefore consume
the active theme without duplicating wa-light or wa-dark classes or loading
another copy of the theme stylesheet in each component.

Ordinary document selectors do not cross a Shadow DOM boundary. Import the
Web Awesome component modules used by an AP Mapper Shadow DOM component
directly from the self-hosted distribution. Each Web Awesome component
encapsulates its own component styles, and its module imports any dependencies
it requires.

Keep AP Mapper's component-local CSS small and structural. Prefer Web Awesome
components for appearance and behavior, and use inherited semantic tokens.
Use Web Awesome layout utilities when they simplify composition and replace
custom layout CSS. Load the focused utility stylesheet inside a Shadow DOM
when a component uses those utilities.

#### Configuration attributes and selectors

Use host attributes as the declarative source of presentation state. Select
explicitly configured states with attribute-value selectors on the host:

```css
:host([view="summary"]) {
    /* Summary presentation */
}

:host([view="tag"]) {
    /* Tag presentation */
}
```

When an optional configuration attribute is absent, style that absence
explicitly. Do not add the default attribute just to make it selectable:

```css
/* The full view is the default when view is absent. */
:host(:not([view])),
:host([view="full"]) {
    /* Full presentation */
}
```

If an explicit value and the absent-attribute default represent the same
state, group their selectors so both receive the same base rules. This keeps
the default implicit in the DOM while allowing consumers to opt into it
explicitly when useful.

Apply the same state selectors to responsive overrides. In particular, keep
their specificity consistent with the corresponding base rules so that a
container query can override the intended declarations rather than losing to
a more specific selector outside the query. Avoid broad `:not(...)`
selectors to represent every state except a few named ones; name the
supported states directly, and use `:not([attribute])` specifically when
the absence of an optional attribute defines the default.

JavaScript should not insert an attribute to represent an implicit default.
The component's property getter may expose the effective default value, but
the DOM attribute remains absent until a consumer explicitly sets it.
Attribute validation should handle invalid supplied values according to the
component's documented contract; removing an optional attribute should
restore its absent-attribute default.

The BSSID entry uses Web Awesome card, badge, and copy-button components.
One card and one static set of fields serve all three views. Its markup is
semantic HTML: a description list (`dl`) groups each property using
`dt`/`dd` pairs. Web Awesome layout utilities provide common spacing and
alignment directly on those semantic elements; component-local CSS is limited
to view-specific visibility, the full-view grid, and its container-width
breakpoint.

The `view` attribute is the single source of presentation state. When it is
absent, CSS treats the host as the `full` view; an explicit `view="full"`
selects the same presentation. CSS controls which fields and copy buttons are
visible and how the shared markup is laid out. JavaScript handles BSSID data
only: it updates field text, copy-button values, and disabled states. It does
not construct, move, or toggle the visibility of elements. Stable `data-role`, `data-field`, and
`data-copy-control` hooks connect the static markup to component-local CSS
and JavaScript without becoming public configuration.

Keep view-specific behaviour declarative when CSS can express it. Do not add
configuration attributes or JavaScript state for hypothetical customization;
extend the public interface only when the component has a concrete consumer
requirement. In particular, copy-button visibility is a fixed part of each
BSSID view, not an independently configurable option.

## Component configuration and composition

Configuration and composition are different concepts:

- **Configuration** tells a component how to behave or present the data it owns.
- **Composition** supplies content that the component hosts but does not need to understand.

### Public component interfaces

The intended division is:

| Mechanism | Intended use |
|---|---|
| HTML attributes | Simple, declarative configuration |
| JavaScript properties | Complex values, objects, arrays, and data |
| Methods | Explicit operations or actions |
| Custom events | Communicating changes or actions to consumers |

For example, a BSSID entry might support declarative configuration:

```html
<bssid-entry view="full"></bssid-entry>
```

It could also receive complex data through JavaScript:

```javascript
const entry = document.querySelector("bssid-entry");

entry.view = "full";
entry.bssid = {
    mac: "AA:BB:CC:DD:EE:FF",
    ssid: "Example network",
    band: "5 GHz",
    frequency: 5180
};
```

Simple values such as the BSSID entry's `view` are suitable for attributes. Complex objects and arrays should be passed as JavaScript properties because HTML attributes are strings.

### Attribute reflection

A useful pattern is to reflect simple JavaScript properties to HTML attributes and observe attribute changes. This supports both declarative HTML configuration and a convenient JavaScript API.

Web Components provide:

- `static observedAttributes` to declare attributes to observe.
- `attributeChangedCallback(name, oldValue, newValue)` to react to changes.

Illustrative example:

```javascript
class BssidEntry extends HTMLElement {
    static observedAttributes = ["view"];

    constructor() {
        super();
        this.attachShadow({ mode: "open" });
    }

    get view() {
        const value = this.getAttribute("view");
        return ["full", "summary", "tag"].includes(value) ? value : "full";
    }

    set view(value) {
        this.setAttribute("view", value);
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

Consider the following when designing component interfaces:

- Do not reflect complex objects into attributes. Use JavaScript properties for objects and arrays.
- Avoid redundant state. If an attribute is the source of truth for a simple configuration value, derive the property getter from that attribute instead of maintaining a second copy.
- Validate attribute values and define sensible defaults.
- Avoid unnecessary rendering when an attribute has not actually changed.
- Methods should represent meaningful operations rather than merely duplicating property setters. For example, `refresh()` or `select()` may be meaningful methods; a `setLayout()` method is usually unnecessary if a `layout` property already exists.
- Define valid configuration combinations and the behaviour for invalid values.

### BSSID component

The BSSID entry is implemented in
`frontend/js/features/network/components/bssid-entry/bssid-entry.js`.
Its agreed visual design and detailed data contract are documented in
[BSSID entry design](bssid-entry-design.md).

The public interface is intentionally small:

- The `view` attribute selects `full`, `summary`, or `tag`. When absent,
  the full view is the implicit default and no attribute is added. Invalid
  non-empty values fall back to `full`; removing the attribute restores the
  implicit default.
- The `bssid` JavaScript property receives a normalized object containing
  `mac`, `ssid`, `band`, and `frequency`.
- Frequency is expressed in MHz.
- Empty or missing SSIDs are displayed as `Hidden SSID`.

The component is presentational and does not retrieve data. Consumers normalize
persistent BSSID records or temporary scan observations before assigning the
property. The live scan contract now includes a band; the current scan consumer
still derives it during normalization and can pass through the backend value in a
follow-up change. The component does not distinguish live and saved records
because that distinction does not currently change its presentation.

### Composition with slots

Use slots when a component needs to host arbitrary external elements, not as the default way to configure its own representation.

A generic scrollable list is a useful example. It owns scrolling and list layout but does not need to know what its children represent.

```html
<scrollable-list>
    <bssid-entry></bssid-entry>    <access-point-entry></access-point-entry>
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

Slotted content remains in the consumer's DOM and styling context. The component's Shadow DOM styles do not automatically apply to the internals of slotted elements. This lets the component control its structure while the consumer supplies and styles the content.

## Component responsibilities and data flow

### Start cohesive, extract when needed

Begin with the component that represents the feature or UI responsibility, and put the complete implementation in it. This includes the behaviour needed to fulfil its purpose, even when that means connecting to the backend, gathering data, managing its state, and rendering that data.

The scan list illustrates this approach:

1. Start with a scan-list component that opens the scan SSE connection, gathers and processes scan observations, manages the relevant connection and observation state, and renders the observations as a list.
2. Do not separate the scan connection, data handling, and rendering in advance just because they are conceptually different responsibilities.
3. If a concrete need for reuse appears, extract the relevant responsibility. For example, if another part of the interface needs scan observations without displaying the list, extract a `scan-gatherer` component. If another view needs to display a list from a different data source, extract a `scan-list` component that receives its data. The original scan feature can then compose the two.

The same principle applies elsewhere: start with a cohesive implementation and split it when a responsibility needs to be used independently, has a distinct lifecycle, or otherwise benefits from a separate boundary. Do not create layers or components speculatively.

This does not mean every component should fetch data. A BSSID entry, for example, has the responsibility of presenting a BSSID and should receive the relevant data from its consumer. The component that owns the scan-list feature may own both gathering and rendering because those responsibilities initially serve one cohesive feature.

### State and communication

Avoid global application state as a base rule. State belongs in the component or feature that owns it. A component may own backend connection state, fetched data, transient UI state, and the lifecycle needed to manage them. A higher-level component coordinates state when multiple children genuinely need to share it.

Use the component's public interface to communicate with its consumers:

- Properties pass complex data from parent to child.
- Custom events report user actions or meaningful changes from child to parent.
- Methods expose explicit operations that a consumer may invoke.

Prefer communication through the nearest common parent for sibling components. Do not introduce a global event bus or global store by default. Event names and payload conventions should be defined consistently.

API modules may still provide shared low-level HTTP or SSE client functionality where useful. Extracting a transport helper does not require splitting the feature's ownership of its data and lifecycle. See [API integration](api.md).

## Map and layout boundaries

The floor-plan map has special layout requirements. Access-point markers may be Web Components, but the map must remain responsible for positioning them relative to the floor plan.

A marker can encapsulate its internal appearance and interaction. Its parent map controls its position, coordinate conversion, and relationship to the floor-plan coordinate system.

Shadow DOM encapsulates styles; it does not remove the need for a clear layout contract between a component and its parent.

SVG may be appropriate for map overlays, geometry, and other visual elements. The exact division between HTML, SVG, and Web Components should follow the actual map requirements.

The backend API defines AP positions as normalized coordinates relative to the floor-plan image: `(0, 0)` is top-left and `(1, 1)` is bottom-right. Values outside that range are valid. The frontend must preserve this contract; see the [API contract](../backend/openapi.json) and [backend API design](../backend/api.md#floor-plan-coordinates).

## Source-file organization

Organize the frontend primarily by feature or domain. Keep a feature's UI components, supporting modules, and styles together when they belong to that feature.

A folder may have its own `components/` subfolder for components that are common within that folder's scope. A component should start at the lowest sensible level in the hierarchy. If another sibling feature needs it, consider moving it to the nearest common parent so both features can use it without depending on each other's internals. If reuse crosses broader feature boundaries, it can move into a higher-level shared area.

Do not promote a component merely because it might be reusable someday. Promote it when there is a real second use or when its responsibility is clearly shared. A component with only one consumer can remain next to that consumer; a `components/` subfolder is useful when there are multiple components or a meaningful local component group.

Build the interface incrementally. Start with a meaningful component or feature, then extract a nested component when it has a clear independent responsibility or reuse value. Do not design a complete component hierarchy or split every visual fragment into a Web Component in advance.

### Component playground

Use `frontend/index.html` as a lightweight component playground for development. It currently occupies the frontend root and is served at `/`; this is a convenient temporary location, not a permanent application URL or hosting requirement. The playground may eventually move to a dedicated sub-URL.

The playground is intentionally simple:

- `frontend/playground/index.json` is the explicit list of demos and their tab titles. The static file server does not need to provide directory listings, and the playground does not discover files automatically.
- Each entry has a `file` property naming a local HTML file directly inside `frontend/playground/` and a `title` property for its tab.
- Each demo is a complete, standalone HTML document. The playground creates an iframe only for the selected demo and keeps exactly one active demo iframe. On initial load and every tab switch, it replaces the active panel's contents with the selected demo's iframe. Removing the previous iframe unloads its document and releases resources owned by that demo, including open SSE connections. Demos are not preloaded. Demo documents load Web Awesome's self-hosted stylesheet and loader and apply the Default theme and palette. The shell and demos use the available width by default. Separate right-edge and bottom-edge pointer handles allow independent width and height adjustment; the wrapper clips its own overflow while demo documents retain their own scrolling. Header presets are grouped by Screen and Tablet. Screen presets use the available width, half width, or one-third width and fill the available height. Tablet presets retain a logical iframe viewport of up to 1024 × 768 CSS pixels (full, half, or one-third width), but scale the iframe visually by the inverse of the browser's current device pixel ratio. This keeps the tablet preview's displayed size close to its physical-pixel dimensions without changing its responsive-layout viewport or hardcoding display scaling. The scale is recalculated when the browser window is resized or moved between displays.
- A demo should load the local Web Awesome stylesheet and loader, import its own AP Mapper component modules, and initialize its own example data. It should not depend on variables or DOM elements in the playground shell or in another demo.
- The shell owns tab navigation and the theme selector. It remembers the active demo across reloads while that demo remains in the manifest, and keeps page scrolling disabled so the demo area is the only scrollable region. It propagates the selected theme to the active demo iframe; individual demos map the propagated preference to Web Awesome's wa-light or wa-dark classes and follow the operating-system preference when the shell is set to System.
- Keep demo filenames in the manifest relative to `frontend/playground/`, but construct their iframe URLs with root-absolute paths. Use root-absolute paths for asset URLs, ES module imports, and fetch requests throughout the shell and demos, matching the current Axum hosting contract.

To add a demo, create a standalone `.html` file in `frontend/playground/` and add its filename and visible tab title to `frontend/playground/index.json`. Do not add a separate tab implementation to `main.js`; the manifest is the source of truth for the tabs.

Serve the frontend over HTTP during development rather than opening `index.html` directly with `file://`; JavaScript ES modules and the manifest fetch require a server context. No build tool, bundler, or directory-listing support is required for this setup. If the playground moves to a sub-URL, update the static routing and verify the shell, manifest, iframe documents, and their root-absolute asset paths under the revised hosting contract.

The following is the initial structure for that work. Feature-specific component folders are examples of likely locations, not a requirement to create them before they are needed.

```text
frontend/
  index.html                 # playground shell and tab navigation
  playground/
    index.json               # demo files and tab titles
    bssid-entries.html       # AP Mapper BSSID component demo
    web-awesome-bssid.html   # Web Awesome component composition demo
  js/
    main.js                  # playground tab and theme handling
    features/
      network/
        components/
          bssid-entry/
        scanning/
          components/
            scan-list/
      access-points/
        components/
          access-point-editor/
      floors/
        components/
          floor-selector/
          floor-list/
      map/
        components/
          access-point-marker/
```

Keep `main.js` small: it should load the components needed by the playground and set up the examples being tested. Extract application startup or shared infrastructure into separate modules only when the implementation gives them a real responsibility. The exact feature and component layout should continue to emerge as real components are built. The distinction between generic reusable components and feature-specific components should remain useful rather than becoming an artificial folder hierarchy.

## Responsive layout and input modalities

### Responsive layout

The frontend must remain usable on desktop and tablet-sized screens. Phone-sized layouts are not a requirement for the initial application.

Design components and page layouts to adapt to the available viewport rather than assuming a fixed desktop width. At tablet widths, content should reflow or resize so that the primary interface remains usable without unintended horizontal overflow. Components should avoid hard-coded dimensions that prevent their parent layout from adapting; use flexible sizing and CSS layout primitives where appropriate.

The exact breakpoints and tablet layout arrangements should be established by the views as they are implemented. Do not introduce a global breakpoint system or prescribe phone-specific layouts before there is a concrete need.

### Touch and pointer input

Every interactive part of the frontend must support touch input as well as conventional mouse and keyboard input. Touch support is a project-wide requirement, not something to add only to the map.

Do not make functionality depend on hover. Hover may provide supplementary feedback on devices that support it, but the same information and actions must remain available through touch and other input methods. Interactive targets must have practical hit areas and sufficient spacing to avoid requiring precise taps, particularly in dense lists and toolbars.

Use browser-native pointer and touch capabilities where appropriate. Avoid implementing separate mouse-only and touch-only interaction paths when a unified pointer interaction can serve both.

The map requires particular attention because it supports direct manipulation. Its interaction design must account for touch gestures as well as mouse and keyboard input. Panning and zooming should work naturally with touch; multi-touch gestures such as pinch-to-zoom should be considered when implementing map navigation. Map controls must remain usable without relying exclusively on gestures, and gesture handling must not make ordinary page interaction or access to surrounding controls unreliable.

These requirements define supported input modalities and responsive scope. Exact viewport breakpoints, target dimensions, and map gesture details should be decided alongside the relevant layouts and interactions.

## Current direction and open decisions

The current architectural decisions are:

1. Use HTML, CSS, vanilla JavaScript, and SVG.
2. Organize the frontend into ES modules and meaningful UI components.
3. Use Web Components for most reusable interface components, but keep basic HTML elements native.
4. Always use open Shadow DOM for component encapsulation. Production code outside a component must not access its shadow root or internal DOM.
5. Use Web Awesome's Default theme, Default palette, semantic tokens, and built-in light/dark scheme classes. Do not maintain a parallel AP Mapper theme or token system unless a concrete requirement is agreed.
6. Prefer Web Awesome components and layout utilities. Keep any necessary custom CSS local to the owning document or component, use Web Awesome tokens for its visual values, and avoid creating a global stylesheet layer by default.
7. Define straightforward Shadow DOM markup and component-specific CSS as readable JavaScript template strings when appropriate. Use DOM APIs such as `textContent` for dynamic values rather than interpolating data into HTML strings.
8. Use a `render()` method to synchronize a component's presentation with its state when that gives the component a clear and simple update path; do not require it where it adds no value.
9. Use attributes for simple declarative configuration, properties for complex data, methods for explicit operations, and custom events for communication.
10. Reflect simple properties to attributes where this provides a useful interface for both HTML and JavaScript.
11. Use slots for arbitrary external content and composition, not as a substitute for a component's own configuration.
12. Start with cohesive components that own the complete behaviour needed for their feature, including data retrieval where appropriate. Extract separate components or modules only when a concrete need for independent reuse or responsibility emerges.
13. Avoid global application state by default; keep state with the component or feature that owns it, and coordinate it through higher-level components when sharing is necessary.
14. Use native DOM APIs and Web Components for rendering. Do not introduce a virtual DOM, rendering framework, or templating library. Components define their own Shadow DOM content; native `<template>` elements remain an option for a concrete use case, not a foundational pattern.
15. Prefer semantic HTML and native controls for accessibility. Define keyboard interaction explicitly for custom controls and complex widgets.
16. Keep the map responsible for spatial layout and positioning, even when individual map elements are Web Components.
17. Keep the interface responsive for desktop and tablet-sized viewports; phone-sized layouts are not required.
18. Support touch input throughout the frontend. Hover may supplement interaction but must never be the only way to access information or actions; map navigation must account for touch gestures.
19. Prefer one static, semantic Shadow DOM structure for components with multiple
    presentation views. Use declarative host attributes and component-local CSS
    to control presentation; keep JavaScript focused on data and behaviour.
    Do not add public customization options without a concrete requirement.
