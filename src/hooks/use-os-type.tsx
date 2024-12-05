import { useEffect, useState } from "react";
import * as os from "@tauri-apps/plugin-os"

export default function useOsType() {
    const [osType, setOsType] = useState<os.OsType>(null);

    const init = async () => {
        const type = await os.type();
        setOsType(type);
    }

    useEffect(() => {
        init();
    }, []);

    return osType;
}