# Web Awesome vendor files

AP Mapper pins the self-hosted Web Awesome Core distribution to **3.15.0**.

Run the installer from the repository root:

```powershell
powershell -ExecutionPolicy Bypass -File frontend/vendor/webawesome/install.ps1
```

The PowerShell installer downloads the pinned package archive directly from the
npm registry and extracts it with Windows' built-in `tar.exe`. **Node.js and
npm are not required.**

The installer copies only the files needed by the project:

- `dist-cdn/` — browser-ready, bundled Web Components and their runtime assets.
- `dist/styles/` — themes, palettes, utilities, and native element styles.
- `dist/skills/` — the `webawesome` and `webawesome-design` Agent Skills.
- `dist/llms.txt` — the complete machine-readable component API reference.
- `package.json`, `LICENSE.md`, and `VERSION` — package metadata, license,
  and the pinned version.

No npm project, bundler, or runtime CDN connection is introduced. The
application loads the vendored files locally.

The distribution is generated from the official npm package
[`@awesome.me/webawesome`](https://www.npmjs.com/package/@awesome.me/webawesome).
Do not edit generated files in place. Change the pinned version in
`install.ps1`, rerun the installer, and review the upstream changelog before
updating.

See [the AP Mapper integration notes](../../../docs/frontend/web-awesome.md)
for usage, theming, and AI documentation.
