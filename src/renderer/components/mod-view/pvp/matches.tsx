import { Avatar, Button, Chip, Spinner, Table, Tooltip } from "@heroui/react";
import useApi, {
  MatchHistoryEntry,
  MatchHistoryPage,
  RankedMode,
  RankedSeason,
} from "@hooks/use-api";
import { IconArrowLeft, IconRefresh, IconSwords } from "@tabler/icons-react";
import classNames from "classnames";
import { useCallback, useEffect, useMemo, useState } from "react";

import PvpFilters from "./filters";
import PvpPagination from "./pagination";
import SearchPlayer from "./search-player";
import {
  formatDuration,
  formatModeLabel,
  formatUnixTimestamp,
  PVP_PAGE_SIZE,
  SelectedPvpPlayer,
} from "./utils";

function getOutcomeChipColor(outcome: string): "success" | "danger" | "warning" | "default" {
  switch (outcome.toLowerCase()) {
    case "win":
      return "success";
    case "loss":
    case "forfeit":
      return "danger";
    case "draw":
      return "warning";
    default:
      return "default";
  }
}

function formatOutcomeLabel(outcome: string, placement: number | null): string {
  const normalized = outcome.charAt(0).toUpperCase() + outcome.slice(1).toLowerCase();
  return placement !== null ? `${normalized} (#${placement})` : normalized;
}

function formatRatingDelta(delta: number): string {
  if (delta > 0) {
    return `+${delta}`;
  }

  return String(delta);
}

interface PvpMatchesProps {
  selectedPlayer: SelectedPvpPlayer | null;
  onClearSelectedPlayer: () => void;
  onSelectPlayerMatches: (player: SelectedPvpPlayer) => void;
  onSelectPlayerStats: (player: SelectedPvpPlayer) => void;
}

