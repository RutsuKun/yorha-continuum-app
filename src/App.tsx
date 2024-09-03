import ScreenMain from './screens/main';
import ScreenOverlay from './screens/overlay';
import ScreenOverlayButton from './screens/overlay-button';
import { NextUIProvider } from '@nextui-org/react';
import { Toaster } from 'sonner';
import { useRef } from 'react';
import { window as tauriWindow } from '@tauri-apps/api';
import './App.css';

function App() {
  const windowRef = useRef<tauriWindow.WebviewWindow>(tauriWindow.getCurrent());

  const getScreen = () => {
    switch (windowRef.current.label) {
      case "main":
        return <ScreenMain />
      case "overlay-button":
        return <ScreenOverlayButton />
      case "overlay":
        return <ScreenOverlay />
    }
  }

  return (
    <NextUIProvider>
      <Toaster position='top-center' richColors />
      {getScreen()}
    </NextUIProvider>
  );
}

export default App;
