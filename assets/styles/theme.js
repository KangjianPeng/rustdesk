(() => {
  const root = document.documentElement;
  const systemTheme = window.matchMedia("(prefers-color-scheme: dark)");
  const validPreference = (value) => ["system", "light", "dark"].includes(value);
  let preference = validPreference(window.rustDeskThemePreference)
    ? window.rustDeskThemePreference
    : "system";

  const apply = () => {
    root.dataset.theme = preference === "system"
      ? (systemTheme.matches ? "dark" : "light")
      : preference;
  };

  window.rustDeskApplyTheme = (value) => {
    if (!validPreference(value)) return;
    root.dataset.theme = value === "system"
      ? (systemTheme.matches ? "dark" : "light")
      : value;
  };

  window.rustDeskSyncThemePreference = (value) => {
    if (!validPreference(value)) return;
    preference = value;
    window.rustDeskThemePreference = value;
    apply();
  };

  window.rustDeskSetThemePreference = (value) => {
    if (!validPreference(value)) return;
    preference = value;
    window.rustDeskThemePreference = value;
    apply();
    try {
      window.localStorage.setItem("rustdesk-theme", value);
    } catch (_) {}
  };

  systemTheme.addEventListener("change", apply);
  window.addEventListener("storage", (event) => {
    if (event.key !== "rustdesk-theme" || !validPreference(event.newValue)) return;
    preference = event.newValue;
    window.rustDeskThemePreference = preference;
    apply();
  });

  apply();
})();
