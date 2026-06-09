import { useEffect, useState } from "react";
import * as os from "./../tauri-compat/plugin-os"
import { core } from "./../tauri-compat/api";

export default function useOsType() {
    const [osType, setOsType] = useState<os.OsType>(null);

    useEffect(() => {
        let isMounted = true;

        const detectOsType = async () => {
            if (!core.isTauri()) {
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
