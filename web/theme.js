// Applies a saved theme choice before the page paints, so there is no flash of the wrong
// theme. With no saved choice the page follows the system setting (prefers-color-scheme).
// The choice is kept in this browser only (localStorage) and never leaves it.
try {
  const t = localStorage.getItem("shorguard-theme");
  if (t === "light" || t === "dark") document.documentElement.dataset.theme = t;
} catch (_) {
  // Storage can be blocked; the system theme still applies.
}
