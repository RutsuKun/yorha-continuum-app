import AuthScreen from './screens/auth';
import MainV2Screen from './screens/main-v2';
import OverlayButtonScreen from './screens/overlay-button';
import OverlayScreen from './screens/overlay';
import SplashScreen from './screens/splash';
import { useEffect, useMemo, useRef } from 'react';
import { webviewWindow, core } from '@tauri-apps/api';
import useOsType from './hooks/use-os-type';

import "./styles/app.css";
import "./styles/gamepad.css";
import "./styles/variables.css";
import "./styles/side-navigation.css";
import "./styles/browse-page.css";
import "./styles/mod-view.css";
import './styles/legacy.css';
import { useGamepadSpatialNavigation } from './services/gamepads';

function App() {
  const windowRef = useRef<webviewWindow.WebviewWindow>(core.isTauri() ? webviewWindow.getCurrentWebviewWindow() : null);
  useGamepadSpatialNavigation();
  const os = useOsType();

  useEffect(() => {
    if (!os) {
      return;
    }

    document.body.classList.add(`platform-${os}`);
  }, [os]);

  const screen = useMemo(() => {

    if (!windowRef.current) {
      return <MainV2Screen />
    }

    switch (windowRef.current.label) {
      case "splashscreen":
        return <SplashScreen />
      case "main":
        return <MainV2Screen />
      case "overlay-button":
        return <OverlayButtonScreen />
      case "overlay":
        return <OverlayScreen />
      case "auth":
        return <AuthScreen />
    }
  }, [windowRef.current])

  return screen
}

export default App;
