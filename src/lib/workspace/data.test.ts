import { describe, expect, it } from "vitest";
import { formatJakartaTime, minutesOf } from "./data";

describe("formatJakartaTime", () => {
  it("formats midnight in Asia/Jakarta as 00:xx rather than 24:xx", () => {
    // 17:05 UTC is 00:05 WIB (UTC+7).
    const midnightWib = new Date("2026-04-15T17:05:00Z");
    const formatted = formatJakartaTime(midnightWib);
    expect(formatted).toBe("00:05");
    expect(minutesOf(formatted)).toBe(5);
  });

  it("formats midday in Asia/Jakarta in 24-hour time", () => {
    const afternoonWib = new Date("2026-04-15T05:43:00Z");
    expect(formatJakartaTime(afternoonWib)).toBe("12:43");
  });
});
