import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./styles.css";
import { SettingsApp } from "./windows/settings/SettingsApp";

const rootEl = document.getElementById("root");
if (rootEl) {
  createRoot(rootEl).render(
    <StrictMode>
      <SettingsApp />
    </StrictMode>
  );
}
