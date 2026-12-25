import RoleBadges, { RoleAvatarBadge } from "@components/role-badges";
import { Avatar, Button, Chip, Spinner, Table, Tooltip } from "@heroui/react";
import useApi, {
  LeaderboardEntry,
  LeaderboardPage,
  RankedMode,
  RankedSeason,
} from "@hooks/use-api";
import { IconChartBar, IconRefresh, IconSwords, IconTrophy } from "@tabler/icons-react";
import classNames from "classnames";
import { useCallback, useEffect, useState } from "react";

import PvpFilters from "./filters";
import PvpPagination from "./pagination";
import SearchPlayer from "./search-player";
import { formatUnixTimestamp, PVP_PAGE_SIZE, SelectedPvpPlayer } from "./utils";

function getRankBadgeClass(rank: number): string {
  if (rank === 1) {
    return "bg-amber-400/25 text-amber-200 border border-amber-300/40";
  }

  if (rank === 2) {
    return "bg-zinc-300/25 text-zinc-100 border border-zinc-200/40";
  }

  if (rank === 3) {
    return "bg-orange-400/25 text-orange-200 border border-orange-300/40";
  }

  return "text-light/85";
}

function getDisplayName(entry: LeaderboardEntry): string {
  return entry.user.name || entry.user.username || "Unknown";
}

interface PvpLeaderboardProps {
  onSelectPlayerMatches: (player: SelectedPvpPlayer) => void;
  onSelectPlayerStats: (player: SelectedPvpPlayer) => void;
}

