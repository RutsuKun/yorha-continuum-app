import "./styles/app.css";
import "./styles/variables.css";
import "./styles/legacy.css";

import { StrictMode } from "react";
import ReactDOM from "react-dom/client";

import SplashScreen from "./screens/splash";

ReactDOM.createRoot(document.getElementById("root")).render(
  <StrictMode>
    <SplashScreen />
  </StrictMode>
);
