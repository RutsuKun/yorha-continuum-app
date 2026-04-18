import { useHandleSignInCallback, useLogto } from "@logto/react";
import { Spinner } from "@nextui-org/react";

import { webviewWindow } from "../tauri-compat/api"
import { emit } from "../tauri-compat/event";
import { useEffect } from "react";

export default function AuthScreen() {
    const { signIn } = useLogto();

    const { isLoading, isAuthenticated, error } = useHandleSignInCallback(async () => {
        console.log("aaaaa");
        const current = webviewWindow.getByLabel("auth");
        await emit("authenticated");
        current.close();
    });

    

    useEffect(() => {
        console.log("isAuthenticated", isAuthenticated);
        console.log("isLoading", isLoading);
        console.log("error", error);
    }, [isAuthenticated, isLoading]);

    useEffect(() => {
        const isAuthWindow = webviewWindow.getCurrentWebviewWindow().label === "auth";
        if (location.pathname.includes("/auth") || isAuthWindow) {
            setTimeout(() => {
                signIn(import.meta.env.PROD ? "http://tauri.localhost/callback" : "http://localhost:5173/auth.html");
            }, 1000);
        }
    }, []);

    return (
        <div className="flex justify-center items-center bg-light w-screen h-screen text-dark nier-automata">
            <Spinner color="current" size="lg" />
        </div>
    )
}