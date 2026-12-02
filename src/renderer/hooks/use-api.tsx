import { Prompt, useLogto, UserInfoResponse } from "@logto/react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { toast } from "sonner";

import { appWindow, core } from "../electron/api";
import { fetch as electronFetch } from "../electron/http";

const fetchApi: typeof window.fetch = (input, init) => {
  return core.isElectron() ? electronFetch(input, init) : window.fetch(input, init);
};

function getMyAccountEndpoint(): string {
  const endpoint =
    typeof import.meta.env.VITE_LOGTO_ENDPOINT === "string"
      ? import.meta.env.VITE_LOGTO_ENDPOINT
      : "";
  const base = endpoint.replace(/\/+$/, "");
  return `${base}/api/my-account`;
}

function getSignInRedirectUri(): string {
  return new URL("/auth.html", window.location.origin).toString();
}

const PENDING_PROFILE_UPDATE_KEY = "pendingProfileUpdate";

export interface ProfileUpdatePayload {
  name?: string;
}

export interface UpdateUserResult {
  success: boolean;
  stepUpRequired?: boolean;
  data?: unknown;
}

export interface CheckDiscordUser {
  user: {
    id: string;
    name: string;
    username: string;
    avatar: string;
  };
  hasPatreonRole: boolean;
  hasDeveloperRole: boolean;
}

interface CheckDiscordUserResponse {
  data: {
    checkDiscordUser: CheckDiscordUser;
  };
}

export default function useApi() {
  const { isAuthenticated, getAccessToken, fetchUserInfo, signIn } = useLogto();
  const [user, setUser] = useState<UserInfoResponse>();
  const isApplyingPendingRef = useRef(false);

  const fetchUser = useCallback(async () => {
    const data = await fetchUserInfo();

    setUser(data);

    console.log("[API] fetchUser: ", data);
  }, [fetchUserInfo]);

  useEffect(() => {
    if (isAuthenticated && !user) {
      void fetchUser();
    }

    if (!isAuthenticated) {
      setUser(null);
    }
  }, [fetchUser, isAuthenticated, user]);

  const updateUser = useCallback(
    async (
      payload: ProfileUpdatePayload,
      options?: { isRetry?: boolean }
    ): Promise<UpdateUserResult> => {
      const token = await getAccessToken();

      const requestBody: Record<string, unknown> = {};
      if (payload.name !== undefined) {
        requestBody.name = payload.name;
      }

      const response = await fetchApi(getMyAccountEndpoint(), {
        method: "PATCH",
        headers: {
          Authorization: `Bearer ${token}`,
          "Content-Type": "application/json",
        },
        body: JSON.stringify(requestBody),
      });

      if (response.status === 401) {
        const authHeader = response.headers.get("www-authenticate") || "";
        let errorBody: { code?: string; message?: string } | null = null;
        try {
          errorBody = (await response.clone().json()) as {
            code?: string;
            message?: string;
          };
        } catch {
          // response was not json
        }

        const isStepUp =
          authHeader.includes("insufficient_user_authentication") ||
          authHeader.includes("max_age") ||
          errorBody?.code === "verification_record.permission_denied" ||
          errorBody?.code === "insufficient_user_authentication" ||
          Boolean(errorBody?.message?.includes("uwierzytelnić")) ||
          Boolean(errorBody?.message?.includes("re-authenticate"));

        if (isStepUp && !options?.isRetry) {
          console.warn(
            "[API] updateUser: Step-up authentication required (code: %s), prompting for re-authentication",
            errorBody?.code
          );
          sessionStorage.setItem(PENDING_PROFILE_UPDATE_KEY, JSON.stringify(payload));

          if (core.isElectron()) {
            await appWindow.openAuthWindow("re-auth");
          } else {
            await signIn({
              redirectUri: getSignInRedirectUri(),
              prompt: Prompt.Login,
              extraParams: {
                max_age: "600",
              },
            });
          }

          return { success: false, stepUpRequired: true };
        }

        const errorMessage =
          errorBody?.message || "Unauthorized: authentication expired or insufficient permissions.";
        throw new Error(errorMessage);
      }

      if (!response.ok) {
        let errorMessage = "Failed to update profile";
        try {
          const errorData = (await response.json()) as { message?: string };
          if (errorData?.message) {
            errorMessage = errorData.message;
          }
        } catch {
          // fallback
        }
        throw new Error(errorMessage);
      }

      const data = await response.json();

      console.log("[API] updateUser: ", data);
      await fetchUser();
      return { success: true, data };
    },
    [fetchUser, getAccessToken, signIn]
  );

  useEffect(() => {
    if (!isAuthenticated || isApplyingPendingRef.current) {
      return;
    }

    const pendingData = sessionStorage.getItem(PENDING_PROFILE_UPDATE_KEY);
    if (!pendingData) {
      return;
    }

    sessionStorage.removeItem(PENDING_PROFILE_UPDATE_KEY);
    isApplyingPendingRef.current = true;

    try {
      const payload = JSON.parse(pendingData) as ProfileUpdatePayload;
      void updateUser(payload, { isRetry: true })
        .then((result) => {
          if (result.success) {
            toast.success("Profile updated successfully");
          }
        })
        .catch((err) => {
          console.error("[API] Failed to apply pending profile update:", err);
          toast.error(err instanceof Error ? err.message : "Failed to update profile");
        })
        .finally(() => {
          isApplyingPendingRef.current = false;
        });
    } catch (parseError) {
      console.error("[API] Invalid pendingProfileUpdate in sessionStorage:", parseError);
      isApplyingPendingRef.current = false;
    }
  }, [isAuthenticated, updateUser]);

  const checkDiscordUserById = useCallback(async (id: string): Promise<CheckDiscordUser> => {
    const response = await fetchApi("https://gitlab.yasupa.de/api-graphql", {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify({
        query: `
                {
                    checkDiscordUser(userId: "${id}") { user { id name username avatar } hasPatreonRole hasDeveloperRole }
                }
                `,
      }),
    });

    if (!response.ok) {
      return null;
    }

    const { data } = (await response.json()) as CheckDiscordUserResponse;

    console.log("[API] fetchDiscordUserById: ", data);

    return data.checkDiscordUser;
  }, []);

  return useMemo(
    () => ({
      isAuthenticated,
      getAccessToken,
      fetchUser,
      updateUser,
      checkDiscordUserById,
      user,
    }),
    [checkDiscordUserById, fetchUser, getAccessToken, isAuthenticated, updateUser, user]
  );
}
