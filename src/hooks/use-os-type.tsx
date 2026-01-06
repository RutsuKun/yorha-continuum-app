import { useEffect, useState } from "react";
import * as os from "@tauri-apps/plugin-os"
import { core } from "@tauri-apps/api";

export default function useOsType() {
    const [osType, setOsType] = useState<os.OsType>(null);

    const init = async () => {
        if (!core.isTauri()) {
            return;
        }

        const type = await os.type();
        setOsType(type);
    }

    useEffect(() => {
        init();
    }, []);

    return osType;
}