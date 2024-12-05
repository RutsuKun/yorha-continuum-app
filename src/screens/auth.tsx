import { useHandleSignInCallback, useLogto } from "@logto/react";
import { Spinner } from "@nextui-org/react";

import { webviewWindow } from "@tauri-apps/api"
import { emit } from "@tauri-apps/api/event";
import { useEffect } from "react";

export default function AuthScreen() {
    const { signIn } = useLogto();

    const { isLoading, isAuthenticated, error } = useHandleSignInCallback(async () => {
        console.log("aaaaa");
        const current = webviewWindow.getCurrentWebviewWindow();
        await emit("authenticated");
        current.close();
    });

    

    useEffect(() => {
        console.log("isAuthenticated", isAuthenticated);
        console.log("isLoading", isLoading);
        console.log("error", error);
    }, [isAuthenticated, isLoading]);

    useEffect(() => {
        if(location.pathname.includes("/auth")) {
            setTimeout(() => {
                signIn(import.meta.env.PROD ? "http://tauri.localhost/callback" : "http://localhost:1420/callback");
            }, 1000);
        }
    }, []);

    return (
        <div className="flex justify-center items-center bg-light w-screen h-screen text-dark nier-automata">
            <Spinner color="current" size="lg" />
        </div>
    )
}