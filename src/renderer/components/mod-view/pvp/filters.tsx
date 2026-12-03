import {
  SpatialDropdown,
  SpatialDropdownMenu,
  SpatialDropdownTrigger,
} from "@components/spatial-dropdown";
import {
  Button,
  Chip,
  Dropdown,
  type Key,
  Label,
  ToggleButton,
  ToggleButtonGroup,
} from "@heroui/react";
import { RankedMode, RankedSeason } from "@hooks/use-api";
import {
  IconCalendarEvent,
  IconCheck,
  IconChevronDown,
  IconSwords,
  IconUsers,
} from "@tabler/icons-react";
import classNames from "classnames";

import { isRankedMode } from "./utils";

interface PvpFiltersProps {
  focusPrefix: string;
  mode?: RankedMode | null;
  onModeChange?: (mode: RankedMode | null) => void;
  showModeFilter?: boolean;
  seasonId: number | null;
  onSeasonChange: (seasonId: number | null) => void;
  seasons: RankedSeason[];
  isLoadingSeasons?: boolean;
}

export default function PvpFilters({
  focusPrefix,
  mode = null,
  onModeChange,
  showModeFilter = true,
  seasonId,
  onSeasonChange,
  seasons,
  isLoadingSeasons = false,
}: PvpFiltersProps) {
  const selectedSeason = seasons.find((season) => season.id === seasonId) ?? null;

  const handleModeSelectionChange = (keys: Set<Key>) => {
    const [nextKey] = Array.from(keys);
    onModeChange?.(isRankedMode(nextKey) ? nextKey : null);
  };

  const handleSeasonAction = (key: Key) => {
    if (key === "all") {
      onSeasonChange(null);
      return;
    }

    const parsedId = Number(key);
    onSeasonChange(Number.isNaN(parsedId) ? null : parsedId);
  };

  return (
    <div className="flex flex-wrap items-center gap-3">
      {showModeFilter ? (
        <ToggleButtonGroup
          aria-label="Ranked mode"
          selectionMode="single"
          disallowEmptySelection={false}
          selectedKeys={mode ? new Set<Key>([mode]) : new Set<Key>()}
          onSelectionChange={handleModeSelectionChange}
          size="sm"
          className="flex items-center bg-black/45 p-1 border border-light/20 rounded-xl h-10"
        >
          <ToggleButton
            id="DUEL"
            className={classNames(
              "px-3 h-8 rounded-lg font-semibold text-xs transition-colors cursor-pointer",
              mode === "DUEL"
                ? "bg-light text-dark"
                : "bg-transparent text-light/85 hover:bg-light/15"
            )}
          >
            <IconSwords size={15} />
            Duel
          </ToggleButton>
          <ToggleButton
            id="BATTLE_ROYALE"
            className={classNames(
              "px-3 h-8 rounded-lg font-semibold text-xs transition-colors cursor-pointer",
              mode === "BATTLE_ROYALE"
                ? "bg-light text-dark"
                : "bg-transparent text-light/85 hover:bg-light/15"
            )}
          >
            <IconUsers size={15} />
            Battle Royale
          </ToggleButton>
        </ToggleButtonGroup>
      ) : null}

      <SpatialDropdown
        placement="bottom start"
        popoverClassName="bg-light p-0 rounded-xl min-w-52 shadow-lg"
      >
        <SpatialDropdownTrigger focusKey={`${focusPrefix}-season-dropdown`}>
          <Button
            size="sm"
            variant="secondary"
            isDisabled={isLoadingSeasons}
            className="gap-2 bg-black/45 hover:bg-light/15 px-3 border border-light/20 rounded-xl h-10 font-semibold text-light text-xs"
          >
            <IconCalendarEvent size={15} />
            <span>{selectedSeason ? selectedSeason.name : "All Seasons"}</span>
            <IconChevronDown size={15} className="opacity-75" />
          </Button>
        </SpatialDropdownTrigger>
        <SpatialDropdownMenu
          aria-label="Season filter"
          className="p-1 max-h-72 overflow-y-auto"
          onAction={handleSeasonAction}
        >
          <Dropdown.Item
            id="all"
            key="all"
            textValue="All Seasons"
            className={classNames(
              "flex items-center justify-between gap-2 outline-hidden text-left tab-button rounded-md!",
              { active: seasonId === null }
            )}
          >
            <Label className="font-bold">All Seasons</Label>
            {seasonId === null ? <IconCheck size={14} /> : null}
          </Dropdown.Item>
          {seasons.map((season) => {
            const isSelected = season.id === seasonId;

            return (
              <Dropdown.Item
                id={String(season.id)}
                key={String(season.id)}
                textValue={season.name}
                className={classNames(
                  "flex items-center justify-between gap-2 outline-hidden text-left tab-button rounded-md!",
                  { active: isSelected }
                )}
              >
                <div className="flex items-center gap-2">
                  <Label className="font-bold">{season.name}</Label>
                  {season.isActive ? (
                    <Chip size="sm" color="success" variant="soft" className="h-5 text-[10px]">
                      Active
                    </Chip>
                  ) : null}
                </div>
                {isSelected ? <IconCheck size={14} /> : null}
              </Dropdown.Item>
            );
          })}
        </SpatialDropdownMenu>
      </SpatialDropdown>
    </div>
  );
}
