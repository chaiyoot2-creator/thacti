import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "../../styles.css";
import { HudApp } from "./HudApp";

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <HudApp />
    </StrictMode>
  );
}
