/** Key reused from the earlier close-to-tray switch so existing settings carry over. */
export const RUN_IN_BACKGROUND_KEY = "mia-tray";
export const BACKGROUND_SETUP_DONE_KEY = "mia-background-setup-done";
/** How often desktop background mode refreshes stale classes, deadlines and materials. */
export const DESKTOP_BACKGROUND_SYNC_INTERVAL_MS = 30 * 60_000;

export type StorageLike = Pick<Storage, "getItem" | "setItem">;

export function readRunInBackgroundPref(
  storage: StorageLike | null = defaultStorage(),
): boolean {
  try {
    const raw = storage?.getItem(RUN_IN_BACKGROUND_KEY);
    if (raw === "false") return false;
    if (raw === "true") return true;
  } catch {
    // Keep default when storage is unavailable.
  }
  return true;
}

export function writeRunInBackgroundPref(
  enabled: boolean,
  storage: StorageLike | null = defaultStorage(),
): boolean {
  try {
    storage?.setItem(RUN_IN_BACKGROUND_KEY, String(enabled));
    return true;
  } catch {
    return false;
  }
}

export function readBackgroundSetupDone(
  storage: StorageLike | null = defaultStorage(),
): boolean {
  try {
    return storage?.getItem(BACKGROUND_SETUP_DONE_KEY) === "true";
  } catch {
    return true;
  }
}

export function writeBackgroundSetupDone(
  storage: StorageLike | null = defaultStorage(),
): boolean {
  try {
    storage?.setItem(BACKGROUND_SETUP_DONE_KEY, "true");
    return true;
  } catch {
    return false;
  }
}

export function shouldShowBackgroundSetup(options: {
  native: boolean;
  demo: boolean;
  android: boolean;
  signedIn: boolean;
  loaded: boolean;
  setupDone: boolean;
  autostartEnabled: boolean;
}): boolean {
  return (
    options.native &&
    !options.demo &&
    !options.android &&
    options.signedIn &&
    options.loaded &&
    !options.setupDone &&
    !options.autostartEnabled
  );
}

export function shouldRunDesktopBackgroundSync(options: {
  online: boolean;
  canRefresh: boolean;
  lastUpdatedAt: number | null;
  now: number;
  intervalMs?: number;
}): boolean {
  if (!options.online || !options.canRefresh) return false;
  const interval = options.intervalMs ?? DESKTOP_BACKGROUND_SYNC_INTERVAL_MS;
  if (options.lastUpdatedAt === null) return true;
  return options.now - options.lastUpdatedAt >= interval;
}

function defaultStorage(): StorageLike | null {
  try {
    return typeof localStorage === "undefined" ? null : localStorage;
  } catch {
    return null;
  }
}
