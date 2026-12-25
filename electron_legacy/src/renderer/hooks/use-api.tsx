import { Prompt, useLogto, UserInfoResponse } from "@logto/react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { toast } from "sonner";

import { currentReleaseProfile } from "@/renderer/release-profiles";

import { appWindow, core } from "../electron/api";
import { listen, UnlistenFn } from "../electron/event";
import { fetch as electronFetch } from "../electron/http";
import { useAppContext } from "./use-context";

const API_GRAPHQL_ENDPOINT = currentReleaseProfile.apiGraphqlEndpoint;

const SYNC_DATA_MUTATION = `
  mutation SyncData($discordUserId: String) {
    syncData(discordUserId: $discordUserId) {
      id
    }
  }
`;

const SEASONS_QUERY = `
  query Seasons {
    seasons {
      id
      name
      startedAt
      endedAt
      isActive
    }
  }
`;

const LEADERBOARD_QUERY = `
  query Leaderboard($mode: RankedMode, $seasonId: Int, $page: Int, $pageSize: Int) {
    leaderboard(mode: $mode, seasonId: $seasonId, page: $page, pageSize: $pageSize) {
      items {
        rank
        mode
        rating
        games
        wins
        losses
        draws
        winRate
        streak
        bestStreak
        lastPlayedAt
        user {
          id
          externalUserId
          name
          username
          avatar
          roles
        }
      }
      totalCount
      page
      pageSize
      totalPages
      hasNextPage
      hasPreviousPage
    }
  }
`;

const MATCH_HISTORY_BY_USER_ID_QUERY = `
  query MatchHistoryByUserId(
    $userId: String!
    $mode: RankedMode
    $seasonId: Int
    $page: Int
    $pageSize: Int
  ) {
    matchHistoryByUserId(
      userId: $userId
      mode: $mode
      seasonId: $seasonId
      page: $page
      pageSize: $pageSize
    ) {
      items {
        matchId
        seasonId
        mode
        status
        startedAt
        endedAt
        durationSecs
        ratingBefore
        ratingAfter
        ratingDelta
        participants {
          userId
          outcome
          ratingBefore
          ratingAfter
          ratingDelta
          placement
          user {
            id
            externalUserId
            name
            username
            avatar
          }
        }
      }
      totalCount
      page
      pageSize
      totalPages
      hasNextPage
      hasPreviousPage
    }
  }
`;

const STATS_BY_USER_ID_QUERY = `
  query StatsByUserId($userId: String!, $seasonId: Int) {
    statsByUserId(userId: $userId, seasonId: $seasonId) {
      userId
      seasonId
      rating
      games
      wins
      losses
      draws
      winRate
      bestStreak
      lastPlayedAt
      duel {
        rank
        seasonId
        mode
        rating
        games
        wins
        losses
        draws
        winRate
        streak
        bestStreak
        lastPlayedAt
      }
      battleRoyale {
        rank
        seasonId
        mode
        rating
        games
        wins
        losses
        draws
        winRate
        streak
        bestStreak
        lastPlayedAt
      }
    }
  }
`;

