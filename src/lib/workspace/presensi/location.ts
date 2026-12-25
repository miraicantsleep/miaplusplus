import { invoke, isTauri } from "@tauri-apps/api/core";
import type { Message } from "$lib/i18n/messages";

export type Position = { latitude: number; longitude: number };
export type LocationProblem =
  "denied" | "unavailable" | "timeout" | "unsupported";

const agent = typeof navigator === "undefined" ? "" : navigator.userAgent;
/** Windows, macOS and Android get the exact settings page; others a hint. */
const windows = /Windows/.test(agent);
const mac = /Macintosh/.test(agent);
const android = /Android/.test(agent);
/**
 * On desktop Linux the app also locates itself from nearby Wi-Fi, through
 * the backend (src-tauri/src/location.rs), because the webview's GeoClue
 * often has no agent to answer it or only an IP guess to give.
 */
export const wifiLookup =
  isTauri() && /Linux/.test(agent) && !/Android/.test(agent);
/**
 * On macOS, WKWebView refuses every location request, so the backend asks
 * Core Location instead and the webview is not asked at all.
 */
export const systemLookup =
  isTauri() && /Macintosh/.test(agent) && !/iPhone|iPad/.test(agent);
/**
 * On Android the app asks for the location permission itself before the
 * WebView looks: wry's own prompt asks again in a loop after a refusal.
 */
export const permissionLookup = isTauri() && /Android/.test(agent);
/** What the macOS backend rejects with when location is not allowed. */
export const systemDenied = "denied";

export const locationMessages: Record<LocationProblem, Message> = {
  denied: windows
    ? "MIA++ is not allowed to use your location. Allow it, and turn on location in Windows Settings › Privacy & security › Location."
    : mac
      ? "MIA++ is not allowed to use your location. Allow it in System Settings › Privacy & Security › Location Services."
      : android
        ? "MIA++ is not allowed to use your location. Allow it in Settings › Apps › MIA++ › Permissions, and turn on Location."
        : "MIA++ is not allowed to use your location. Allow it in your system settings, and turn on location.",
  unavailable: windows
    ? "Your location could not be found. Check that location is on in Windows Settings › Privacy & security › Location."
    : mac
      ? "Your location could not be found. Check that Location Services is on in System Settings › Privacy & Security."
      : android
        ? "Your location could not be found. Check that Location is on in quick settings."
        : "Your location could not be found. Check that location is on in your system settings.",
  timeout: "Finding your location took too long. Try again.",
  unsupported: "This device cannot share its location.",
};

/** What makes a rough place better: on Android the student may have allowed
 *  only an approximate one, which no amount of Wi-Fi improves. */
export const approximateHint: Message = android
  ? "Approximate. Turn on precise location in Settings › Apps › MIA++ › Permissions."
  : "Approximate. Turn on Wi-Fi for better accuracy.";

/** A fix this close is a Wi-Fi or GPS reading; nothing better is coming. */
export const preciseMetres = 200;
/** A fix this rough is an IP guess, not where the device is. */
export const approximateMetres = 1_000;
/** How long to look for a fix at all. */
export const searchMs = 20_000;
/**
 * Once there is a fix, how long a better one may take to arrive. GeoClue's
 * Wi-Fi fix came 5 s after its IP guess on a campus machine.
 */
export const settleMs = 10_000;

export type Fix = Position & { accuracy: number };
type Outcome =
  | { ok: true; position: Position; approximate: boolean }
  | { ok: false; problem: LocationProblem; detail?: string };

const fromWifi = () => invoke<Fix>("location_from_wifi");
const fromSystem = () => invoke<Fix>("location_from_system");
const androidAllows = () => invoke<boolean>("location_allowed");

function problem(error: GeolocationPositionError | undefined): LocationProblem {
  if (error?.code === 1) return "denied";
  if (error?.code === 2) return "unavailable";
  return "timeout";
}

/**
 * The device's position, as precise as it gets within a few seconds.
 *
 * The first reading is not always the best: on Linux, GeoClue answers with
 * an IP guess (kilometres off) and follows with a Wi-Fi fix seconds later.
 * So positions are watched, the most accurate one is kept, and the search
 * ends at a precise fix, a few seconds after the first fix, or at the limit.
 * If the precise search fails outright, a coarser one (which may be up to a
 * minute old) gets the remaining time, as MIA's own form does.
 *
 * A Wi-Fi source, when there is one, runs alongside and offers its fix
 * like any other reading.
 */
