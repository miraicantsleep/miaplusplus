import { describe, expect, it } from "vitest";
import { localizeMessage } from "./messages";

/** One or more from each place that answers with a sentence for the student. */
const failures = [
  "The MIA session expired. Reconnect MIA and try again.",
  "The Classroom session expired. Reconnect Classroom and try again.",
  "The Kemahasiswaan session expired. Reconnect and try again.",
  "MIA repeated a page of your timetable. Please try again.",
  "Kemahasiswaan could not load SKEM. Please try again.",
  "Classroom returned an invalid deadline timeline.",
  "Could not reach ITS. Check your connection and retry.",
  "ITS took too long to answer. Please try again.",
  "Sign-in was cancelled or timed out. Please try again.",
  "ITS sign-out could not be confirmed. Your saved session was kept so you can retry Log out.",
  "Could not complete this action. Please retry.",
  "ITS sign-in did not finish (HTTP 503). Try again.",
  "ITS account verification failed. Please retry.",
  "ITS answered with an error (503) while checking your session. Please try again.",
  "Unsupported saved session. Please sign in again.",
  "The attendance code is 6 digits.",
  "Could not load attendance totals. Please try again.",
  "File is larger than the 50 MB direct download limit.",
  "Could not save the file to Downloads.",
  "No app on this phone can open this file.",
];

describe("localizeMessage", () => {
  it.each(failures)("has an Indonesian text for: %s", (message) => {
    expect(localizeMessage("id", message)).not.toBe(message);
    expect(localizeMessage("en", message)).toBe(message);
  });

  it("keeps the part of a sentence that changes", () => {
    expect(
      localizeMessage(
        "id",
        "ITS answered with an error (503) while checking your session. Please try again.",
      ),
    ).toContain("error 503");
    expect(
      localizeMessage("id", "Could not refresh deadlines. Please try again."),
    ).toContain("deadline");
  });

  it("shows a sentence it does not know as it came", () => {
    expect(localizeMessage("id", "Something new.")).toBe("Something new.");
  });
});