const SEARCH_USER_QUERY = `
  query SearchUser($query: String!, $page: Int, $pageSize: Int) {
    searchUser(query: $query, page: $page, pageSize: $pageSize) {
      items {
        id
        externalUserId
        name
        username
        avatar
      }
      totalCount
      page
      pageSize
      totalPages
      hasNextPage
      hasPreviousPage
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

function getMyAccountAvatarEndpoint(): string {
  return `${getMyAccountEndpoint()}/user-assets/avatar`;
}

function getSignInRedirectUri(): string {
  return new URL("/auth.html", window.location.origin).toString();
}

const PENDING_PROFILE_UPDATE_KEY = "pendingProfileUpdate";

export interface ProfileUpdatePayload {
  name?: string;
  avatar?: string | null;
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
  hasModeratorRole: boolean;
}

export type RankedMode = "DUEL" | "BATTLE_ROYALE";

export interface RankedUser {
  id: string;
  externalUserId: string;
  name: string;
  username: string;
  avatar: string | null;
  roles?: string[];
}

export interface RankedSeason {
  id: number;
  name: string;
  startedAt: number;
  endedAt: number | null;
  isActive: boolean;
}

export interface LeaderboardEntry {
  rank: number;
  user: RankedUser;
  mode: string | null;
  rating: number;
  games: number;
  wins: number;
  losses: number;
  draws: number;
  winRate: number;
  streak: number;
  bestStreak: number;
  lastPlayedAt: number;
}

export interface LeaderboardPage {
  items: LeaderboardEntry[];
  totalCount: number;
  page: number;
  pageSize: number;
  totalPages: number;
  hasNextPage: boolean;
  hasPreviousPage: boolean;
}

export interface MatchParticipantEntry {
  userId: string;
  user: RankedUser | null;
  outcome: string;
  ratingBefore: number;
  ratingAfter: number;
  ratingDelta: number;
  placement: number | null;
}

export interface MatchHistoryEntry {
  matchId: string;
  seasonId: number;
  mode: string;
  status: string;
  startedAt: number;
  endedAt: number;
  durationSecs: number;
  ratingBefore: number;
  ratingAfter: number;
  ratingDelta: number;
  participants: MatchParticipantEntry[];
}

export interface MatchHistoryPage {
  items: MatchHistoryEntry[];
  totalCount: number;
  page: number;
  pageSize: number;
  totalPages: number;
  hasNextPage: boolean;
  hasPreviousPage: boolean;
}

export interface LeaderboardQueryParams {
  mode?: RankedMode | null;
  seasonId?: number | null;
  page?: number;
  pageSize?: number;
}

export interface MatchHistoryQueryParams {
  userId: string;
  mode?: RankedMode | null;
  seasonId?: number | null;
  page?: number;
  pageSize?: number;
}

export interface PlayerModeStats {
  rank: number;
  seasonId: number | null;
  mode: string;
  rating: number;
  games: number;
  wins: number;
  losses: number;
  draws: number;
  winRate: number;
  streak: number;
  bestStreak: number;
  lastPlayedAt: number;
}

export interface PlayerRankedStats {
  userId: string;
  seasonId: number | null;
  rating: number;
  games: number;
  wins: number;
  losses: number;
  draws: number;
  winRate: number;
  bestStreak: number;
  lastPlayedAt: number;
  duel: PlayerModeStats | null;
  battleRoyale: PlayerModeStats | null;
}

export interface StatsByUserIdQueryParams {
  userId: string;
  seasonId?: number | null;
}

export interface UserPage {
  items: RankedUser[];
  totalCount: number;
  page: number;
  pageSize: number;
  totalPages: number;
  hasNextPage: boolean;
  hasPreviousPage: boolean;
}

export interface SearchUserQueryParams {
  query: string;
  page?: number;
  pageSize?: number;
}

interface GraphQLResponse<T> {
  data?: T | null;
  errors?: Array<{ message?: string }>;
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
  const [discordUserId, setDiscordUserId] = useState<string | null>(null);
  const [syncedUserId, setSyncedUserId] = useState<string | null>(null);
  const [profileVersion, setProfileVersion] = useState(0);
  const isApplyingPendingRef = useRef(false);
  const discordUserIdRef = useRef<string | null>(null);
  const lastSyncedRef = useRef<{ token: string; discordUserId: string | null } | null>(null);

  useEffect(() => {
    if (!core.isElectron()) {
      return;
    }

    let isDisposed = false;
    let unlisten: UnlistenFn | undefined;

    void listen<{
      id: string;
      avatar: string | null;
      username: string;
    } | null>("discord-user", (event) => {
      const nextDiscordUserId = event.payload?.id?.trim() || null;
      discordUserIdRef.current = nextDiscordUserId;
      setDiscordUserId((previous) =>
        previous === nextDiscordUserId ? previous : nextDiscordUserId
      );
    }).then((nextUnlisten) => {
      if (isDisposed) {
        nextUnlisten();
        return;
      }

      unlisten = nextUnlisten;
    });

    return () => {
      isDisposed = true;
      unlisten?.();
    };
  }, []);

  const getAccessToken = useCallback(async () => {
    const token = await getLogtoAccessToken();
    const normalizedToken = token?.trim() || null;

    setAccessToken((previous) => (previous === normalizedToken ? previous : normalizedToken));

    return token;
  }, [getLogtoAccessToken]);

  const syncData = useCallback(
    async (token: string, targetDiscordUserId?: string | null): Promise<string | null> => {
      const resolvedDiscordUserId =
        (targetDiscordUserId === undefined
          ? discordUserIdRef.current
          : targetDiscordUserId
        )?.trim() || null;

      try {
        const requestPayload = resolvedDiscordUserId
          ? {
              query: SYNC_DATA_MUTATION,
              variables: {
                discordUserId: resolvedDiscordUserId,
              },
            }
          : {
              query: SYNC_DATA_MUTATION,
            };

        const response = await fetchApi(API_GRAPHQL_ENDPOINT, {
          method: "POST",
          headers: {
            Authorization: `Bearer ${token}`,
            "Content-Type": "application/json",
          },
          body: JSON.stringify(requestPayload),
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
    },
    []
  );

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
      lastSyncedRef.current = null;
      setSyncedUserId(null);
      return;
    }

    const lastSynced = lastSyncedRef.current;
    if (
      lastSynced?.token === accessToken &&
      (!discordUserId || lastSynced.discordUserId === discordUserId)
    ) {
      return;
    }

    let isDisposed = false;

    void syncData(accessToken, discordUserId).then((id) => {
      if (isDisposed) {
        return;
      }

      if (id !== null) {
        lastSyncedRef.current = { token: accessToken, discordUserId };
        setSyncedUserId(id);
      } else if (lastSynced?.token !== accessToken) {
        setSyncedUserId(null);
      }
    });

    return () => {
      isDisposed = true;
    };
  }, [accessToken, discordUserId, syncData]);

  const uploadAvatar = useCallback(
    async (file: File): Promise<string> => {
      const token = await getAccessToken();
      const formData = new FormData();
      formData.append("file", file);

      const response = await fetchApi(getMyAccountAvatarEndpoint(), {
        method: "POST",
        headers: {
          Authorization: `Bearer ${token}`,
        },
        body: formData,
      });

      if (!response.ok) {
        let errorMessage = "Failed to upload avatar";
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

      const payload = (await response.json()) as { url?: string };
      if (!payload?.url) {
        throw new Error("Logto did not return an avatar URL");
      }

      return payload.url;
    },
    [getAccessToken]
  );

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
      if (payload.avatar !== undefined) {
        requestBody.avatar = payload.avatar;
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
        let errorMessage = `Failed to update profile (${response.status})`;
        try {
          const errorData = (await response.json()) as {
            code?: string;
            message?: string;
            details?: unknown;
          };
          console.error("[API] updateUser error response:", response.status, errorData);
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

      const normalizedToken = token?.trim();
      if (normalizedToken) {
        const syncedId = await syncData(normalizedToken);
        if (syncedId) {
          setSyncedUserId(syncedId);
        }
      }

      setProfileVersion((version) => version + 1);

      return { success: true, data };
    },
    [fetchUser, getAccessToken, signIn, syncData]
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
                    checkDiscordUser(userId: "${id}") { user { id name username avatar } hasPatreonRole hasDeveloperRole hasModeratorRole }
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

  const executeGraphqlQuery = useCallback(
    async <T,>(query: string, variables?: Record<string, unknown>): Promise<T> => {
      const response = await fetchApi(API_GRAPHQL_ENDPOINT, {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
        },
        body: JSON.stringify({
          query,
          variables,
        }),
      });

      if (!response.ok) {
        throw new Error(`GraphQL request failed with status ${response.status}`);
      }

      const payload = (await response.json()) as GraphQLResponse<T>;

      if (payload.errors?.length) {
        const message = payload.errors
          .map((error) => error.message)
          .filter(Boolean)
          .join(", ");
        throw new Error(message || "GraphQL query failed");
      }

      if (!payload.data) {
        throw new Error("Empty GraphQL response");
      }

      return payload.data;
    },
    []
  );

  const getRankedSeasons = useCallback(async (): Promise<RankedSeason[]> => {
    const data = await executeGraphqlQuery<{ seasons: RankedSeason[] }>(SEASONS_QUERY);
    return data.seasons ?? [];
  }, [executeGraphqlQuery]);

  const getLeaderboard = useCallback(
    async ({
      mode = null,
      seasonId = null,
      page = 1,
      pageSize = 20,
    }: LeaderboardQueryParams = {}): Promise<LeaderboardPage> => {
      const data = await executeGraphqlQuery<{ leaderboard: LeaderboardPage }>(LEADERBOARD_QUERY, {
        mode: mode ?? null,
        seasonId: seasonId ?? null,
        page,
        pageSize,
      });

      return data.leaderboard;
    },
    [executeGraphqlQuery]
  );

  const getMatchHistoryByUserId = useCallback(
    async ({
      userId,
      mode = null,
      seasonId = null,
      page = 1,
      pageSize = 20,
    }: MatchHistoryQueryParams): Promise<MatchHistoryPage> => {
      const data = await executeGraphqlQuery<{ matchHistoryByUserId: MatchHistoryPage }>(
        MATCH_HISTORY_BY_USER_ID_QUERY,
        {
          userId,
          mode: mode ?? null,
          seasonId: seasonId ?? null,
          page,
          pageSize,
        }
      );

      return data.matchHistoryByUserId;
    },
    [executeGraphqlQuery]
  );

  const getStatsByUserId = useCallback(
    async ({ userId, seasonId = null }: StatsByUserIdQueryParams): Promise<PlayerRankedStats> => {
      const data = await executeGraphqlQuery<{ statsByUserId: PlayerRankedStats }>(
        STATS_BY_USER_ID_QUERY,
        {
          userId,
          seasonId: seasonId ?? null,
        }
      );

      return data.statsByUserId;
    },
    [executeGraphqlQuery]
  );

  const searchUser = useCallback(
    async ({ query, page = 1, pageSize = 10 }: SearchUserQueryParams): Promise<UserPage> => {
      const data = await executeGraphqlQuery<{ searchUser: UserPage }>(SEARCH_USER_QUERY, {
        query,
        page,
        pageSize,
      });

      return data.searchUser;
    },
    [executeGraphqlQuery]
  );

  return useMemo(
    () => ({
      isAuthenticated,
      accessToken,
      syncedUserId,
      profileVersion,
      getAccessToken,
      fetchUser,
      syncData,
      uploadAvatar,
      updateUser,
      checkDiscordUserById,
      getRankedSeasons,
      getLeaderboard,
      getMatchHistoryByUserId,
      getStatsByUserId,
      searchUser,
      user,
    }),
    [
      accessToken,
      checkDiscordUserById,
      fetchUser,
      getAccessToken,
      getLeaderboard,
      getMatchHistoryByUserId,
      getRankedSeasons,
      getStatsByUserId,
      isAuthenticated,
      profileVersion,
      searchUser,
      syncData,
      syncedUserId,
      updateUser,
      uploadAvatar,
      user,
    ]
  );
}

export default function useApi() {
  return useAppContext().api;
}
