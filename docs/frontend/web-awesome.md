# Web Awesome integration

This document describes the current Web Awesome evaluation and the intended
self-hosted setup. The playground demo is a visual and technical test; it does
not by itself make Web Awesome the application's adopted UI architecture.

## Evaluation scope

The initial test uses Web Awesome Core **3.15.0** with its Default theme and
Default palette. The test deliberately uses plain HTML rather than wrapping
Web Awesome in AP Mapper custom elements. It exercises the library's styling,
component composition, copy controls, and light/dark behavior before the
existing frontend is migrated.

If the evaluation is successful, the intended direction is to build the
application UI consistently from Web Awesome components, while retaining
vanilla JavaScript and browser-native application logic. Do not introduce
React, a bundler, or a separate frontend build pipeline as part of this
evaluation.

## Self-hosted distribution

The pinned package is `@awesome.me/webawesome@3.15.0`. The source package is
not copied into the repository as a runtime dependency. Instead, the
`frontend/vendor/webawesome/install.ps1` script downloads the exact package
archive directly from the npm registry:

```text
https://registry.npmjs.org/@awesome.me/webawesome/-/webawesome-3.15.0.tgz
```

Run the installer from the repository root:

```powershell
powershell -ExecutionPolicy Bypass -File frontend/vendor/webawesome/install.ps1
```

The installer requires PowerShell and Windows' built-in `tar.exe`, but does
not require Node.js or npm. It downloads the archive with
`Invoke-WebRequest`, extracts it, checks the package version and required
assets, then prepares the local distribution under
`frontend/vendor/webawesome/`. The existing distribution is left untouched
if download, extraction, or validation fails.

AP Mapper does not use a bundler, so it keeps only Web Awesome's
`dist-cdn/` distribution. The installer copies:

- `dist-cdn/` for the browser-ready loader, bundled components, runtime
  assets, styles, Agent Skills, and LLM reference.
- `package.json`, `LICENSE.md`, and `VERSION` for package metadata,
  licensing, and version tracking.

The installer also removes an existing `dist/` directory from an earlier
installation. This avoids keeping the bundler-oriented distribution alongside
the browser-ready files.

The pages load the consolidated stylesheet from
`dist-cdn/styles/webawesome.css`. The loader is loaded from
`dist-cdn/webawesome.loader.js`, with its `data-webawesome` attribute
explicitly set to the `dist-cdn` directory. This makes the component module
and runtime asset base path explicit instead of relying on automatic
detection. Both paths are served locally by the Axum frontend static file
service; the playground does not contact a Web Awesome CDN.

Keep the generated distribution together so the loader can resolve its local
component and icon assets.

To update Web Awesome, change the pinned version in the installer, run it
again, review the [upstream changelog](https://webawesome.com/docs/resources/changelog),
and verify the standalone page and playground. Keep the upstream MIT license
notice with the distributed package.

## Playground demo

The `Web Awesome BSSID` demo is a standalone HTML document. It composes
`wa-card`, `wa-badge`, `wa-copy-button`, `wa-divider`, and `wa-callout`
directly in markup. Its small amount of page CSS handles only the BSSID
layout; Web Awesome owns the component appearance.

The playground shell propagates its explicit light/dark selection through the
existing `data-theme` attribute. The demo maps that attribute to Web Awesome's
`wa-light` and `wa-dark` classes and follows the operating-system preference
when the shell is set to System.

A separate `frontend/web-awesome-standalone.html` page exercises the same
self-hosted stylesheet and loader without the playground iframe or shell. Use
it to distinguish Web Awesome asset-loading problems from playground
integration problems.

## Theming

Web Awesome themes are composed from independent layers:

1. A theme class such as `wa-theme-default` controls the overall visual
   language, including typography, borders, spacing, shadows, and component
   styling.
2. A palette class such as `wa-palette-default` provides the color scale.
3. Variant classes such as `wa-brand-blue`, `wa-neutral-gray`,
   `wa-success-green`, `wa-warning-yellow`, and `wa-danger-red` assign
   semantic colors.
4. `wa-light` or `wa-dark` selects the color scheme and can be scoped to a
   section as well as the document.

AP Mapper-specific colors can be added as separate semantic custom properties
when a concrete use needs them. Avoid replacing Web Awesome's token system
with a parallel set of surface, text, border, and state tokens. Prefer
overriding the relevant `--wa-*` design tokens when changing the shared
appearance. Use CSS parts and documented component custom properties for
component internals; ordinary page selectors do not cross a component's
Shadow DOM boundary.

The Default theme and palette are the starting point for this evaluation, not
a final design decision. Compare the library's appearance in both color
schemes and at desktop and tablet widths before selecting additional colors
or overriding tokens.

## AI documentation

Web Awesome ships two machine-readable documentation formats with the npm
package:

- **Agent Skills** in `frontend/vendor/webawesome/dist-cdn/skills/`. Use
  both `webawesome/` and `webawesome-design/` when available. The first
  documents component APIs; the second covers layout, composition, and
  theming.
- **LLMs reference** in `frontend/vendor/webawesome/dist-cdn/llms.txt`. Use
  this as a broad API reference when the current tool cannot load Agent Skills.

When implementing or reviewing Web Awesome UI:

1. Read the relevant `webawesome` skill for component APIs.
2. Read `webawesome-design` for page composition, theme selection, and
   customization.
3. Consult `llms.txt` when a skill is unavailable or a broader component
   reference is useful.
4. Verify uncertain details against the component's official documentation.

The skills and `llms.txt` are generated with each release. Refresh them by
rerunning the installer when updating the package; do not hand-edit generated
reference files.

Official references:

- [Installation and self-hosting](https://webawesome.com/docs)
- [Theming overview](https://webawesome.com/docs/theming-overview)
- [Design tokens](https://webawesome.com/docs/tokens/)
- [Customizing and theming](https://webawesome.com/docs/customizing)
- [Using Web Awesome with AI](https://webawesome.com/docs/ai)
- [Agent Skills](https://webawesome.com/docs/ai/agent-skills)
- [LLMs reference](https://webawesome.com/docs/ai/llms)
