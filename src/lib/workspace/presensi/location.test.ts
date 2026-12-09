import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  currentPosition,
  type Fix,
  searchMs,
  settleMs,
  systemDenied,
} from "./location";

type Step =
  | { at: number; fix: [latitude: number, longitude: number, accuracy: number] }
  | { at: number; error: 1 | 2 | 3 };

/** A fake device that replays readings for each watch, by accuracy mode. */
function device(precise: Step[], coarse: Step[] = []) {
  const watches: { options?: PositionOptions; cleared: boolean }[] = [];
  const geolocation = {
    watchPosition(
      success: PositionCallback,
      failure: PositionErrorCallback,
      options?: PositionOptions,
    ) {
      const watch = { options, cleared: false };
      watches.push(watch);
      for (const step of options?.enableHighAccuracy ? precise : coarse)
        setTimeout(() => {
          if (watch.cleared) return;
          if ("fix" in step) {
            const [latitude, longitude, accuracy] = step.fix;
            success({
              coords: { latitude, longitude, accuracy },
            } as GeolocationPosition);
          } else failure({ code: step.error } as GeolocationPositionError);
        }, step.at);
      return watches.length;
    },
    clearWatch(id: number) {
      watches[id - 1].cleared = true;
    },
  } as unknown as Geolocation;
  return { geolocation, watches };
}

// Readings and timings as GeoClue gave them, through Firefox, on a Linux
// machine in Teknik Informatika ITS.
const ipGuess: [number, number, number] = [-7.26287, 112.784, 25_000];
const wifiFix: [number, number, number] = [-7.279614, 112.797489, 92];

