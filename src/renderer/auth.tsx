import "./styles/app.css";
import "./styles/variables.css";
import "./styles/legacy.css";

import { LogtoProvider } from "@logto/react";
import { NextUIProvider } from "@nextui-org/react";
import { StrictMode } from "react";
import ReactDOM from "react-dom/client";

import { logtoConfig } from "./logto";
import AuthScreen from "./screens/auth";

ReactDOM.createRoot(document.getElementById("root")).render(
  <StrictMode>
    <LogtoProvider config={logtoConfig}>
      <NextUIProvider>
        <AuthScreen />
      </NextUIProvider>
    </LogtoProvider>
  </StrictMode>
);
