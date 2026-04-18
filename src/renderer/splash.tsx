import ReactDOM from "react-dom/client";
import { NextUIProvider } from "@nextui-org/react";
import SplashScreen from "./screens/splash";
import { StrictMode } from "react";

import "./styles/app.css";
import "./styles/variables.css";
import './styles/legacy.css';

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <StrictMode>
        <NextUIProvider>
            <SplashScreen />
        </NextUIProvider>
    </StrictMode>,
);