export default function PvpLeaderboard({
  onSelectPlayerMatches,
  onSelectPlayerStats,
}: PvpLeaderboardProps) {
  const api = useApi();

  const [mode, setMode] = useState<RankedMode | null>(null);
  const [seasonId, setSeasonId] = useState<number | null>(null);
  const [page, setPage] = useState(1);

  const [seasons, setSeasons] = useState<RankedSeason[]>([]);
  const [isLoadingSeasons, setIsLoadingSeasons] = useState(true);

  const [data, setData] = useState<LeaderboardPage | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    let isCancelled = false;

    setIsLoadingSeasons(true);
    void api
      .getRankedSeasons()
      .then((nextSeasons) => {
        if (!isCancelled) {
          setSeasons(nextSeasons);
        }
      })
      .catch((fetchError) => {
        console.error("[PVP LEADERBOARD] Failed to fetch seasons:", fetchError);
      })
      .finally(() => {
        if (!isCancelled) {
          setIsLoadingSeasons(false);
        }
      });

    return () => {
      isCancelled = true;
    };
  }, [api.getRankedSeasons]);

  useEffect(() => {
    let isCancelled = false;

    setIsLoading(true);
    setError(null);

    void api
      .getLeaderboard({
        mode,
        seasonId,
        page,
        pageSize: PVP_PAGE_SIZE,
      })
      .then((result) => {
        if (!isCancelled) {
          setData(result);
        }
      })
      .catch((fetchError) => {
        if (!isCancelled) {
          console.error("[PVP LEADERBOARD] Failed to fetch leaderboard:", fetchError);
          setError(fetchError instanceof Error ? fetchError.message : "Failed to load leaderboard");
        }
      })
      .finally(() => {
        if (!isCancelled) {
          setIsLoading(false);
        }
      });

    return () => {
      isCancelled = true;
    };
  }, [api.getLeaderboard, api.profileVersion, mode, seasonId, page, reloadToken]);

  const handleModeChange = useCallback((nextMode: RankedMode | null) => {
    setMode(nextMode);
    setPage(1);
  }, []);

  const handleSeasonChange = useCallback((nextSeasonId: number | null) => {
    setSeasonId(nextSeasonId);
    setPage(1);
  }, []);

  const items = data?.items ?? [];

  return (
    <div className="flex flex-col flex-1 gap-4 w-full min-h-0 overflow-hidden select-none">
      <div className="flex flex-wrap justify-between items-center gap-3 w-full">
        <div className="flex items-center gap-2.5 h-10">
          <IconTrophy size={26} className="text-light shrink-0" />
          <h2 className="text-light text-2xl font-bold text-nier tracking-wide leading-none translate-y-1">
            Leaderboard
          </h2>
        </div>

        <div className="flex flex-wrap items-center gap-3 ml-auto">
          <SearchPlayer onSelectPlayer={onSelectPlayerMatches} className="w-48" />

          <PvpFilters
            focusPrefix="pvp-leaderboard"
            mode={mode}
            onModeChange={handleModeChange}
            seasonId={seasonId}
            onSeasonChange={handleSeasonChange}
            seasons={seasons}
            isLoadingSeasons={isLoadingSeasons}
          />

          <Button
            size="sm"
            variant="secondary"
            isIconOnly
            isDisabled={isLoading}
            onPress={() => setReloadToken((value) => value + 1)}
            aria-label="Refresh leaderboard"
            className="bg-black/45 hover:bg-light/15 border border-light/20 rounded-xl w-10 h-10 text-light"
          >
            <IconRefresh size={16} className={classNames({ "animate-spin": isLoading })} />
          </Button>
        </div>
      </div>

      <div className="flex flex-col flex-1 bg-black/45 border border-light/20 rounded-xl min-h-0 overflow-hidden backdrop-blur-md">
        {error ? (
          <div className="flex flex-col flex-1 justify-center items-center gap-3 p-8 text-center">
            <p className="text-danger text-sm font-semibold">{error}</p>
            <Button
              size="sm"
              className="rounded-lg tab-button"
              onPress={() => setReloadToken((value) => value + 1)}
            >
              Retry
            </Button>
          </div>
        ) : (
          <Table className="flex flex-col flex-1 min-h-0 bg-transparent shadow-none p-0 rounded-none">
            <Table.ScrollContainer className="flex-1 min-h-0 overflow-auto">
              <Table.Content
                aria-label="PvP Leaderboard"
                className="w-full text-light [&_th]:rounded-none! [&_td]:rounded-none! [&_tr]:rounded-none!"
              >
                <Table.Header className="bg-[#1f1e1a]! [&_th]:bg-[#1f1e1a]! border-b border-light/15 text-light/70 uppercase text-xs tracking-wider sticky top-0 z-10">
                  <Table.Column id="rank" className="w-16 text-center">
                    #
                  </Table.Column>
                  <Table.Column id="player" isRowHeader>
                    Player
                  </Table.Column>
                  <Table.Column id="rating" className="text-right">
                    Rating
                  </Table.Column>
                  <Table.Column id="record" className="text-right">
                    W / L / D
                  </Table.Column>
                  <Table.Column id="winRate" className="text-right">
                    Win Rate
                  </Table.Column>
                  <Table.Column id="streak" className="text-right">
                    Streak
                  </Table.Column>
                  <Table.Column id="lastPlayed" className="text-right">
                    Last Played
                  </Table.Column>
                  <Table.Column id="actions" className="w-24 text-right">
                    Actions
                  </Table.Column>
                </Table.Header>

                <Table.Body
                  items={isLoading && !items.length ? [] : items}
                  renderEmptyState={() => (
                    <div className="flex justify-center items-center py-14 text-light/70 text-sm">
                      {isLoading ? (
                        <div className="flex items-center gap-2.5">
                          <Spinner size="sm" color="current" />
                          <span>Loading leaderboard...</span>
                        </div>
                      ) : (
                        <span>No leaderboard entries found for the selected filters.</span>
                      )}
                    </div>
                  )}
                >
                  {(entry: LeaderboardEntry) => {
                    const displayName = getDisplayName(entry);
                    const isCurrentUser =
                      Boolean(api.syncedUserId) && entry.user.id === api.syncedUserId;

                    return (
                      <Table.Row
                        id={`${entry.user.id}-${entry.rank}`}
                        key={`${entry.user.id}-${entry.rank}`}
                        onAction={() =>
                          onSelectPlayerMatches({
                            id: entry.user.id,
                            name: displayName,
                          })
                        }
                        className={classNames(
                          "border-b border-light/10 hover:bg-light/10 transition-colors cursor-pointer",
                          {
                            "bg-light/15": isCurrentUser,
                          }
                        )}
                      >
                        <Table.Cell className="text-center">
                          <span
                            className={classNames(
                              "inline-flex justify-center items-center px-2 py-0.5 rounded-md font-bold text-xs min-w-8",
                              getRankBadgeClass(entry.rank)
                            )}
                          >
                            #{entry.rank}
                          </span>
                        </Table.Cell>

                        <Table.Cell>
                          <div className="flex items-center gap-2.5">
                            <div className="relative shrink-0">
                              <Avatar className="size-8 shrink-0">
                                <Avatar.Image
                                  alt={displayName}
                                  src={entry.user.avatar ?? undefined}
                                />
                                <Avatar.Fallback className="bg-dark text-light text-xs font-bold">
                                  {displayName.slice(0, 2).toUpperCase()}
                                </Avatar.Fallback>
                              </Avatar>
                              <RoleAvatarBadge roles={entry.user.roles} size={11} />
                            </div>
                            <div className="flex flex-col min-w-0">
                              <div className="flex flex-wrap items-center gap-1.5">
                                <span className="font-semibold text-light text-sm truncate">
                                  {displayName}
                                </span>
                                {isCurrentUser ? (
                                  <Chip
                                    size="sm"
                                    color="accent"
                                    variant="soft"
                                    className="h-5 text-[10px]"
                                  >
                                    You
                                  </Chip>
                                ) : null}
                                <RoleBadges roles={entry.user.roles} variant="dark" />
                              </div>
                              {entry.user.username && entry.user.username !== displayName ? (
                                <span className="text-light/60 text-xs truncate">
                                  @{entry.user.username}
                                </span>
                              ) : null}
                            </div>
                          </div>
                        </Table.Cell>

                        <Table.Cell className="text-right font-bold text-light">
                          {entry.rating}
                        </Table.Cell>

                        <Table.Cell className="text-right text-xs">
                          <span className="text-emerald-300 font-semibold">{entry.wins}W</span>
                          <span className="text-light/50 mx-1">/</span>
                          <span className="text-rose-300 font-semibold">{entry.losses}L</span>
                          <span className="text-light/50 mx-1">/</span>
                          <span className="text-light/75 font-semibold">{entry.draws}D</span>
                          <span className="text-light/50 ml-1.5">({entry.games})</span>
                        </Table.Cell>

                        <Table.Cell className="text-right text-sm font-medium text-light">
                          {entry.winRate.toFixed(1)}%
                        </Table.Cell>

                        <Table.Cell className="text-right text-xs text-light/85">
                          <span className="font-semibold">{entry.streak}</span>
                          <span className="text-light/55 ml-1">(best {entry.bestStreak})</span>
                        </Table.Cell>

                        <Table.Cell className="text-right text-xs text-light/75 whitespace-nowrap">
                          {formatUnixTimestamp(entry.lastPlayedAt)}
                        </Table.Cell>

                        <Table.Cell className="text-right">
                          <div
                            className="inline-flex justify-end items-center gap-1.5"
                            onClick={(event) => event.stopPropagation()}
                            onPointerDown={(event) => event.stopPropagation()}
                          >
                            <Tooltip delay={200}>
                              <Button
                                size="sm"
                                variant="secondary"
                                isIconOnly
                                aria-label={`View ${displayName}'s matches`}
                                className="bg-light/10 hover:bg-light/25 border border-light/15 rounded-lg w-7 h-7 min-w-7 text-light cursor-pointer"
                                onPress={() =>
                                  onSelectPlayerMatches({
                                    id: entry.user.id,
                                    name: displayName,
                                  })
                                }
                              >
                                <IconSwords size={14} />
                              </Button>
                              <Tooltip.Content
                                placement="top"
                                showArrow
                                className="bg-dark border border-light/20 font-semibold text-light text-xs"
                              >
                                View matches
                              </Tooltip.Content>
                            </Tooltip>

                            <Tooltip delay={200}>
                              <Button
                                size="sm"
                                variant="secondary"
                                isIconOnly
                                aria-label={`View ${displayName}'s stats`}
                                className="bg-light/10 hover:bg-light/25 border border-light/15 rounded-lg w-7 h-7 min-w-7 text-light cursor-pointer"
                                onPress={() =>
                                  onSelectPlayerStats({
                                    id: entry.user.id,
                                    name: displayName,
                                  })
                                }
                              >
                                <IconChartBar size={14} />
                              </Button>
                              <Tooltip.Content
                                placement="top"
                                showArrow
                                className="bg-dark border border-light/20 font-semibold text-light text-xs"
                              >
                                View stats
                              </Tooltip.Content>
                            </Tooltip>
                          </div>
                        </Table.Cell>
                      </Table.Row>
                    );
                  }}
                </Table.Body>
              </Table.Content>
            </Table.ScrollContainer>

            {data && data.totalCount > 0 ? (
              <Table.Footer className="p-0">
                <PvpPagination
                  page={data.page}
                  pageSize={data.pageSize}
                  totalCount={data.totalCount}
                  totalPages={data.totalPages}
                  hasPreviousPage={data.hasPreviousPage}
                  hasNextPage={data.hasNextPage}
                  isLoading={isLoading}
                  onPageChange={setPage}
                />
              </Table.Footer>
            ) : null}
          </Table>
        )}
      </div>
    </div>
  );
}
