import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "../../styles.css";
import { QuickAiApp } from "./QuickAiApp";

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <QuickAiApp />
    </StrictMode>
  );
}
