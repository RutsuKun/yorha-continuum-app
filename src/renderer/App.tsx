import { useEffect } from 'react';
import MainScreen from './screens/main';
import useOsType from './hooks/use-os-type';
import { useSpatialNavigation } from './services/spatial-navigation';

import "./styles/app.css";
import "./styles/gamepad.css";
import "./styles/variables.css";
import "./styles/side-navigation.css";
import "./styles/top-navigation.css";
import "./styles/browse-page.css";
import "./styles/library-page.css";
import "./styles/mod-view.css";
import './styles/legacy.css';

function App() {
  useSpatialNavigation();
  const os = useOsType();

  useEffect(() => {
    if (!os) {
      return;
    }

    const platformClassName = `platform-${os}`;
    document.body.classList.add(platformClassName);

    return () => {
      document.body.classList.remove(platformClassName);
    };
  }, [os]);

  return <MainScreen />;
}

export default App;
