// The system's own web engine draws MIA++. One from before 2023 knows neither
// the app's colours nor its code and would only leave the page empty, so say
// what to do about it. This file has to work in those old engines itself.
(function () {
  if (window.CSS && CSS.supports("color", "color-mix(in oklab, red, blue)")) {
    return;
  }

  var language = navigator.language;
  try {
    language = localStorage.getItem("mia-language") || language;
  } catch (error) {
    // Storage is unavailable; keep the system's language.
  }
  var phone = /Android/.test(navigator.userAgent);
  var words = {
    en: phone
      ? [
          "Update Android System WebView",
          "The version on this phone is too old for MIA++. Update Android System WebView and Google Chrome in the Play Store, then open MIA++ again.",
        ]
      : [
          "Update your system",
          "The web component on this computer is too old for MIA++. Install your system's updates, then open MIA++ again.",
        ],
    id: phone
      ? [
          "Update Android System WebView dulu",
          "Versi lama di HP ini belum bisa menjalankan MIA++. Update Android System WebView dan Google Chrome di Play Store, lalu buka MIA++ lagi.",
        ]
      : [
          "Update sistem komputer ini dulu",
          "Komponen web di komputer ini versi lama dan belum bisa menjalankan MIA++. Pasang update sistemnya, lalu buka MIA++ lagi.",
        ],
  }[/^id/i.test(language) ? "id" : "en"];

  // Stopped any earlier, an old engine never starts to draw.
  document.addEventListener("DOMContentLoaded", function () {
    window.stop();
    var dark = document.documentElement.getAttribute("data-theme") === "dark";
    var title = document.createElement("h1");
    title.style.cssText = "margin:0 0 .75rem;font-size:1.5rem;font-weight:500";
    title.textContent = words[0];
    var text = document.createElement("p");
    text.style.cssText = "margin:0;max-width:34rem";
    text.textContent = words[1];
    document.body.style.cssText =
      "display:flex;flex-direction:column;justify-content:center;box-sizing:border-box;" +
      "min-height:100vh;margin:0;padding:2rem;font:1rem/1.5 system-ui,sans-serif;" +
      (dark
        ? "background:#101113;color:#ececef"
        : "background:#fcfcfe;color:#17181b");
    document.body.textContent = "";
    document.body.appendChild(title);
    document.body.appendChild(text);
  });
})();
