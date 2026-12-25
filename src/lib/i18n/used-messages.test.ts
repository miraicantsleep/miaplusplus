import { expect, it } from "vitest";
import { indonesian } from "./messages";

/** Everything a text can come from: the pages, their rules, native code. */
const sources = import.meta.glob<string>(
  [
    "/src/**/*.{ts,svelte}",
    "/src-tauri/src/**/*.rs",
    "/src-tauri/gen/android/app/src/main/java/**/*.kt",
    "!/src/**/*.test.ts",
    "!/src/lib/i18n/messages.ts",
  ],
  { query: "?raw", import: "default", eager: true },
);

/** Written by SvelteKit, for the error page. */
const elsewhere = ["Internal Error"];

/** Without the escapes and line breaks that only the source needs. */
const plain = (text: string) =>
  text
    .replace(/\\\r?\n\s*/g, "")
    .replace(/\\(["'])/g, "$1")
    .replace(/\s+/g, " ");

it("keeps no text that nothing shows any more", () => {
  const code = plain(Object.values(sources).join("\n"));
  // A part that changes can be filled in where the sentence is made, under
  // another name or none: "HTTP {status}" is "HTTP {}" in Rust.
  const filled = code.replace(/\$?\{[^{}]*\}/g, "{}");
  const unused = Object.keys(indonesian).filter((message) => {
    const text = plain(message);
    const open = text.replace(/\{\w+\}/g, "{}");
    return !['"', "'", "`"].some(
      (quote) =>
        code.includes(quote + text + quote) ||
        filled.includes(quote + open + quote),
    );
  });
  expect(unused.filter((message) => !elsewhere.includes(message))).toEqual([]);
});
