import "./styles/app.css";
import "./styles/variables.css";
import "./styles/legacy.css";

import { LogtoProvider } from "@logto/react";
import { StrictMode } from "react";
import ReactDOM from "react-dom/client";

import { logtoConfig } from "./logto";
import AuthScreen from "./screens/auth";

ReactDOM.createRoot(document.getElementById("root")).render(
  <StrictMode>
    <LogtoProvider config={logtoConfig}>
      <AuthScreen />
    </LogtoProvider>
  </StrictMode>
);
