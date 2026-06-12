import ReactDOM from "react-dom/client";
import { NextUIProvider } from "@nextui-org/react";
import { StrictMode } from "react";
import { logtoConfig } from "./logto";
import { LogtoProvider } from "@logto/react";
import AuthScreen from "./screens/auth";

import "./styles/app.css";
import "./styles/variables.css";
import './styles/legacy.css';

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <StrictMode>
        <LogtoProvider config={logtoConfig}>
            <NextUIProvider>
                <AuthScreen />
            </NextUIProvider>
        </LogtoProvider>
    </StrictMode>,
);
