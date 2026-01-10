import AuthScreen from './screens/auth';
import MainScreen from './screens/main';
import MainV2Screen from './screens/main-v2';
import OverlayButtonScreen from './screens/overlay-button';
import OverlayScreen from './screens/overlay';
import SplashScreen from './screens/splash';
import { NextUIProvider } from '@nextui-org/react';
import { Toaster } from 'sonner';
import { useEffect, useMemo, useRef } from 'react';
import { webviewWindow, core } from '@tauri-apps/api';

import "./styles/app.css";
import "./styles/variables.css";
import "./styles/side-navigation.css";
import "./styles/browse-page.css";
import "./styles/mod-view.css";
import './styles/legacy.css';
import AppContextProvider from './context';
import useOsType from './hooks/use-os-type';

function App() {
  const windowRef = useRef<webviewWindow.WebviewWindow>(core.isTauri() ? webviewWindow.getCurrentWebviewWindow() : null);

  const os = useOsType();

  useEffect(() => {
    if (!os) {
      return;
    }

    document.body.classList.add(`platform-${os}`);
  }, [os]);

  const screen = useMemo(() => {

    if (!windowRef.current) {
      return <MainScreen />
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

  return (
    <NextUIProvider>
      <AppContextProvider>
        <Toaster position='top-center' richColors />
        {screen}
      </AppContextProvider>
    </NextUIProvider>
  );
}

export default App;
