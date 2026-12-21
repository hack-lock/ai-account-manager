import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "./App";
import {
  applyResolvedTheme,
  getStoredThemePreference,
  resolveTheme,
} from "./lib/theme";
import "./index.css";

// Apply theme immediately before first render (CSP-safe, no inline script)
applyResolvedTheme(resolveTheme(getStoredThemePreference()));

const rootEl = document.getElementById("root");
if (!rootEl) {
  throw new Error("Root element not found.");
}

createRoot(rootEl).render(
  <StrictMode>
    <App />
  </StrictMode>
);
