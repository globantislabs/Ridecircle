/* RideCircle early theme boot: applies the persisted theme before first paint
   to avoid a flash of the wrong theme. Runs synchronously from <body> head position. */
(function () {
  try {
    var mode = localStorage.getItem("rc-theme") || "system";
    var dark =
      mode === "dark" ||
      (mode === "system" &&
        window.matchMedia("(prefers-color-scheme: dark)").matches);
    if (dark) document.documentElement.classList.add("dark");
    else document.documentElement.classList.remove("dark");
  } catch (e) {
    /* localStorage unavailable: fall back to light */
  }
})();
