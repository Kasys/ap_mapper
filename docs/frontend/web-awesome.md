# Web Awesome integration

Web Awesome is AP Mapper's current frontend design foundation. Use its
components, Default theme, Default palette, semantic design tokens, and layout
utilities instead of maintaining a parallel AP Mapper visual system.

The frontend remains framework-free: HTML, CSS, vanilla JavaScript, ES
modules, and browser-native Web Components. Do not introduce React, a bundler,
or a separate frontend build pipeline.

## Adopted baseline

The current baseline is:

- Web Awesome Core **3.15.0**, self-hosted from the repository.
- The **Default theme** (wa-theme-default).
- The **Default palette** (wa-palette-default).
- Web Awesome's built-in semantic variants and default brand color.
- Explicit wa-light or wa-dark classes, selected from the user's choice or
  the operating-system preference.
- Web Awesome components and layout utilities wherever they fit the UI.

Do not add AP Mapper-specific color, spacing, typography, radius, or surface
tokens for concepts Web Awesome already provides. Do not add a custom brand
override or another theme stylesheet unless a concrete requirement is agreed
later. The current goal is to use the unmodified Default theme and palette.

The Web Awesome stylesheet is loaded by each document from:

~~~text
/vendor/webawesome/dist-cdn/styles/webawesome.css
~~~

The root document carries wa-theme-default wa-palette-default. The app
sets wa-light or wa-dark based on the theme selector or system preference.
Web Awesome does not select the scheme from prefers-color-scheme on its own;
the small application theme handler is responsible for that.

## Self-hosted distribution

The pinned package is @awesome.me/webawesome@3.15.0. The
frontend/vendor/webawesome/install.ps1 script downloads the exact package
archive directly from the npm registry:

~~~text
https://registry.npmjs.org/@awesome.me/webawesome/-/webawesome-3.15.0.tgz
~~~

Run the installer from the repository root:

~~~powershell
powershell -ExecutionPolicy Bypass -File frontend/vendor/webawesome/install.ps1
~~~

The installer requires PowerShell and Windows' built-in tar.exe, but does
not require Node.js or npm. It downloads the archive with
Invoke-WebRequest, extracts it, checks the package version and required
browser assets, then prepares the local distribution under
frontend/vendor/webawesome/. The existing distribution is left untouched
if download, extraction, or validation fails.

AP Mapper does not use a bundler, so it keeps only Web Awesome's
dist-cdn/ distribution. The installer copies:

- dist-cdn/ for the browser-ready loader, components, runtime assets,
  styles, Agent Skills, and LLM reference.
- package.json, LICENSE.md, and VERSION for package metadata,
  licensing, and version tracking.

It removes a previous dist/ directory so the bundler-oriented distribution
cannot be confused with the browser-ready files. Keep the generated
dist-cdn/ directory together; the loader resolves component modules and
runtime assets relative to its own location.

Load the consolidated stylesheet and loader locally:

~~~html
<link rel="stylesheet"
      href="/vendor/webawesome/dist-cdn/styles/webawesome.css">
<script type="module"
        src="/vendor/webawesome/dist-cdn/webawesome.loader.js"></script>
~~~

The loader's automatic base-path detection works with this self-hosted
arrangement; no data-webawesome attribute is needed. The Axum frontend
static file service serves both assets from the same origin. Do not use
runtime CDN URLs or manually import individual component modules when using
the loader.

To update Web Awesome, change the pinned version in the installer, run it
again, review the upstream changelog, and verify the playground. Keep the
upstream license notice with the distributed package.

## Styling and component usage

Use the webawesome-design skill for page structure, layout utilities,
theme selection, composition, and visual decisions. Use the webawesome
skill for component APIs. Before using a component, read its component
reference so attributes, slots, events, CSS parts, and custom properties are
not guessed.

Prefer, in order:

1. An existing AP Mapper composition or convention.
2. A suitable Web Awesome component.
3. A Web Awesome layout utility such as wa-stack, wa-cluster,
   wa-grid, wa-flank, or wa-split.
4. An existing semantic --wa-* token.
5. A small amount of custom structural CSS when the library does not cover
   the actual layout requirement.

