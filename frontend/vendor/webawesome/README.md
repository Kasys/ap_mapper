# Web Awesome vendor files

AP Mapper pins the self-hosted Web Awesome Core distribution to **3.15.0**.

Run the installer from the repository root:

```powershell
powershell -ExecutionPolicy Bypass -File frontend/vendor/webawesome/install.ps1
```

The PowerShell installer downloads the pinned package archive directly from the
npm registry and extracts it with Windows' built-in `tar.exe`. **Node.js and
npm are not required.**

AP Mapper does not use a bundler, so the installer keeps only Web Awesome's
browser-ready `dist-cdn/` distribution. It also removes a previously installed
`dist/` directory to avoid leaving the bundler-oriented distribution behind.

The installer copies:

- `dist-cdn/` — browser-ready components, runtime assets, styles, Agent Skills,
  and the LLM reference.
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
