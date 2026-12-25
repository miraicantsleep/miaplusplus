import { describe, expect, it } from "vitest";
import { localizeMessage } from "./messages";

/**
 * The native side answers with ready-made English sentences, and the app
 * shows them translated. This reads them from its source, so a new one
 * cannot reach a student without an Indonesian text.
 */
const sources = import.meta.glob<string>("/src-tauri/src/**/*.rs", {
  query: "?raw",
  import: "default",
  eager: true,
});

/** Failures the app keeps to itself or puts in words of its own. */
const unseen = [
  "android_background.rs",
  "android_update.rs",
  "opener.rs",
  "release_feed.rs",
  "snapshot.rs",
  "updates.rs",
];
const internal = [
  "Untrusted caller",
  "Invalid user agent.",
  "Could not load snapshot.",
  "Could not save snapshot.",
  "Corrupted snapshot key.",
  "Could not generate snapshot key.",
  "Wi-Fi location is only used on Linux.",
  "System location is only used on macOS.",
];

/** Sentences, and anything handed on as an error, without the test code. */
function answers(source: string) {
  const code = source.split(/^#\[cfg\(test\)\]\nmod /m)[0];
  const text = String.raw`"((?:[^"\\]|\\[\s\S])+)"`;
  const patterns = [
    new RegExp(String.raw`(?:Err|ok_or)\(\s*${text}`, "g"),
    new RegExp(String.raw`map_err\(\|_\|\s*${text}`, "g"),
    /"([A-Z][^"\\]* (?:[^"\\]|\\[\s\S])*[.?!])"/g,
  ];
  return patterns.flatMap((pattern) =>
    [...code.matchAll(pattern)].map((match) =>
      match[1].replace(/\\\n\s*/g, ""),
    ),
  );
}

describe("what the native side says", () => {
  const files = Object.entries(sources).filter(
    ([path]) => !unseen.some((name) => path.endsWith(`/${name}`)),
  );
  const sentences = [
    ...new Set(files.flatMap(([, source]) => answers(source))),
  ].filter((sentence) => !internal.includes(sentence));

  it("is read from the source", () => {
    expect(sentences).toContain("The sign-in window closed.");
    expect(sentences.length).toBeGreaterThan(80);
  });

  it("has an Indonesian text", () => {
    const missing = sentences.filter((sentence) => {
      const filled = sentence.replace(/\{\w*\}/g, "503");
      return localizeMessage("id", filled) === filled;
    });
    expect(missing).toEqual([]);
  });
});
