# Web Awesome vendor files

AP Mapper pins the self-hosted Web Awesome Core distribution to **3.15.0**.

Run the installer from the repository root:

```powershell
powershell -ExecutionPolicy Bypass -File frontend/vendor/webawesome/install.ps1
```

The installer downloads the exact npm package version and copies only the files
needed by the project:

- `dist-cdn/` — browser-ready, bundled Web Components and their runtime assets.
- `dist/styles/` — themes, palettes, utilities, and native element styles.
- `dist/skills/` — the `webawesome` and `webawesome-design` Agent Skills.
- `dist/llms.txt` — the complete machine-readable component API reference.
- `package.json` and `LICENSE` — package metadata and license notice, when supplied.

No npm project, bundler, or runtime CDN connection is introduced. npm is used
only to download the pinned release during this one-time vendor step.

The distribution is generated from the official npm package
[`@awesome.me/webawesome`](https://www.npmjs.com/package/@awesome.me/webawesome).
Do not edit generated files in place. Change the pinned version in
`install.ps1`, rerun the installer, and review the upstream changelog before
updating.

See [the AP Mapper integration notes](../../../docs/frontend/web-awesome.md)
for usage, theming, and AI documentation.