describe("current position", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it("waits past an IP guess for the Wi-Fi fix that follows it", async () => {
    const { geolocation, watches } = device([
      { at: 1_026, fix: ipGuess },
      { at: 6_057, fix: wifiFix },
    ]);
    const result = currentPosition(geolocation, undefined);
    await vi.advanceTimersByTimeAsync(6_057);
    expect(await result).toEqual({
      ok: true,
      position: { latitude: -7.279614, longitude: 112.797489 },
      approximate: false,
    });
    expect(watches.every((watch) => watch.cleared)).toBe(true);
  });

  it("stops at the first fix when it is already precise", async () => {
    const { geolocation } = device([{ at: 500, fix: wifiFix }]);
    const result = currentPosition(geolocation, undefined);
    await vi.advanceTimersByTimeAsync(500);
    expect((await result).ok).toBe(true);
  });

  it("keeps the best rough fix when nothing better arrives in time", async () => {
    const { geolocation } = device([
      { at: 1_000, fix: ipGuess },
      { at: 2_000, fix: [-7.27, 112.79, 1_500] },
    ]);
    const result = currentPosition(geolocation, undefined);
    await vi.advanceTimersByTimeAsync(1_000 + settleMs);
    expect(await result).toEqual({
      ok: true,
      position: { latitude: -7.27, longitude: 112.79 },
      approximate: true,
    });
  });

  it("does not let a later error drop a fix it already has", async () => {
    const { geolocation } = device([
      { at: 1_000, fix: ipGuess },
      { at: 2_000, error: 2 },
    ]);
    const result = currentPosition(geolocation, undefined);
    await vi.advanceTimersByTimeAsync(1_000 + settleMs);
    expect((await result).ok).toBe(true);
  });

  it("stops at once when location is refused", async () => {
    const { geolocation, watches } = device([{ at: 100, error: 1 }]);
    const result = currentPosition(geolocation, undefined);
    await vi.advanceTimersByTimeAsync(100);
    expect(await result).toEqual({ ok: false, problem: "denied" });
    expect(watches).toHaveLength(1);
  });

  it("falls back to a coarse reading when the precise search fails", async () => {
    const { geolocation, watches } = device(
      [{ at: 300, error: 2 }],
      [{ at: 300, fix: wifiFix }],
    );
    const result = currentPosition(geolocation, undefined);
    await vi.advanceTimersByTimeAsync(600);
    expect((await result).ok).toBe(true);
    expect(watches[1].options).toMatchObject({ enableHighAccuracy: false });
  });

  it("reports a timeout when no reading ever arrives", async () => {
    const { geolocation } = device([]);
    const result = currentPosition(geolocation, undefined);
    await vi.advanceTimersByTimeAsync(searchMs);
    expect(await result).toEqual({ ok: false, problem: "timeout" });
  });

  it("does not ask the webview when the system refuses location (Android)", async () => {
    const { geolocation, watches } = device([{ at: 100, fix: wifiFix }]);
    const result = await currentPosition(
      geolocation,
      undefined,
      async () => false,
    );
    expect(result).toEqual({ ok: false, problem: "denied" });
    expect(watches).toHaveLength(0);
  });

  it("reads the webview once the system allows location (Android)", async () => {
    const { geolocation, watches } = device([{ at: 100, fix: wifiFix }]);
    const result = currentPosition(geolocation, undefined, async () => true);
    await vi.advanceTimersByTimeAsync(100);
    expect((await result).ok).toBe(true);
    expect(watches).toHaveLength(1);
  });

  it("reports a device without location support", async () => {
    expect(await currentPosition(undefined, undefined)).toEqual({
      ok: false,
      problem: "unsupported",
    });
  });

  describe("with nearby Wi-Fi", () => {
    // beaconDB's answer for the same machine, through the backend.
    const lookup: Fix = {
      latitude: -7.27962,
      longitude: 112.797496,
      accuracy: 86,
    };
    const wifi = (
      at: number,
      fix: Fix | null = lookup,
      reason = "Your location could not be found from nearby Wi-Fi.",
    ) =>
      vi.fn(
        () =>
          new Promise<Fix>((resolve, reject) =>
            setTimeout(() => (fix ? resolve(fix) : reject(reason)), at),
          ),
      );

    it("ends the search when the Wi-Fi fix beats the webview's IP guess", async () => {
      const { geolocation, watches } = device([{ at: 500, fix: ipGuess }]);
      const result = currentPosition(geolocation, wifi(970));
      await vi.advanceTimersByTimeAsync(970);
      expect(await result).toEqual({
        ok: true,
        position: { latitude: -7.27962, longitude: 112.797496 },
        approximate: false,
      });
      expect(watches.every((watch) => watch.cleared)).toBe(true);
    });

    it("waits for the Wi-Fi fix when the webview gives up", async () => {
      const { geolocation } = device(
        [{ at: 100, error: 2 }],
        [{ at: 100, error: 2 }],
      );
      const result = currentPosition(geolocation, wifi(970));
      await vi.advanceTimersByTimeAsync(970);
      expect((await result).ok).toBe(true);
    });

    it("reports a refusal from the system source as not allowed", async () => {
      const result = currentPosition(undefined, wifi(300, null, systemDenied));
      await vi.advanceTimersByTimeAsync(300);
      expect(await result).toEqual({ ok: false, problem: "denied" });
    });

    it("waits past the search limit for the system source, which keeps its own", async () => {
      // macOS: the first-run "Allow location" prompt can outlast the search.
      const result = currentPosition(undefined, wifi(searchMs + 30_000));
      await vi.advanceTimersByTimeAsync(searchMs + 30_000);
      expect((await result).ok).toBe(true);
    });

    it("works without a webview location at all", async () => {
      const result = currentPosition(undefined, wifi(970));
      await vi.advanceTimersByTimeAsync(970);
      expect((await result).ok).toBe(true);
    });

    it("keeps the webview's fix when the lookup fails", async () => {
      const { geolocation } = device([{ at: 1_000, fix: ipGuess }]);
      const result = currentPosition(geolocation, wifi(300, null));
      await vi.advanceTimersByTimeAsync(1_000 + settleMs);
      expect(await result).toEqual({
        ok: true,
        position: { latitude: -7.26287, longitude: 112.784 },
        approximate: true,
      });
    });

    it("waits for the Wi-Fi fix even when the webview refuses (e.g. no GeoClue agent)", async () => {
      const { geolocation, watches } = device([{ at: 100, error: 1 }]);
      const result = currentPosition(geolocation, wifi(970));
      await vi.advanceTimersByTimeAsync(970);
      expect(await result).toEqual({
        ok: true,
        position: { latitude: -7.27962, longitude: 112.797496 },
        approximate: false,
      });
      // Does not retry coarse geolocation after a refusal.
      expect(watches).toHaveLength(1);
    });

    it("surfaces the Wi-Fi error detail when both GeoClue refusal and Wi-Fi fail", async () => {
      const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
      const { geolocation } = device([{ at: 100, error: 1 }]);
      const result = currentPosition(
        geolocation,
        wifi(
          300,
          null,
          "Nearby Wi-Fi networks are not in the location database yet.",
        ),
      );
      await vi.advanceTimersByTimeAsync(300);
      expect(await result).toEqual({
        ok: false,
        problem: "unavailable",
        detail: "Nearby Wi-Fi networks are not in the location database yet.",
      });
      warn.mockRestore();
    });

    it("reports a timeout if GeoClue refuses and the Wi-Fi lookup never answers", async () => {
      const { geolocation } = device([{ at: 100, error: 1 }]);
      const never = vi.fn(() => new Promise<Fix>(() => {}));
      const result = currentPosition(geolocation, never);
      await vi.advanceTimersByTimeAsync(searchMs);
      expect(await result).toEqual({ ok: false, problem: "timeout" });
    });

    it("reports the location unavailable with detail when neither source answers", async () => {
      const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
      const result = currentPosition(undefined, wifi(300, null));
      await vi.advanceTimersByTimeAsync(300);
      expect(await result).toEqual({
        ok: false,
        problem: "unavailable",
        detail: "Your location could not be found from nearby Wi-Fi.",
      });
      warn.mockRestore();
    });
  });
});

describe("on Android", () => {
  afterEach(() => vi.unstubAllGlobals());

  it("locates through the WebView and points a refusal at Android's settings", async () => {
    vi.stubGlobal("navigator", {
      userAgent:
        "Mozilla/5.0 (Linux; Android 15; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/131.0 Mobile Safari/537.36",
    });
    vi.stubGlobal("isTauri", true);
    vi.resetModules();
    const location = await import("./location");
    expect(location.wifiLookup).toBe(false);
    expect(location.systemLookup).toBe(false);
    expect(location.permissionLookup).toBe(true);
    expect(location.locationMessages.denied).toContain(
      "Settings › Apps › MIA++ › Permissions",
    );
  });
});
