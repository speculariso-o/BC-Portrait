import { defineConfig } from "rolldown";
import pkg from "./package.json" with { type: "json" };

// Where the loader fetches the bundle from. For a hosted release: BASE_URL=https://<host>/path/ pnpm build
const bundleUrl = `${process.env.BASE_URL ?? "http://localhost:8090/"}bc-portrait.js`;

// Installed once in Tampermonkey; injects the latest bundle on every page load.
const loader = `// ==UserScript==
// @name         BC Portrait
// @namespace    bc-portrait
// @version      ${pkg.version}
// @description  ${pkg.description}
// @match        https://*.bondageprojects.elementfx.com/*
// @match        https://*.bondage-europe.com/*
// @match        https://*.bondage-asia.com/*
// @match        https://*.bondageprojects.com/*
// @match        http://localhost:*/*
// @grant        none
// @run-at       document-end
// ==/UserScript==
(() => {
  const script = document.createElement("script");
  script.src = ${JSON.stringify(bundleUrl)} + "?t=" + Date.now();
  // CORS-enabled load, so errors show their real message instead of "Script error."
  script.crossOrigin = "anonymous";
  script.onerror = () => console.error("[BC Portrait] failed to load " + script.src);
  document.head.append(script);
})();
`;

export default defineConfig({
  input: "src/index.ts",
  transform: { define: { __VERSION__: JSON.stringify(pkg.version) } },
  output: { dir: "dist", entryFileNames: "bc-portrait.js", format: "iife", minify: true, sourcemap: true },
  plugins: [
    {
      name: "userscript-loader",
      generateBundle() {
        this.emitFile({ type: "asset", fileName: "bc-portrait.user.js", source: loader });
      },
    },
  ],
});
