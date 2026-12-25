import { Spinner } from "@heroui/react";
import { Prompt, useHandleSignInCallback, useLogto } from "@logto/react";
import { useEffect, useRef } from "react";

import { windows } from "../electron/api";
import { emit } from "../electron/event";

function getSignInRedirectUri(): string {
  return new URL("/auth.html", window.location.origin).toString();
}

function isLogtoCallbackUrl(): boolean {
  const searchParams = new URLSearchParams(window.location.search);

  return searchParams.has("error") || (searchParams.has("code") && searchParams.has("state"));
}

export default function AuthScreen() {
  const { signIn, signOut } = useLogto();
  const signInStartedRef = useRef(false);
  const signOutStartedRef = useRef(false);
  const flow = new URLSearchParams(window.location.search).get("flow");
  const isSignOutFlow = flow === "sign-out";
  const isReAuthFlow = flow === "re-auth";
  const isDiscordSignInFlow = flow === "sign-in-discord";

  const { isLoading, isAuthenticated, error } = useHandleSignInCallback(async () => {
    const current = windows.getByLabel("auth");
    await emit("authenticated");
    current.close();
  });

  useEffect(() => {
    const isAuthWindow = windows.getCurrentWindow().label === "auth";
    const isAuthPage = window.location.pathname.includes("/auth");

    if (!isAuthWindow && !isAuthPage) {
      return;
    }

    if (isSignOutFlow) {
      if (isLoading || error || signOutStartedRef.current) {
        return;
      }

      signOutStartedRef.current = true;
      void signOut(window.location.origin);
      return;
    }

    if (!isReAuthFlow && !isLogtoCallbackUrl() && isAuthenticated && !isLoading && !error) {
      const current = windows.getByLabel("auth");
      void emit("authenticated").finally(() => {
        void current.close();
      });
      return;
    }

    if (isLogtoCallbackUrl() || (!isReAuthFlow && isAuthenticated) || isLoading || error) {
      return;
    }

    const signInTimeout = window.setTimeout(() => {
      if (signInStartedRef.current) {
        return;
      }

      signInStartedRef.current = true;
      if (isReAuthFlow) {
        void signIn({
          redirectUri: getSignInRedirectUri(),
          prompt: Prompt.Login,
          extraParams: {
            max_age: "600",
          },
        });
      } else if (isDiscordSignInFlow) {
        void signIn({
          redirectUri: getSignInRedirectUri(),
          directSignIn: {
            method: "social",
            target: "discord",
          },
        });
      } else {
        void signIn(getSignInRedirectUri());
      }
    }, 1000);

    return () => window.clearTimeout(signInTimeout);
  }, [
    error,
    isAuthenticated,
    isDiscordSignInFlow,
    isLoading,
    isReAuthFlow,
    isSignOutFlow,
    signIn,
    signOut,
  ]);

  return (
    <div className="flex justify-center items-center bg-light w-screen h-screen text-dark nier-automata">
      <Spinner color="current" size="lg" />
    </div>
  );
}
