/** The Android app, where the OS schedules reminders and back closes overlays. */
export const android =
  typeof navigator !== "undefined" && /Android/i.test(navigator.userAgent);
