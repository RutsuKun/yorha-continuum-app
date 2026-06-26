import { useLogto, UserInfoResponse } from "@logto/react";
import { useCallback, useEffect, useMemo, useState } from "react";

import { core } from "../electron/api";
import { fetch as electronFetch } from "../electron/http";

const fetch = core.isElectron() ? electronFetch : window.fetch;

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

interface CheckDiscordUserResponse extends Response {
  data: CheckDiscordUser;
}

export default function useApi() {
  const { isAuthenticated, getAccessToken, fetchUserInfo } = useLogto();
  const [user, setUser] = useState<UserInfoResponse>();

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
    async ({ name, username }: { name?: string; username: string }) => {
      const token = await getAccessToken();

      const response = await fetch(`${import.meta.env.VITE_LOGTO_ENDPOINT}/api/my-account`, {
        method: "PATCH",
        headers: {
          Authorization: `Bearer ${token}`,
          "Content-Type": "application/json",
        },
        body: JSON.stringify({
          name,
          username,
        }),
      });

      const data = await response.json();

      console.log("[API] updateUser: ", data);
      await fetchUser();
    },
    [fetchUser, getAccessToken]
  );

  const checkDiscordUserById = useCallback(async (id: string): Promise<CheckDiscordUser> => {
    const response = await fetch("https://gitlab.yasupa.de/api-graphql", {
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

    const data = (await response.json()) as Response;

    console.log("[API] fetchDiscordUserById: ", data);

    if (!data.ok) {
      return null;
    }

    const responseData = data as CheckDiscordUserResponse;

    return responseData.data;
  }, []);

  return useMemo(
    () => ({
      fetchUser,
      updateUser,
      checkDiscordUserById,
      user,
    }),
    [checkDiscordUserById, fetchUser, updateUser, user]
  );
}
