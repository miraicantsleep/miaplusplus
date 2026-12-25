/** The least time between two automatic tries for the same service. */
const retryAfter = 10 * 60_000;

/**
 * Whether to connect again without being asked. ITS ends a service's session
 * after a while, and the central sign-in is usually enough to open a new one.
 * Only a service that worked since signing in (`worked`) counts, so one that
 * could not connect in the first place waits for the student. A service that
 * keeps failing is tried again no sooner than ten minutes after the last try
 * (`tried`). While any service is still connecting, the command does nothing,
 * so this waits for it.
 */
export function shouldReconnect(
  apps: readonly { app: string; state: string }[],
  worked: ReadonlySet<string>,
  tried: ReadonlyMap<string, number>,
  now: number,
): boolean {
  if (apps.some((item) => item.state === "checking")) return false;
  return apps.some(
    ({ app, state }) =>
      state === "failed" &&
      worked.has(app) &&
      now - (tried.get(app) ?? -Infinity) >= retryAfter,
  );
}
