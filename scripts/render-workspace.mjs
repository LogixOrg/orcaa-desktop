// Run with node --experimental-strip-types scripts/render-workspace.mjs.
// The shell can boot with no connection. Reuse the web projection at build time.
import { writeFileSync } from "node:fs";
import { projectNetwork } from "../../../shared/components/sense/projectNetwork.ts";

const network = projectNetwork(.54, -.24).map((d, i) =>
  '<path stroke-width="' + [.7,1,1.2,2,3,5][i] + '" opacity="' +
  [.15,.35,.7,.4,.7,1][i] + '" d="' + d + '"/>'
).join("\n  ");
const svg = [
  '<svg class="workspace-network" aria-hidden="true" focusable="false" viewBox="-119 -108 238 216" fill="none" stroke="currentColor" stroke-linecap="round" xmlns="http://www.w3.org/2000/svg">',
  '<circle r="81" fill="currentColor" opacity=".07"/>',
  '<ellipse rx="115" ry="32" transform="rotate(-26)" opacity=".65"/>',
  '<ellipse rx="106" ry="47" transform="rotate(34)" stroke-dasharray="2 5" opacity=".5"/>',
  '<circle r="95" stroke-opacity=".15"/>',
  network,
  '<circle cx="103.35" cy="-50.4" r="4" fill="currentColor"/>',
  '<circle cx="-103.35" cy="50.4" r="4" fill="currentColor"/>',
  '</svg>',
].join("\n") + "\n";
writeFileSync(new URL("../src-tauri/assets/workspace.svg", import.meta.url), svg);