export async function currentPosition(
  geolocation: Geolocation | undefined = typeof navigator === "undefined" ||
  systemLookup
    ? undefined
    : navigator.geolocation,
  wifi: (() => Promise<Fix>) | undefined = wifiLookup
    ? fromWifi
    : systemLookup
      ? fromSystem
      : undefined,
  allowed: (() => Promise<boolean>) | undefined = permissionLookup
    ? androidAllows
    : undefined,
): Promise<Outcome> {
  if (!geolocation && !wifi) return { ok: false, problem: "unsupported" };
  if (allowed) {
    const answer = await allowed().catch(() => undefined);
    if (answer === undefined) return { ok: false, problem: "unavailable" };
    if (!answer) return { ok: false, problem: "denied" };
  }
  const deadline = Date.now() + searchMs;
  let best: Fix | undefined;
  /** The running watch's reaction to a new best fix. */
  let improved: ((first: boolean) => void) | undefined;

  function offer(fix: Fix) {
    const first = !best;
    if (!best || fix.accuracy < best.accuracy) best = fix;
    improved?.(first);
  }
  let wifiError: string | undefined;
  let wifiDenied = false;
  const wifiDone = wifi?.().then(
    ({ latitude, longitude, accuracy }) =>
      offer({ latitude, longitude, accuracy }),
    (reason) => {
      if (reason === systemDenied) {
        wifiDenied = true;
        return;
      }
      wifiError =
        typeof reason === "string" && reason.trim()
          ? reason.trim()
          : reason instanceof Error && reason.message.trim()
            ? reason.message.trim()
            : undefined;
      console.warn("[location] Wi-Fi lookup failed:", reason);
    },
  );

  const watch = (geolocation: Geolocation, options: PositionOptions) =>
    new Promise<GeolocationPositionError | undefined>((resolve) => {
      let done = false;
      let id: number | undefined;
      let timer = setTimeout(
        () => finish(),
        Math.max(0, deadline - Date.now()),
      );
      function finish(error?: GeolocationPositionError) {
        if (done) return;
        done = true;
        improved = undefined;
        clearTimeout(timer);
        if (id !== undefined) geolocation.clearWatch(id);
        resolve(error);
      }
      improved = (first) => {
        if (best!.accuracy <= preciseMetres) return finish();
        if (first) {
          clearTimeout(timer);
          timer = setTimeout(
            () => finish(),
            Math.max(0, Math.min(settleMs, deadline - Date.now())),
          );
        }
      };
      id = geolocation.watchPosition(
        ({ coords }) =>
          offer({
            latitude: coords.latitude,
            longitude: coords.longitude,
            accuracy: coords.accuracy,
          }),
        // A refusal ends the search; other errors only end it while there
        // is nothing to show, so a later fix can still replace a rough one.
        (error) => {
          if (error.code === 1 || !best) finish(error);
        },
        options,
      );
      if (done) geolocation.clearWatch(id);
    });

  let error: GeolocationPositionError | undefined;
  if (geolocation) {
    error = await watch(geolocation, {
      enableHighAccuracy: true,
      maximumAge: 0,
    });
    // Without a Wi-Fi fallback (Windows/macOS), a refusal ends the search at
    // once. On Linux, WebKitGTK/GeoClue often returns code 1 when no desktop
    // agent is running, so skip the coarse retry and let the Wi-Fi lookup win.
    if (error?.code === 1 && !wifiDone) return { ok: false, problem: "denied" };
    if (!best && error && error.code !== 1 && Date.now() < deadline)
      error = await watch(geolocation, {
        enableHighAccuracy: false,
        maximumAge: 60_000,
      });
  }
  // The webview gave up first (or refused without a GeoClue agent); the
  // Wi-Fi lookup may still answer in time. With no webview source (macOS),
  // the backend is the only one and keeps its own limits, which leave time
  // for the first-run "Allow location" prompt, so it is not cut short here.
  let wifiTimedOut = false;
  if (!best && wifiDone && !geolocation) await wifiDone;
  else if (!best && wifiDone) {
    const timedOut = Symbol();
    const settled = await Promise.race([
      wifiDone,
      new Promise<typeof timedOut>((resolve) =>
        setTimeout(() => resolve(timedOut), Math.max(0, deadline - Date.now())),
      ),
    ]);
    wifiTimedOut = settled === timedOut;
  }
  if (best) {
    const { latitude, longitude, accuracy } = best;
    return {
      ok: true,
      position: { latitude, longitude },
      approximate: accuracy > approximateMetres,
    };
  }
  if (wifiDenied) return { ok: false, problem: "denied" };
  if (wifiError) {
    return {
      ok: false,
      problem: "unavailable",
      detail: wifiError,
    };
  }
  if (wifiTimedOut) {
    return {
      ok: false,
      problem: "timeout",
    };
  }
  return {
    ok: false,
    problem: geolocation ? problem(error) : "unavailable",
  };
}
