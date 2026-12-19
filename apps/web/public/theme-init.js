(function () {
  try {
    var s = localStorage.getItem("slatepencil-theme");
    var d =
      s === "dark" || (s !== "light" && window.matchMedia("(prefers-color-scheme: dark)").matches);
    var r = document.documentElement;
    r.classList.toggle("dark", d);
    r.classList.toggle("light", !d);
    r.style.colorScheme = d ? "dark" : "light";
  } catch {
    // Browser storage can be unavailable. The stylesheet still applies its defaults.
  }
})();
