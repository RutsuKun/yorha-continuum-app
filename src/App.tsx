import AuthScreen from './screens/auth';
import MainScreen from './screens/main';
import OverlayButtonScreen from './screens/overlay-button';
import OverlayScreen from './screens/overlay';
import SplashScreen from './screens/splash';
import { NextUIProvider } from '@nextui-org/react';
import { Toaster } from 'sonner';
import { useMemo, useRef } from 'react';
import { webviewWindow, core } from '@tauri-apps/api';
import './App.css';

function App() {
  const windowRef = useRef<webviewWindow.WebviewWindow>(core.isTauri() ? webviewWindow.getCurrentWebviewWindow() : null);

  const screen = useMemo(() => {

    if (!windowRef.current) {
      return <MainScreen />
    }

    switch (windowRef.current.label) {
      case "splashscreen":
        return <SplashScreen />
      case "main":
        return <MainScreen />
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
      <Toaster position='top-center' richColors />
      {screen}
    </NextUIProvider>
  );
}

export default App;
