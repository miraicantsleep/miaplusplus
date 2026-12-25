import { describe, expect, it } from "vitest";
import { shouldReconnect } from "./reconnect";

const now = Date.parse("2026-12-07T08:00:00+07:00");
const minutes = (count: number) => count * 60_000;

/** MIA, Classroom and Kemahasiswaan in these states. */
const apps = (mia: string, classroom = "connected", skem = "connected") => [
  { app: "mia", state: mia },
  { app: "classroom", state: classroom },
  { app: "kemahasiswaan", state: skem },
];
const all = new Set(["mia", "classroom", "kemahasiswaan"]);

describe("shouldReconnect", () => {
  it("connects again when a session that worked has ended", () => {
    expect(shouldReconnect(apps("failed"), all, new Map(), now)).toBe(true);
    expect(shouldReconnect(apps("connected"), all, new Map(), now)).toBe(false);
  });

  it("never retries a service that has not connected since signing in", () => {
    const others = new Set(["classroom", "kemahasiswaan"]);
    expect(shouldReconnect(apps("failed"), others, new Map(), now)).toBe(false);
  });

  it("waits ten minutes before trying the same service again", () => {
    const tried = (ago: number) => new Map([["mia", now - ago]]);
    const failed = apps("failed");
    expect(shouldReconnect(failed, all, tried(0), now)).toBe(false);
    expect(shouldReconnect(failed, all, tried(minutes(9)), now)).toBe(false);
    expect(shouldReconnect(failed, all, tried(minutes(10)), now)).toBe(true);
  });

  it("still helps another service that ends in the meantime", () => {
    const tried = new Map([["mia", now - minutes(3)]]);
    const both = apps("failed", "failed");
    expect(shouldReconnect(both, all, tried, now)).toBe(true);
  });

  it("waits while a service is still connecting", () => {
    const busy = apps("failed", "checking");
    expect(shouldReconnect(busy, all, new Map(), now)).toBe(false);
  });
});
