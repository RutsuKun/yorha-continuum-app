import { os } from "@tauri-apps/api";
import { useEffect, useState } from "react";

export default function useOsType() {
    const [osType, setOsType] = useState<"macos" | "linux" | "windows" | null>(null);

    const init = async () => {
        const type = await os.type();
        setOsType(type === "Darwin" ? "macos" : type === "Linux" ? "linux" : type === "Windows_NT" ? "windows" : null);
    }

    useEffect(() => {
        init();
    }, []);

    return osType;
}