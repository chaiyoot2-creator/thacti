import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "../../styles.css";
import { PillApp } from "./PillApp";

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <PillApp />
    </StrictMode>
  );
}
