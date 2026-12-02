import { Prompt, useLogto, UserInfoResponse } from "@logto/react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { toast } from "sonner";

import { appWindow, core } from "../electron/api";
import { fetch as electronFetch } from "../electron/http";
import { useAppContext } from "./use-context";

// const API_GRAPHQL_ENDPOINT = "https://gitlab.yasupa.de/api-graphql";
const API_GRAPHQL_ENDPOINT = "http://localhost:3001/api-graphql";

const SYNC_DATA_MUTATION = `
  mutation {
    syncData {
      id
    }
  }
`;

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

interface SyncDataResponse {
  data?: {
    syncData?: {
      id?: string | null;
    } | null;
  } | null;
  errors?: Array<{ message?: string }>;
}

export function useApiProvider() {
  const {
    isAuthenticated,
    getAccessToken: getLogtoAccessToken,
    fetchUserInfo,
    signIn,
  } = useLogto();
  const [user, setUser] = useState<UserInfoResponse>();
  const [accessToken, setAccessToken] = useState<string | null>(null);
  const [syncedUserId, setSyncedUserId] = useState<string | null>(null);
  const isApplyingPendingRef = useRef(false);

  const getAccessToken = useCallback(async () => {
    const token = await getLogtoAccessToken();
    const normalizedToken = token?.trim() || null;

    setAccessToken((previous) => (previous === normalizedToken ? previous : normalizedToken));

    return token;
  }, [getLogtoAccessToken]);

  const syncData = useCallback(async (token: string): Promise<string | null> => {
    try {
      const response = await fetchApi(API_GRAPHQL_ENDPOINT, {
        method: "POST",
        headers: {
          Authorization: `Bearer ${token}`,
          "Content-Type": "application/json",
        },
        body: JSON.stringify({
          query: SYNC_DATA_MUTATION,
        }),
      });

      if (!response.ok) {
        console.warn("[API] syncData failed with status:", response.status);
        return null;
      }

      const payload = (await response.json()) as SyncDataResponse;

      if (payload.errors?.length) {
        console.warn("[API] syncData GraphQL errors:", payload.errors);
      }

      const id = payload.data?.syncData?.id ?? null;

      console.log("[API] syncData: ", id);

      return id;
    } catch (error) {
      console.error("[API] syncData error:", error);
      return null;
    }
  }, []);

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
      setAccessToken(null);
      setSyncedUserId(null);
    }
  }, [fetchUser, isAuthenticated, user]);

  useEffect(() => {
    if (!isAuthenticated) {
      return;
    }

    let isDisposed = false;

    const refreshAccessToken = async () => {
      try {
        const token = await getLogtoAccessToken();
        if (isDisposed) {
          return;
        }

        const normalizedToken = token?.trim() || null;
        setAccessToken((previous) => (previous === normalizedToken ? previous : normalizedToken));
      } catch (error) {
        console.warn("[API] Failed to get access token:", error);
      }
    };

    void refreshAccessToken();

    const handleTokenCheck = () => {
      void refreshAccessToken();
    };

    window.addEventListener("storage", handleTokenCheck);
    window.addEventListener("focus", handleTokenCheck);

    return () => {
      isDisposed = true;
      window.removeEventListener("storage", handleTokenCheck);
      window.removeEventListener("focus", handleTokenCheck);
    };
  }, [getLogtoAccessToken, isAuthenticated]);

  useEffect(() => {
    if (!accessToken) {
      setSyncedUserId(null);
      return;
    }

    let isDisposed = false;

    void syncData(accessToken).then((id) => {
      if (!isDisposed) {
        setSyncedUserId(id);
      }
    });

    return () => {
      isDisposed = true;
    };
  }, [accessToken, syncData]);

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
    const response = await fetchApi(API_GRAPHQL_ENDPOINT, {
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

    return data?.checkDiscordUser ?? null;
  }, []);

  return useMemo(
    () => ({
      isAuthenticated,
      accessToken,
      syncedUserId,
      getAccessToken,
      fetchUser,
      syncData,
      updateUser,
      checkDiscordUserById,
      user,
    }),
    [
      accessToken,
      checkDiscordUserById,
      fetchUser,
      getAccessToken,
      isAuthenticated,
      syncData,
      syncedUserId,
      updateUser,
      user,
    ]
  );
}

export default function useApi() {
  return useAppContext().api;
}
