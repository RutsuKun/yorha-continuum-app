import { useHandleSignInCallback, useLogto } from "@logto/react";
import { Spinner } from "@nextui-org/react";

import { windows } from "../electron/api";
import { emit } from "../electron/event";
import { useEffect, useRef } from "react";
import { PRODUCTION_APP_ORIGIN } from "@shared/appUrls";

const SIGN_IN_REDIRECT_URI = import.meta.env.PROD
    ? `${PRODUCTION_APP_ORIGIN}/auth.html`
    : "http://localhost:5173/auth.html";

function isLogtoCallbackUrl(): boolean {
    const searchParams = new URLSearchParams(window.location.search);

    return searchParams.has("error") || (searchParams.has("code") && searchParams.has("state"));
}

export default function AuthScreen() {
    const { signIn } = useLogto();
    const signInStartedRef = useRef(false);

    const { isLoading, isAuthenticated, error } = useHandleSignInCallback(async () => {
        const current = windows.getByLabel("auth");
        await emit("authenticated");
        current.close();
    });

    useEffect(() => {
        const isAuthWindow = windows.getCurrentWindow().label === "auth";
        const isAuthPage = window.location.pathname.includes("/auth");

        if (
            !isAuthWindow &&
            !isAuthPage
        ) {
            return;
        }

        if (
            isLogtoCallbackUrl() ||
            isAuthenticated ||
            isLoading ||
            error
        ) {
            return;
        }

        const signInTimeout = window.setTimeout(() => {
            if (signInStartedRef.current) {
                return;
            }

            signInStartedRef.current = true;
            void signIn(SIGN_IN_REDIRECT_URI);
        }, 1000);

        return () => window.clearTimeout(signInTimeout);
    }, [error, isAuthenticated, isLoading, signIn]);

    return (
        <div className="flex justify-center items-center bg-light w-screen h-screen text-dark nier-automata">
            <Spinner color="current" size="lg" />
        </div>
    )
}