Use semantic color tokens such as --wa-color-surface-default,
--wa-color-surface-border, --wa-color-text-normal,
--wa-color-text-quiet, and the --wa-color-{variant}-* families.
Avoid hardcoded colors and duplicate token names. Use component attributes,
documented custom properties, and documented ::part() selectors to
customize Web Awesome components.

There is currently no AP Mapper global stylesheet directory. The old
frontend/styles/reset.css, tokens.css, and layout.css files and the
color-token playground demo have been removed. Keep any remaining CSS close
to the document or component that needs it, and base visual values on Web
Awesome tokens. The playground shell retains only structural CSS for its
iframe sizing, resizing controls, and tab layout; it does not define a
separate visual theme.

## Shadow DOM integration

Web Awesome's document stylesheet does not automatically style elements
inside a component's Shadow DOM. CSS custom properties such as --wa-*
inherit across the shadow boundary, but ordinary selectors and component
styles do not.

The existing bssid-entry component still owns its internal markup and
layout styles. Its shared colors now come from inherited Web Awesome semantic
tokens. It does not yet embed Web Awesome components such as wa-badge or
wa-copy-button inside its shadow root.

The exact approach for making Web Awesome component definitions and styles
available inside AP Mapper Shadow DOM components is intentionally an open
implementation topic. Investigate it separately before changing the BSSID
component: consult both skills and the relevant component references, then
test the supported self-hosted stylesheet and component-loading approaches.
Do not assume the document-level stylesheet or loader automatically crosses
a Shadow DOM boundary.

## Playground

The root page at frontend/index.html is the temporary component playground.
It loads each demo in an isolated iframe. The current demos are:

- BSSID entries: the existing AP Mapper BSSID Web Component in its
  full, summary, and tag views.
- Web Awesome BSSID: a plain HTML composition using Web Awesome
  components, including a card, badges, copy buttons, divider, and callout.

The temporary independent page at frontend/web-awesome-standalone.html has
been removed now that the self-hosted loader works in the playground. The
custom color-token demo has also been removed because Web Awesome's Default
theme and palette are the baseline.

The shell owns the theme selector and propagates explicit choices to each
demo iframe through data-theme. Each demo applies the matching
wa-light or wa-dark class and follows the operating-system preference
when the shell is set to System.

Because Axum serves the contents of `frontend/` at the URL root, use
root-absolute paths (`/...`) for frontend assets, ES module imports, demo
iframes, and fetch requests. Do not use document-relative paths (`./...` or
`../...`); they break when the same page is reached through a different URL
path.

## AI documentation — required references

The committed Web Awesome distribution includes two Agent Skills and the
broader LLM reference. These are the primary documentation sources for
Web Awesome work in this repository:

- **Component APIs:** read
  frontend/vendor/webawesome/dist-cdn/skills/webawesome/SKILL.md.
  Follow its links to
  references/components/<component>.md for the exact component being
  used, and to its usage, utilities, tokens, and theming references as needed.
- **Design and composition:** read
  frontend/vendor/webawesome/dist-cdn/skills/webawesome-design/SKILL.md.
  For existing-project conventions, also read
  references/your-design-system.md; for themes and palettes read
  references/theming.md; for layout and visual composition read
  references/layouts-page.md, references/layouts-inpage.md, and
  references/composition.md as applicable.
- **Broad reference:** use
  frontend/vendor/webawesome/dist-cdn/llms.txt when the skills do not
  answer a question or a broader API lookup is useful.

For every task that builds or styles Web Awesome UI, consult
webawesome-design; for every task that uses or changes a Web Awesome
component, consult webawesome and that component's reference. These files
are vendored from the pinned release. Do not hand-edit them; rerun the
installer when updating Web Awesome.

Official references:

- [Web Awesome documentation](https://webawesome.com/docs)
- [Theming overview](https://webawesome.com/docs/theming-overview)
- [Design tokens](https://webawesome.com/docs/tokens/)
- [Customizing and theming](https://webawesome.com/docs/customizing)
- [Agent Skills](https://webawesome.com/docs/ai/agent-skills)
- [LLMs reference](https://webawesome.com/docs/ai/llms)
