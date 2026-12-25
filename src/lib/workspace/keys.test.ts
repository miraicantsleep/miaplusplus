import { describe, expect, it } from "vitest";
import { isTyping, pageShortcut } from "./keys";

/** A key press on an element with this tag, inside `within` if given. */
function press(
  options: Partial<KeyboardEvent> & {
    tag?: string;
    editable?: boolean;
    within?: string;
  } = {},
): KeyboardEvent {
  const { tag = "BODY", editable = false, within, ...event } = options;
  return {
    defaultPrevented: false,
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    target: {
      tagName: tag,
      isContentEditable: editable,
      closest: (selector: string) =>
        within && selector.includes(within) ? {} : null,
    },
    ...event,
  } as unknown as KeyboardEvent;
}

const free = { overlayOpen: false, keyLeader: false };

describe("isTyping", () => {
  it("is true in a field, an editable block, a dialog or a menu", () => {
    for (const tag of ["INPUT", "TEXTAREA", "SELECT"])
      expect(isTyping(press({ tag }))).toBe(true);
    expect(isTyping(press({ editable: true }))).toBe(true);
    for (const within of ["dialog", "menu", "listbox"])
      expect(isTyping(press({ within }))).toBe(true);
  });
  it("is false on the page and on its buttons", () => {
    expect(isTyping(press())).toBe(false);
    expect(isTyping(press({ tag: "BUTTON" }))).toBe(false);
  });
});

describe("pageShortcut", () => {
  it("lets a plain key on the page through", () => {
    expect(pageShortcut(press(), free)).toBe(true);
    expect(pageShortcut(press({ tag: "BUTTON" }), free)).toBe(true);
  });
  it("leaves keys alone while something is open over the page", () => {
    expect(pageShortcut(press(), { ...free, overlayOpen: true })).toBe(false);
  });
  it("leaves the letter after G to the go-to shortcut", () => {
    expect(pageShortcut(press(), { ...free, keyLeader: true })).toBe(false);
  });
  it("never takes a browser shortcut or a key already handled", () => {
    for (const held of ["ctrlKey", "metaKey", "altKey", "defaultPrevented"])
      expect(pageShortcut(press({ [held]: true }), free)).toBe(false);
  });
  it("never takes what is being typed", () => {
    expect(pageShortcut(press({ tag: "INPUT" }), free)).toBe(false);
  });
});