export default function PvpMatches({
  selectedPlayer,
  onClearSelectedPlayer,
  onSelectPlayerMatches,
  onSelectPlayerStats,
}: PvpMatchesProps) {
  const api = useApi();

  const isViewingSelectedPlayer = Boolean(
    selectedPlayer && selectedPlayer.id !== api.syncedUserId
  );
  const targetUserId = selectedPlayer?.id ?? api.syncedUserId ?? null;

  const [mode, setMode] = useState<RankedMode | null>(null);
  const [seasonId, setSeasonId] = useState<number | null>(null);
  const [page, setPage] = useState(1);

  const [seasons, setSeasons] = useState<RankedSeason[]>([]);
  const [isLoadingSeasons, setIsLoadingSeasons] = useState(true);

  const [data, setData] = useState<MatchHistoryPage | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    setPage(1);
  }, [targetUserId]);

  const seasonNameById = useMemo(() => {
    const map = new Map<number, string>();
    for (const season of seasons) {
      map.set(season.id, season.name);
    }
    return map;
  }, [seasons]);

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
        console.error("[PVP MATCHES] Failed to fetch seasons:", fetchError);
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
    if (!targetUserId) {
      setData(null);
      setError(null);
      setIsLoading(false);
      return;
    }

    let isCancelled = false;

    setIsLoading(true);
    setError(null);

    void api
      .getMatchHistoryByUserId({
        userId: targetUserId,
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
          console.error("[PVP MATCHES] Failed to fetch match history:", fetchError);
          setError(
            fetchError instanceof Error ? fetchError.message : "Failed to load match history"
          );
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
  }, [
    api.getMatchHistoryByUserId,
    api.profileVersion,
    targetUserId,
    mode,
    seasonId,
    page,
    reloadToken,
  ]);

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
          <IconSwords size={26} className="text-light shrink-0" />
          <h2 className="text-light text-2xl font-bold text-nier tracking-wide leading-none translate-y-1">
            {isViewingSelectedPlayer && selectedPlayer
              ? `${selectedPlayer.name}'s Matches`
              : "Matches"}
          </h2>

          {isViewingSelectedPlayer ? (
            <Button
              size="sm"
              variant="secondary"
              onPress={onClearSelectedPlayer}
              className="gap-1.5 bg-black/45 hover:bg-light/15 ml-2 px-3 border border-light/20 rounded-xl h-8 font-semibold text-light text-xs"
            >
              <IconArrowLeft size={14} />
              My Matches
            </Button>
          ) : null}
        </div>

        <div className="flex flex-wrap items-center gap-3 ml-auto">
          <SearchPlayer onSelectPlayer={onSelectPlayerMatches} className="w-48" />

          <PvpFilters
            focusPrefix="pvp-matches"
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
            isDisabled={isLoading || !targetUserId}
            onPress={() => setReloadToken((value) => value + 1)}
            aria-label="Refresh matches"
            className="bg-black/45 hover:bg-light/15 border border-light/20 rounded-xl w-10 h-10 text-light"
          >
            <IconRefresh size={16} className={classNames({ "animate-spin": isLoading })} />
          </Button>
        </div>
      </div>

      <div className="flex flex-col flex-1 bg-black/45 border border-light/20 rounded-xl min-h-0 overflow-hidden backdrop-blur-md">
        {!selectedPlayer && !api.isAuthenticated ? (
          <div className="flex flex-col flex-1 justify-center items-center gap-2 p-8 text-center text-light/80">
            <p className="font-semibold text-base text-light">Sign in required</p>
            <p className="text-sm text-light/70">
              Sign in with your YoRHa account to view your ranked match history.
            </p>
          </div>
        ) : !targetUserId ? (
          <div className="flex flex-1 justify-center items-center gap-2.5 p-8 text-light/75 text-sm">
            <Spinner size="sm" color="current" />
            <span>Syncing account data...</span>
          </div>
        ) : error ? (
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
                aria-label="PvP Match History"
                className="w-full text-light [&_th]:rounded-none! [&_td]:rounded-none! [&_tr]:rounded-none!"
              >
                <Table.Header className="bg-[#1f1e1a]! [&_th]:bg-[#1f1e1a]! border-b border-light/15 text-light/70 uppercase text-xs tracking-wider sticky top-0 z-10">
                  <Table.Column id="mode" isRowHeader>
                    Mode
                  </Table.Column>
                  <Table.Column id="season">Season</Table.Column>
                  <Table.Column id="outcome">Outcome</Table.Column>
                  <Table.Column id="rating" className="text-right">
                    Rating
                  </Table.Column>
                  <Table.Column id="participants">Players</Table.Column>
                  <Table.Column id="duration" className="text-right">
                    Duration
                  </Table.Column>
                  <Table.Column id="date" className="text-right">
                    Date
                  </Table.Column>
                </Table.Header>

                <Table.Body
                  items={isLoading && !items.length ? [] : items}
                  renderEmptyState={() => (
                    <div className="flex justify-center items-center py-14 text-light/70 text-sm">
                      {isLoading ? (
                        <div className="flex items-center gap-2.5">
                          <Spinner size="sm" color="current" />
                          <span>Loading matches...</span>
                        </div>
                      ) : (
                        <span>No matches found for the selected filters.</span>
                      )}
                    </div>
                  )}
                >
                  {(match: MatchHistoryEntry) => {
                    const selfParticipant = match.participants.find(
                      (participant) => participant.userId === targetUserId
                    );
                    const outcome = selfParticipant?.outcome ?? match.status;
                    const placement = selfParticipant?.placement ?? null;
                    const seasonName =
                      seasonNameById.get(match.seasonId) ?? `Season #${match.seasonId}`;
                    const otherParticipants = match.participants.filter(
                      (participant) => participant.userId !== targetUserId
                    );
                    const participantList =
                      otherParticipants.length > 0 ? otherParticipants : match.participants;

                    return (
                      <Table.Row
                        id={match.matchId}
                        key={match.matchId}
                        className="border-b border-light/10 hover:bg-light/10 transition-colors"
                      >
                        <Table.Cell className="whitespace-nowrap">
                          <Chip size="sm" variant="soft" className="bg-light/15 text-light text-xs">
                            {formatModeLabel(match.mode)}
                          </Chip>
                        </Table.Cell>

                        <Table.Cell className="text-xs text-light/85 whitespace-nowrap">
                          {seasonName}
                        </Table.Cell>

                        <Table.Cell className="whitespace-nowrap">
                          <Chip
                            size="sm"
                            color={getOutcomeChipColor(outcome)}
                            variant="soft"
                            className="font-semibold text-xs"
                          >
                            {formatOutcomeLabel(outcome, placement)}
                          </Chip>
                        </Table.Cell>

                        <Table.Cell className="text-right whitespace-nowrap text-xs">
                          <span className="text-light/75">{match.ratingBefore}</span>
                          <span className="text-light/50 mx-1">→</span>
                          <span className="font-bold text-light">{match.ratingAfter}</span>
                          <span
                            className={classNames("ml-1.5 font-bold", {
                              "text-emerald-300": match.ratingDelta > 0,
                              "text-rose-300": match.ratingDelta < 0,
                              "text-light/60": match.ratingDelta === 0,
                            })}
                          >
                            ({formatRatingDelta(match.ratingDelta)})
                          </span>
                        </Table.Cell>

                        <Table.Cell>
                          <div className="flex flex-wrap gap-1.5 max-w-80">
                            {participantList.map((participant) => {
                              const name =
                                participant.user?.name ||
                                participant.user?.username ||
                                participant.userId.slice(0, 8);

                              return (
                                <Tooltip key={participant.userId} delay={200}>
                                  <Tooltip.Trigger className="inline-flex">
                                    <button
                                      type="button"
                                      onClick={() =>
                                        onSelectPlayerStats({
                                          id: participant.userId,
                                          name,
                                        })
                                      }
                                      className="p-0 bg-transparent border-none cursor-pointer"
                                    >
                                      <Chip
                                        size="sm"
                                        variant="soft"
                                        className="gap-1.5 bg-light/10 hover:bg-light/20 py-0.5 pr-2.5 pl-1 border border-light/15 text-light text-xs transition-colors"
                                      >
                                        <Avatar className="size-5 shrink-0">
                                          <Avatar.Image
                                            alt={name}
                                            src={participant.user?.avatar ?? undefined}
                                          />
                                          <Avatar.Fallback className="bg-dark font-bold text-[10px] text-light">
                                            {name.slice(0, 2).toUpperCase()}
                                          </Avatar.Fallback>
                                        </Avatar>
                                        {participant.placement !== null ? (
                                          <span className="font-bold text-light/75">
                                            #{participant.placement}
                                          </span>
                                        ) : null}
                                        <span className="font-medium text-light">{name}</span>
                                      </Chip>
                                    </button>
                                  </Tooltip.Trigger>
                                  <Tooltip.Content
                                    showArrow
                                    className="bg-dark border border-light/20 font-semibold text-light text-xs"
                                  >
                                    View stats
                                  </Tooltip.Content>
                                </Tooltip>
                              );
                            })}
                          </div>
                        </Table.Cell>

                        <Table.Cell className="text-right text-xs text-light/80 whitespace-nowrap">
                          {formatDuration(match.durationSecs)}
                        </Table.Cell>

                        <Table.Cell className="text-right text-xs text-light/75 whitespace-nowrap">
                          {formatUnixTimestamp(match.endedAt || match.startedAt)}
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

