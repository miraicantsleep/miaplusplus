import { describe, expect, it } from "vitest";
import { greeting } from "./greeting";

const at = (time: string) => Date.parse(`2026-12-01T${time}:00+07:00`);

describe("greeting", () => {
  it("greets by the first name and the time of day in Surabaya", () => {
    expect(greeting("Sari Dewi", at("08:00"), "en")).toBe("Good morning, Sari");
    expect(greeting("Sari Dewi", at("12:00"), "en")).toBe(
      "Good afternoon, Sari",
    );
    expect(greeting("Sari Dewi", at("18:00"), "en")).toBe("Good evening, Sari");
    expect(greeting("Sari Dewi", at("03:59"), "en")).toBe("Good evening, Sari");
  });

  it("parts the day in four in Indonesian", () => {
    const said = ["10:59", "11:00", "15:00", "18:00"].map((time) =>
      greeting("Sari", at(time), "id"),
    );
    expect(said).toEqual([
      "Selamat pagi, Sari",
      "Selamat siang, Sari",
      "Selamat sore, Sari",
      "Selamat malam, Sari",
    ]);
  });

  it("says nothing without a name", () => {
    expect(greeting(undefined, at("08:00"), "en")).toBe("");
    expect(greeting("  ", at("08:00"), "en")).toBe("");
  });
});
