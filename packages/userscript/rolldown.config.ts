import { defineConfig } from "rolldown";
import pkg from "./package.json" with { type: "json" };

const banner = `// ==UserScript==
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
`;

export default defineConfig({
  input: "src/index.ts",
  transform: { define: { __VERSION__: JSON.stringify(pkg.version) } },
  output: { file: "dist/bc-portrait.user.js", format: "iife", banner },
});
