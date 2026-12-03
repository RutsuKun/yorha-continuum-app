import { Button, Chip, Spinner } from "@heroui/react";
import useApi, { PlayerModeStats, PlayerRankedStats, RankedSeason } from "@hooks/use-api";
import {
  IconArrowLeft,
  IconChartBar,
  IconFlame,
  IconRefresh,
  IconSwords,
  IconTrophy,
  IconUsers,
} from "@tabler/icons-react";
import classNames from "classnames";
import { ReactNode, useEffect, useState } from "react";

import PvpFilters from "./filters";
import SearchPlayer from "./search-player";
import { formatUnixTimestamp, SelectedPvpPlayer } from "./utils";

interface ModeStatsCardProps {
  title: string;
  icon: ReactNode;
  stats: PlayerModeStats | null;
}

function ModeStatsCard({ title, icon, stats }: ModeStatsCardProps) {
  const clampedWinRate = stats ? Math.min(Math.max(stats.winRate, 0), 100) : 0;

  return (
    <div className="flex flex-col gap-4 bg-black/45 p-5 border border-light/20 rounded-xl backdrop-blur-md">
      <div className="flex justify-between items-center gap-3 pb-3 border-b border-light/15">
        <div className="flex items-center gap-2.5 text-light">
          {icon}
          <h3 className="font-bold text-lg tracking-wide">{title}</h3>
        </div>

        {stats && stats.rank > 0 ? (
          <Chip size="sm" variant="soft" className="bg-light/15 font-bold text-light text-xs">
            Rank #{stats.rank}
          </Chip>
        ) : (
          <Chip size="sm" variant="soft" className="bg-light/10 text-light/60 text-xs">
            Unranked
          </Chip>
        )}
      </div>

      {stats ? (
        <>
          <div className="grid grid-cols-2 sm:grid-cols-3 gap-3">
            <div className="bg-black/35 p-3 border border-light/10 rounded-lg">
              <div className="text-light/60 text-xs uppercase tracking-wider">Rating</div>
              <div className="mt-1 font-bold text-light text-2xl">{stats.rating}</div>
            </div>

            <div className="bg-black/35 p-3 border border-light/10 rounded-lg">
              <div className="text-light/60 text-xs uppercase tracking-wider">Win Rate</div>
              <div className="mt-1 font-bold text-light text-2xl">
                {stats.winRate.toFixed(1)}%
              </div>
            </div>

            <div className="col-span-2 sm:col-span-1 bg-black/35 p-3 border border-light/10 rounded-lg">
              <div className="text-light/60 text-xs uppercase tracking-wider">Games</div>
              <div className="mt-1 font-bold text-light text-2xl">{stats.games}</div>
            </div>
          </div>

          <div className="flex flex-col gap-1.5">
            <div className="flex justify-between items-center text-xs">
              <span className="text-light/70">Record</span>
              <span>
                <span className="font-semibold text-emerald-300">{stats.wins}W</span>
                <span className="mx-1 text-light/45">/</span>
                <span className="font-semibold text-rose-300">{stats.losses}L</span>
                <span className="mx-1 text-light/45">/</span>
                <span className="font-semibold text-light/80">{stats.draws}D</span>
              </span>
            </div>
            <div className="bg-light/10 rounded-full w-full h-2 overflow-hidden">
              <div
                className="bg-emerald-400/80 rounded-full h-full transition-all"
                style={{ width: `${clampedWinRate}%` }}
              />
            </div>
          </div>

          <div className="grid grid-cols-2 gap-3 pt-2 border-t border-light/10 text-xs">
            <div className="flex flex-col gap-0.5">
              <span className="text-light/60">Current / Best Streak</span>
              <span className="font-semibold text-light">
                {stats.streak} <span className="text-light/55">(best {stats.bestStreak})</span>
              </span>
            </div>

            <div className="flex flex-col gap-0.5 text-right">
              <span className="text-light/60">Last Played</span>
              <span className="font-medium text-light/85">
                {formatUnixTimestamp(stats.lastPlayedAt)}
              </span>
            </div>
          </div>
        </>
      ) : (
        <div className="flex flex-1 justify-center items-center py-10 text-light/60 text-sm text-center">
          No {title.toLowerCase()} matches played yet.
        </div>
      )}
    </div>
  );
}

