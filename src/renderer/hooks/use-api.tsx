import { useLogto, UserInfoResponse } from "@logto/react";
import { core } from "../tauri-compat/api";
import { fetch as tauriFetch } from "../tauri-compat/plugin-http";
import { useCallback, useEffect, useMemo, useState } from "react";

const fetch = core.isTauri() ? tauriFetch : window.fetch;

export interface CheckDiscordUser {
    user: {
        id: string;
        name: string;
        username: string;
        avatar: string;
    },
    hasPatreonRole: boolean;
    hasDeveloperRole: boolean;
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

    const updateUser = useCallback(async ({
        name,
        username
    }: {
        name?: string,
        username: string
    }) => {
        const token = await getAccessToken();

        const response = await fetch(`${import.meta.env.VITE_LOGTO_ENDPOINT}/api/my-account`, {
            method: "PATCH",
            headers: {
                "Authorization": `Bearer ${token}`,
                "Content-Type": "application/json"
            },
            body: JSON.stringify({
                name,
                username
            })
        });

        const data = await response.json();

        console.log("[API] updateUser: ", data);
        await fetchUser();
    }, [fetchUser, getAccessToken]);

    const checkDiscordUserById = useCallback(async (id: string): Promise<CheckDiscordUser> => {
        const response = await fetch("https://gitlab.yasupa.de/api-graphql", {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify({
                query: `
                {
                    checkDiscordUser(userId: "${id}") { user { id name username avatar } hasPatreonRole hasDeveloperRole }
                }
                `
            })
        });

        const data = await response.json();

        console.log("[API] fetchDiscordUserById: ", data);

        if (data.errors) {
            return null;
        }

        return data.data.checkDiscordUser;
    }, []);

    return useMemo(() => ({
        fetchUser,
        updateUser,
        checkDiscordUserById,
        user
    }), [checkDiscordUserById, fetchUser, updateUser, user]);
}
