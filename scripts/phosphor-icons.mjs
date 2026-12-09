import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";

/**
 * Phosphor icons used by the app, with the weights each one ships in.
 * Weights follow DESIGN.md: regular for controls, fill for current or
 * selected state, duotone for empty states, bold for check marks and the
 * loading notch.
 * Add a name here before using it in <Icon>.
 */
export const icons = /** @type {const} */ ({
  "arrow-down": ["regular"],
  "arrow-left": ["regular"],
  "arrow-right": ["regular"],
  "arrow-square-out": ["regular"],
  "arrow-up": ["regular"],
  "arrow-up-right": ["regular"],
  article: ["regular"],
  "arrows-clockwise": ["regular"],
  bell: ["regular"],
  "book-open": ["regular"],
  "book-open-text": ["regular"],
  books: ["regular", "fill", "duotone"],
  "calendar-blank": ["regular", "duotone"],
  "calendar-check": ["regular", "duotone"],
  "calendar-dots": ["regular", "fill", "duotone"],
  "caret-down": ["regular"],
  "caret-left": ["regular"],
  "caret-right": ["regular"],
  "caret-up-down": ["regular"],
  "chart-bar-horizontal": ["regular"],
  "chalkboard-teacher": ["regular"],
  chats: ["regular"],
  check: ["regular", "bold"],
  "check-circle": ["regular", "fill"],
  circle: ["regular"],
  "circle-notch": ["bold"],
  "clipboard-text": ["regular", "fill", "duotone"],
  clock: ["regular"],
  "clock-countdown": ["regular", "fill"],
  "download-simple": ["regular"],
  file: ["regular"],
  "file-audio": ["regular"],
  "file-code": ["regular"],
  "file-doc": ["regular"],
  "file-image": ["regular"],
  "file-pdf": ["regular"],
  "file-ppt": ["regular"],
  "file-text": ["regular"],
  "file-video": ["regular"],
  "file-xls": ["regular"],
  "file-zip": ["regular"],
  "cloud-slash": ["regular", "duotone"],
  columns: ["regular"],
  command: ["regular"],
  desktop: ["regular"],
  "door-open": ["regular"],
  "dots-three": ["regular"],
  flag: ["regular", "fill"],
  "folder-simple": ["regular"],
  "graduation-cap": ["regular", "fill", "duotone"],
  info: ["regular"],
  keyboard: ["regular"],
  "link-simple": ["regular"],
  "list-bullets": ["regular"],
  "list-checks": ["regular"],
  "list-numbers": ["regular"],
  "magnifying-glass": ["regular", "duotone"],
  "map-pin": ["regular"],
  megaphone: ["regular", "duotone"],
  minus: ["regular"],
  moon: ["regular"],
  "plugs-connected": ["regular"],
  "seal-check": ["regular", "fill"],
  "sidebar-simple": ["regular"],
  "sign-out": ["regular"],
  "squares-four": ["regular"],
  sun: ["regular"],
  "sun-horizon": ["regular", "fill"],
  "trend-down": ["regular"],
  "trend-up": ["regular"],
  "user-check": ["regular", "fill", "duotone"],
  "user-circle": ["regular"],
  "users-three": ["regular"],
  warning: ["regular", "fill", "duotone"],
  "warning-circle": ["regular", "fill"],
  x: ["regular"],
  "x-circle": ["regular"],
});

const require = createRequire(import.meta.url);
// The package exports no package.json, so step up from its entry point.
const assets = join(
  dirname(dirname(require.resolve("@phosphor-icons/core"))),
  "assets",
);

/**
 * Inner SVG markup (paths only) for one icon weight.
 * @param {string} name
 * @param {string} weight
 */
function geometry(name, weight) {
  const file = weight === "regular" ? name : `${name}-${weight}`;
  const svg = readFileSync(join(assets, weight, `${file}.svg`), "utf8");
  return svg.slice(svg.indexOf(">") + 1, svg.lastIndexOf("</svg>")).trim();
}

/**
 * Serves `virtual:phosphor-icons`: the registered geometry from the official
 * @phosphor-icons/core assets, inlined at build time so no icon font, runtime
 * fetch, or framework port is needed in the Tauri webview.
 * @returns {import("vite").Plugin}
 */
export function phosphorIcons() {
  const id = "virtual:phosphor-icons";
  return {
    name: "mia-phosphor-icons",
    resolveId(source) {
      if (source === id) return "\0" + id;
    },
    load(source) {
      if (source !== "\0" + id) return;
      const table = Object.fromEntries(
        Object.entries(icons).map(([name, weights]) => [
          name,
          Object.fromEntries(
            weights.map((weight) => [weight, geometry(name, weight)]),
          ),
        ]),
      );
      return "export default " + JSON.stringify(table);
    },
  };
}
