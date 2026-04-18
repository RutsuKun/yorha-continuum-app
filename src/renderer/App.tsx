import MainV2Screen from './screens/main-v2';
import { useEffect } from 'react';
import useOsType from './hooks/use-os-type';

import "./styles/app.css";
import "./styles/gamepad.css";
import "./styles/variables.css";
import "./styles/side-navigation.css";
import "./styles/browse-page.css";
import "./styles/mod-view.css";
import './styles/legacy.css';
import { useSpatialNavigation } from './services/spatial-navigation';

function App() {
  useSpatialNavigation();
  const os = useOsType();

  useEffect(() => {
    if (!os) {
      return;
    }

    document.body.classList.add(`platform-${os}`);
  }, [os]);

  return <MainV2Screen />
}

export default App;
