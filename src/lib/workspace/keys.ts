/** Whether keys go to a text field, a menu or a dialog instead of the page. */
export function isTyping(event: Pick<KeyboardEvent, "target">): boolean {
  const target = event.target as HTMLElement | null;
  if (!target) return false;
  return (
    target.isContentEditable ||
    ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName) ||
    target.closest("[role='dialog'], [role='menu'], [role='listbox']") !== null
  );
}

/**
 * Whether a page's own shortcut may act on this key: nothing is open over
 * the page, nobody is typing, and neither a browser shortcut nor a go-to
 * shortcut ("G", then a letter) is under way.
 */
export function pageShortcut(
  event: KeyboardEvent,
  workspace: { overlayOpen: boolean; keyLeader: boolean },
): boolean {
  return !(
    event.defaultPrevented ||
    event.ctrlKey ||
    event.metaKey ||
    event.altKey ||
    workspace.overlayOpen ||
    workspace.keyLeader ||
    isTyping(event)
  );
}

/**
 * Gives a page's search the focus after "Clear", whose button goes away with
 * what it cleared. Not on a phone, where that would bring up the keyboard.
 */
export function backToSearch(search: HTMLInputElement | undefined): void {
  if (matchMedia("(min-width: 48rem)").matches) search?.focus();
}

export function isMac(): boolean {
  return (
    typeof navigator !== "undefined" &&
    /Mac|iPhone|iPad/.test(navigator.userAgent)
  );
}

/** "⌘" on Apple platforms, "Ctrl" elsewhere. */
export function modKey(): string {
  return isMac() ? "⌘" : "Ctrl";
}
