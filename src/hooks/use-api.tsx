import { useLogto, UserInfoResponse } from "@logto/react";
import { fetch } from "@tauri-apps/plugin-http";
import { useEffect, useState } from "react";

export default function useApi() {
    const { isAuthenticated, getAccessToken, fetchUserInfo } = useLogto();
    const [user, setUser] = useState<UserInfoResponse>();

    useEffect(() => {
        if (isAuthenticated && !user) {
            fetchUser();
        }

        if (!isAuthenticated) {
            setUser(() => null);
        }
    }, [isAuthenticated, user]);

    const fetchUser = async () => {

        const data = await fetchUserInfo();

        setUser(() => data);

        console.log("[API] fetchUser: ", data);
    }

    const updateUser = async ({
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
        fetchUser();
    }

    return { fetchUser, updateUser, user }
}