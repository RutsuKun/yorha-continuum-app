import { useEffect, useState } from "react";

import { core } from "./../electron/api";
import * as os from "./../electron/os";

export default function useOsType() {
  const [osType, setOsType] = useState<os.OsType>(null);

  useEffect(() => {
    let isMounted = true;

    const detectOsType = async () => {
      if (!core.isElectron()) {
        return;
      }

      const type = await os.type();

      if (isMounted) {
        setOsType(type);
      }
    };

    void detectOsType();

    return () => {
      isMounted = false;
    };
  }, []);

  return osType;
}
