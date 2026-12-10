import { describe, expect, it } from "vitest";
import {
  BACKGROUND_SETUP_DONE_KEY,
  DESKTOP_BACKGROUND_SYNC_INTERVAL_MS,
  RUN_IN_BACKGROUND_KEY,
  readBackgroundSetupDone,
  readRunInBackgroundPref,
  shouldRunDesktopBackgroundSync,
  shouldShowBackgroundSetup,
  writeBackgroundSetupDone,
  writeRunInBackgroundPref,
  type StorageLike,
} from "./background";

function memoryStorage(initial: Record<string, string> = {}): StorageLike {
  const map = new Map(Object.entries(initial));
  return {
    getItem: (key) => map.get(key) ?? null,
    setItem: (key, value) => {
      map.set(key, value);
    },
  };
}

function failingStorage(): StorageLike {
  return {
    getItem: () => {
      throw new Error("storage blocked");
    },
    setItem: () => {
      throw new Error("storage blocked");
    },
  };
}

describe("background preferences", () => {
  it("defaults run-in-background to true and persists updates", () => {
    const storage = memoryStorage();
    expect(readRunInBackgroundPref(storage)).toBe(true);

    expect(writeRunInBackgroundPref(false, storage)).toBe(true);
    expect(storage.getItem(RUN_IN_BACKGROUND_KEY)).toBe("false");
    expect(readRunInBackgroundPref(storage)).toBe(false);

    expect(writeRunInBackgroundPref(true, storage)).toBe(true);
    expect(readRunInBackgroundPref(storage)).toBe(true);
  });

  it("handles unavailable storage without throwing", () => {
    const broken = failingStorage();
    expect(readRunInBackgroundPref(broken)).toBe(true);
    expect(writeRunInBackgroundPref(false, broken)).toBe(false);
    expect(readBackgroundSetupDone(broken)).toBe(true);
    expect(writeBackgroundSetupDone(broken)).toBe(false);
  });

  it("tracks first-run setup completion", () => {
    const storage = memoryStorage();
    expect(readBackgroundSetupDone(storage)).toBe(false);
    expect(writeBackgroundSetupDone(storage)).toBe(true);
    expect(storage.getItem(BACKGROUND_SETUP_DONE_KEY)).toBe("true");
    expect(readBackgroundSetupDone(storage)).toBe(true);
  });
});

describe("shouldShowBackgroundSetup", () => {
  const base = {
    native: true,
    demo: false,
    android: false,
    signedIn: true,
    loaded: true,
    setupDone: false,
    autostartEnabled: false,
  };

  it("returns true on first signed-in desktop launch", () => {
    expect(shouldShowBackgroundSetup(base)).toBe(true);
  });

  it("skips when already completed, on Android, in demo, or autostart already active", () => {
    expect(shouldShowBackgroundSetup({ ...base, setupDone: true })).toBe(false);
    expect(shouldShowBackgroundSetup({ ...base, android: true })).toBe(false);
    expect(shouldShowBackgroundSetup({ ...base, demo: true })).toBe(false);
    expect(shouldShowBackgroundSetup({ ...base, native: false })).toBe(false);
    expect(shouldShowBackgroundSetup({ ...base, signedIn: false })).toBe(false);
    expect(shouldShowBackgroundSetup({ ...base, loaded: false })).toBe(false);
    expect(shouldShowBackgroundSetup({ ...base, autostartEnabled: true })).toBe(
      false,
    );
  });
});

describe("shouldRunDesktopBackgroundSync", () => {
  const now = 1_700_000_000_000;

  it("skips while offline or unable to refresh", () => {
    expect(
      shouldRunDesktopBackgroundSync({
        online: false,
        canRefresh: true,
        lastUpdatedAt: null,
        now,
      }),
    ).toBe(false);
    expect(
      shouldRunDesktopBackgroundSync({
        online: true,
        canRefresh: false,
        lastUpdatedAt: null,
        now,
      }),
    ).toBe(false);
  });

  it("runs when data is missing or older than the sync interval", () => {
    expect(
      shouldRunDesktopBackgroundSync({
        online: true,
        canRefresh: true,
        lastUpdatedAt: null,
        now,
      }),
    ).toBe(true);
    expect(
      shouldRunDesktopBackgroundSync({
        online: true,
        canRefresh: true,
        lastUpdatedAt: now - DESKTOP_BACKGROUND_SYNC_INTERVAL_MS + 1,
        now,
      }),
    ).toBe(false);
    expect(
      shouldRunDesktopBackgroundSync({
        online: true,
        canRefresh: true,
        lastUpdatedAt: now - DESKTOP_BACKGROUND_SYNC_INTERVAL_MS,
        now,
      }),
    ).toBe(true);
  });
});