interface PvpStatsProps {
  selectedPlayer: SelectedPvpPlayer | null;
  onClearSelectedPlayer: () => void;
  onSelectPlayerStats: (player: SelectedPvpPlayer) => void;
}

export default function PvpStats({
  selectedPlayer,
  onClearSelectedPlayer,
  onSelectPlayerStats,
}: PvpStatsProps) {
  const api = useApi();

  const isViewingSelectedPlayer = Boolean(
    selectedPlayer && selectedPlayer.id !== api.syncedUserId
  );
  const targetUserId = selectedPlayer?.id ?? api.syncedUserId ?? null;

  const [seasonId, setSeasonId] = useState<number | null>(null);
  const [seasons, setSeasons] = useState<RankedSeason[]>([]);
  const [isLoadingSeasons, setIsLoadingSeasons] = useState(true);

  const [stats, setStats] = useState<PlayerRankedStats | null>(null);
  const [isLoading, setIsLoading] = useState(false);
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
        console.error("[PVP STATS] Failed to fetch seasons:", fetchError);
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
      setStats(null);
      setError(null);
      setIsLoading(false);
      return;
    }

    let isCancelled = false;

    setIsLoading(true);
    setError(null);

    void api
      .getStatsByUserId({
        userId: targetUserId,
        seasonId,
      })
      .then((result) => {
        if (!isCancelled) {
          setStats(result);
        }
      })
      .catch((fetchError) => {
        if (!isCancelled) {
          console.error("[PVP STATS] Failed to fetch stats:", fetchError);
          setError(fetchError instanceof Error ? fetchError.message : "Failed to load statistics");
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
  }, [api.getStatsByUserId, api.profileVersion, targetUserId, seasonId, reloadToken]);

  const clampedOverallWinRate = stats ? Math.min(Math.max(stats.winRate, 0), 100) : 0;

  return (
    <div className="flex flex-col flex-1 gap-4 w-full min-h-0 overflow-hidden select-none">
      <div className="flex flex-wrap justify-between items-center gap-3 w-full">
        <div className="flex items-center gap-2.5 h-10">
          <IconChartBar size={26} className="text-light shrink-0" />
          <h2 className="text-light text-2xl font-bold text-nier tracking-wide leading-none translate-y-1">
            {isViewingSelectedPlayer && selectedPlayer
              ? `${selectedPlayer.name}'s Stats`
              : "Stats"}
          </h2>

          {isViewingSelectedPlayer ? (
            <Button
              size="sm"
              variant="secondary"
              onPress={onClearSelectedPlayer}
              className="gap-1.5 bg-black/45 hover:bg-light/15 ml-2 px-3 border border-light/20 rounded-xl h-8 font-semibold text-light text-xs"
            >
              <IconArrowLeft size={14} />
              My Stats
            </Button>
          ) : null}
        </div>

        <div className="flex flex-wrap items-center gap-3 ml-auto">
          <SearchPlayer onSelectPlayer={onSelectPlayerStats} className="w-52" />

          <PvpFilters
            focusPrefix="pvp-stats"
            showModeFilter={false}
            seasonId={seasonId}
            onSeasonChange={setSeasonId}
            seasons={seasons}
            isLoadingSeasons={isLoadingSeasons}
          />

          <Button
            size="sm"
            variant="secondary"
            isIconOnly
            isDisabled={isLoading || !targetUserId}
            onPress={() => setReloadToken((value) => value + 1)}
            aria-label="Refresh statistics"
            className="bg-black/45 hover:bg-light/15 border border-light/20 rounded-xl w-10 h-10 text-light"
          >
            <IconRefresh size={16} className={classNames({ "animate-spin": isLoading })} />
          </Button>
        </div>
      </div>

      {!selectedPlayer && !api.isAuthenticated ? (
        <div className="flex flex-col flex-1 justify-center items-center gap-2 bg-black/45 p-8 border border-light/20 rounded-xl text-center text-light/80 backdrop-blur-md">
          <p className="font-semibold text-base text-light">Sign in required</p>
          <p className="text-sm text-light/70">
            Sign in with your YoRHa account to view your ranked statistics.
          </p>
        </div>
      ) : !targetUserId ? (
        <div className="flex flex-1 justify-center items-center gap-2.5 bg-black/45 p-8 border border-light/20 rounded-xl text-light/75 text-sm backdrop-blur-md">
          <Spinner size="sm" color="current" />
          <span>Syncing account data...</span>
        </div>
      ) : error ? (
        <div className="flex flex-col flex-1 justify-center items-center gap-3 bg-black/45 p-8 border border-light/20 rounded-xl text-center backdrop-blur-md">
          <p className="font-semibold text-danger text-sm">{error}</p>
          <Button
            size="sm"
            className="rounded-lg tab-button"
            onPress={() => setReloadToken((value) => value + 1)}
          >
            Retry
          </Button>
        </div>
      ) : isLoading && !stats ? (
        <div className="flex flex-1 justify-center items-center gap-2.5 bg-black/45 p-8 border border-light/20 rounded-xl text-light/75 text-sm backdrop-blur-md">
          <Spinner size="sm" color="current" />
          <span>Loading statistics...</span>
        </div>
      ) : stats ? (
        <div className="flex flex-col flex-1 gap-4 min-h-0 overflow-y-auto pr-1">
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3">
            <div className="flex flex-col justify-between gap-2 bg-black/45 p-4 border border-light/20 rounded-xl backdrop-blur-md">
              <div className="flex justify-between items-center text-light/65 text-xs uppercase tracking-wider">
                <span>Global Rating</span>
                <IconTrophy size={16} className="text-amber-300" />
              </div>
              <div className="font-bold text-light text-3xl">{stats.rating}</div>
              <div className="text-light/55 text-xs">Unified Elo rating</div>
            </div>

            <div className="flex flex-col justify-between gap-2 bg-black/45 p-4 border border-light/20 rounded-xl backdrop-blur-md">
              <div className="flex justify-between items-center text-light/65 text-xs uppercase tracking-wider">
                <span>Matches</span>
                <IconSwords size={16} className="text-light/75" />
              </div>
              <div className="font-bold text-light text-3xl">{stats.games}</div>
              <div className="text-xs">
                <span className="font-semibold text-emerald-300">{stats.wins}W</span>
                <span className="mx-1 text-light/45">/</span>
                <span className="font-semibold text-rose-300">{stats.losses}L</span>
                <span className="mx-1 text-light/45">/</span>
                <span className="font-semibold text-light/80">{stats.draws}D</span>
              </div>
            </div>

            <div className="flex flex-col justify-between gap-2 bg-black/45 p-4 border border-light/20 rounded-xl backdrop-blur-md">
              <div className="flex justify-between items-center text-light/65 text-xs uppercase tracking-wider">
                <span>Win Rate</span>
                <IconChartBar size={16} className="text-emerald-300" />
              </div>
              <div className="font-bold text-light text-3xl">{stats.winRate.toFixed(1)}%</div>
              <div className="bg-light/10 rounded-full w-full h-1.5 overflow-hidden">
                <div
                  className="bg-emerald-400/80 rounded-full h-full transition-all"
                  style={{ width: `${clampedOverallWinRate}%` }}
                />
              </div>
            </div>

            <div className="flex flex-col justify-between gap-2 bg-black/45 p-4 border border-light/20 rounded-xl backdrop-blur-md">
              <div className="flex justify-between items-center text-light/65 text-xs uppercase tracking-wider">
                <span>Best Streak</span>
                <IconFlame size={16} className="text-orange-300" />
              </div>
              <div className="font-bold text-light text-3xl">{stats.bestStreak}</div>
              <div className="text-light/55 text-xs truncate">
                Last played: {formatUnixTimestamp(stats.lastPlayedAt)}
              </div>
            </div>
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            <ModeStatsCard
              title="Duel"
              icon={<IconSwords size={20} />}
              stats={stats.duel}
            />
            <ModeStatsCard
              title="Battle Royale"
              icon={<IconUsers size={20} />}
              stats={stats.battleRoyale}
            />
          </div>
        </div>
      ) : null}
    </div>
  );
}
