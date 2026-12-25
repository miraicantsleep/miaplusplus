import { readFileSync, writeFileSync } from "node:fs";
import process from "node:process";

/*
  The app's version is written in four files: package.json (About shows it),
  tauri.conf.json (the installers and update checks use it), and Cargo.toml
  with its lock file (the updater's user agent). This writes one version into
  all of them and changes nothing else, or checks that they agree:

    bun run version 0.1.0-alpha.9
    bun run version --check
*/
const usage =
  "Usage: bun run version <version, such as 0.1.0-alpha.9>\n" +
  "       bun run version --check";

// The version is the second group. JSON is matched at the top level's indent,
// Cargo.toml inside [package] only, and the lock file at the app's own entry.
const places = {
  "package.json": /^( {2}"version": ")([^"]+)(")/m,
  "src-tauri/tauri.conf.json": /^( {2}"version": ")([^"]+)(")/m,
  "src-tauri/Cargo.toml":
    /^(\[package\]\n(?:(?!\[).*\n)*?version = ")([^"]+)(")/m,
  "src-tauri/Cargo.lock": /^(name = "miaplusplus"\nversion = ")([^"]+)(")/m,
};

// What release.yml accepts after the tag's "v".
const release = /^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?(\+[0-9A-Za-z.-]+)?$/;

/** @param {string} message @returns {never} */
function fail(message) {
  console.error(message);
  process.exit(1);
}

const [argument, ...rest] = process.argv.slice(2);
if (rest.length || (argument !== "--check" && !release.test(argument ?? "")))
  fail(usage);

// Everything is read before anything is written, so a file that cannot be
// changed leaves the others as they were.
const files = Object.entries(places).map(([path, place]) => {
  const text = readFileSync(path, "utf8");
  const version = text.match(place)?.[2];
  if (!version) fail(`${path}: the app's version is not where it should be.`);
  return { path, place, text, version };
});

if (argument === "--check") {
  if (files.some(({ version }) => version !== files[0].version))
    fail(
      "These versions differ. Set them together with bun run version <version>.\n" +
        files.map(({ path, version }) => `  ${path}  ${version}`).join("\n"),
    );
  console.log(`${files[0].version} in all ${files.length} files.`);
} else {
  for (const { path, place, text } of files)
    writeFileSync(
      path,
      text.replace(
        place,
        (_, before, _old, after) => before + argument + after,
      ),
    );
  console.log(`${argument} written to ${files.map((f) => f.path).join(", ")}.`);
}
