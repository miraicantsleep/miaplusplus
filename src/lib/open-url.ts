import { invoke, isTauri } from "@tauri-apps/api/core";

/**
 * Opens an external URL in the user's default browser. On Linux AppImages,
 * `desktop_open_url` strips `$APPDIR`-rooted environment overrides so
 * `xdg-open` resolves the host's configured default browser instead of
 * falling back to another browser.
 */
export async function openExternalUrl(url: string): Promise<void> {
  if (!isTauri()) return;
  await invoke("desktop_open_url", { url });
}
