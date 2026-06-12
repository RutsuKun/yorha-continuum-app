import { useHandleSignInCallback, useLogto } from "@logto/react";
import { Spinner } from "@nextui-org/react";

import { windows } from "../electron/api"
import { emit } from "../electron/event";
import { useEffect } from "react";
import { PRODUCTION_APP_ORIGIN } from "@shared/appUrls";

const SIGN_IN_REDIRECT_URI = import.meta.env.PROD
    ? `${PRODUCTION_APP_ORIGIN}/auth.html`
    : "http://localhost:5173/auth.html";

export default function AuthScreen() {
    const { signIn } = useLogto();

    const { isLoading, isAuthenticated, error } = useHandleSignInCallback(async () => {
        console.log("aaaaa");
        const current = windows.getByLabel("auth");
        await emit("authenticated");
        current.close();
    });

    

    useEffect(() => {
        console.log("isAuthenticated", isAuthenticated);
        console.log("isLoading", isLoading);
        console.log("error", error);
    }, [isAuthenticated, isLoading]);

    useEffect(() => {
        const isAuthWindow = windows.getCurrentWindow().label === "auth";
        if (location.pathname.includes("/auth") || isAuthWindow) {
            setTimeout(() => {
                signIn(SIGN_IN_REDIRECT_URI);
            }, 1000);
        }
    }, []);

    return (
        <div className="flex justify-center items-center bg-light w-screen h-screen text-dark nier-automata">
            <Spinner color="current" size="lg" />
        </div>
    )
}
