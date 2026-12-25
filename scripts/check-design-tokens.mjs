import { readFileSync, readdirSync } from "node:fs";
import assert from "node:assert/strict";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import {
  courseChroma,
  courseHues,
} from "../src/lib/components/course/palette.ts";

/*
  Verifies WCAG 2.2 AA contrast for the MIA++ token pairs in light, dark and
  both high-contrast variants: 4.5:1 for text, 3:1 for boundaries and marks.
*/
const css = readFileSync(
  new URL("../src/lib/styles/tokens.css", import.meta.url),
  "utf8",
);
const hues = courseHues;
const chromaScale = courseChroma;

const block = (source, selector) => {
  const match = source.match(
    new RegExp(selector.replace(/[[\]"]/g, "\\$&") + "\\s*\\{([^}]+)\\}"),
  );
  assert.ok(match, `missing ${selector} block`);
  return match[1];
};
const colours = (text) =>
  Object.fromEntries(
    [
      ...text.matchAll(
        /(--[\w-]+):\s*(#[\da-f]{3,8}\b|oklch\(\s*[\d.]+%?\s+[\d.]+\s+[\d.]+\s*\))/gi,
      ),
    ].map((m) => [m[1], m[2]]),
  );
const numbers = (text) =>
  Object.fromEntries(
    [...text.matchAll(/(--c[feis]-[lc]):\s*([\d.]+)\s*;/g)].map((m) => [
      m[1],
      Number(m[2]),
    ]),
  );
const theme = (text) => ({ ...colours(text), ...numbers(text) });

const light = theme(block(css, ":root"));
const dark = { ...light, ...theme(block(css, ':root[data-theme="dark"]')) };
const more = css.slice(css.indexOf("@media (prefers-contrast: more)"));
const highLight = { ...light, ...theme(block(more, ":root")) };
const highDark = { ...dark, ...theme(block(more, ':root[data-theme="dark"]')) };

const clamp = (x) => Math.min(1, Math.max(0, x));
function linearRgb(value) {
  if (value.startsWith("#")) {
    let hex = value.slice(1);
    if (hex.length === 3) hex = [...hex].map((c) => c + c).join("");
    return hex
      .slice(0, 6)
      .match(/../g)
      .map((x) => parseInt(x, 16) / 255)
      .map((x) => (x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4));
  }
  const [l, c, h] = value.slice(6, -1).trim().split(/\s+/).map(parseFloat);
  const a = c * Math.cos((h * Math.PI) / 180);
  const b = c * Math.sin((h * Math.PI) / 180);
  const L = (l + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const M = (l - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const S = (l - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return [
    4.0767416621 * L - 3.3077115913 * M + 0.2309699292 * S,
    -1.2684380046 * L + 2.6097574011 * M - 0.3413193965 * S,
    -0.0041960863 * L - 0.7034186147 * M + 1.707614701 * S,
  ].map(clamp);
}
const luminance = (value) => {
  const [r, g, b] = linearRgb(value);
  return r * 0.2126 + g * 0.7152 + b * 0.0722;
};
const contrast = (a, b) =>
  (Math.max(luminance(a), luminance(b)) + 0.05) /
  (Math.min(luminance(a), luminance(b)) + 0.05);

let checks = 0;
function check(name, label, fg, bg, minimum) {
  assert.ok(fg && bg, `${name}: ${label} is missing a colour`);
  const ratio = contrast(fg, bg);
  checks++;
  assert.ok(
    ratio >= minimum,
    `${name}: ${label} is ${ratio.toFixed(2)}:1, needs ${minimum}:1`,
  );
  return ratio;
}

for (const [name, t] of Object.entries({ light, dark, highLight, highDark })) {
  const pair = (fg, bg, minimum, label = `${fg} on ${bg}`) =>
    check(name, label, t[fg], t[bg], minimum);

  for (const bg of [
    "--bg",
    "--bg-sidebar",
    "--surface",
    "--surface-2",
    "--hover",
    "--active",
    "--accent-soft",
  ])
    for (const fg of ["--fg", "--fg-muted"]) pair(fg, bg, 4.5);
  for (const bg of ["--bg", "--surface", "--surface-2", "--accent-soft"])
    pair("--accent-ink", bg, 4.5);
  pair("--accent-on", "--accent", 4.5, "accent labels");
  pair("--primary-on", "--primary", 4.5, "primary buttons");
  pair("--primary-on", "--primary-hover", 4.5, "hovered primary buttons");
  pair("--danger-on", "--danger", 4.5, "danger buttons");
  for (const tone of ["--danger", "--warning", "--success"]) {
    pair(tone, `${tone}-soft`, 4.5);
    pair(tone, "--surface", 4.5);
    pair(tone, "--surface-2", 4.5);
  }
  for (const bg of ["--bg", "--surface", "--bg-sidebar"]) {
    pair("--control-edge", bg, 3, `control edge on ${bg}`);
    pair("--ring", bg, 3, `focus ring on ${bg}`);
    pair("--accent", bg, 3, `now line on ${bg}`);
  }

  // Course lines: text on the tint, the tag, and marks on the page.
  hues.forEach((hue, index) => {
    const scale = chromaScale[index];
    const tone = (l, c) => `oklch(${t[l]} ${t[c] * scale} ${hue})`;
    const fill = tone("--cf-l", "--cf-c");
    const ink = tone("--ci-l", "--ci-c");
    const solid = tone("--cs-l", "--cs-c");
    const edge = tone("--ce-l", "--ce-c");
    check(name, `course ${hue} ink on fill`, ink, fill, 4.5);
    check(name, `text on course ${hue} fill`, t["--fg"], fill, 4.5);
    check(name, `course ${hue} ink on surface`, ink, t["--surface"], 4.5);
    check(name, `course ${hue} tag text`, t["--cs-on"], solid, 4.5);
    check(name, `course ${hue} mark on surface`, solid, t["--surface"], 3);
    if (name.startsWith("high"))
      check(name, `course ${hue} edge on surface`, edge, t["--surface"], 3);
  });
}

/*
  Styles that Safari 16, the oldest the app runs on, draws wrong although it
  accepts them: a mix with a transparent colour turns to another hue in oklch,
  and a box clipped one way only shows nothing that is in it.
*/
const src = fileURLToPath(new URL("../src/", import.meta.url));
const refused = [
  [/color-mix\(\s*in oklch/, "mix colours in oklab"],
  [/overflow-[xy]:\s*clip/, "clip a box both ways, or with a clip-path"],
];
for (const name of readdirSync(src, { recursive: true })) {
  if (!/\.(svelte|css)$/.test(name)) continue;
  const styles = readFileSync(join(src, name), "utf8").replace(
    /\/\*[\s\S]*?\*\//g,
    "",
  );
  for (const [pattern, instead] of refused)
    assert.ok(!pattern.test(styles), `src/${name}: ${instead}`);
}

console.log(
  `Design tokens pass ${checks} contrast checks in light, dark and high-contrast themes.`,
);
