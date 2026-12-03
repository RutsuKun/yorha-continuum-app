import { Avatar, Button, ComboBox, Input, type Key, ListBox, Spinner } from "@heroui/react";
import useApi, { RankedUser, UserPage } from "@hooks/use-api";
import { IconChevronLeft, IconChevronRight, IconSearch } from "@tabler/icons-react";
import { useCallback, useEffect, useState } from "react";

import { SelectedPvpPlayer } from "./utils";

const SEARCH_PAGE_SIZE = 10;
const SEARCH_DEBOUNCE_MS = 250;

interface SearchPlayerProps {
  onSelectPlayer: (player: SelectedPvpPlayer) => void;
  placeholder?: string;
  className?: string;
}

function getUserDisplayName(user: RankedUser): string {
  return user.name || user.username || user.id.slice(0, 8);
}

export default function SearchPlayer({
  onSelectPlayer,
  placeholder = "Search player...",
  className = "w-52",
}: SearchPlayerProps) {
  const api = useApi();

  const [inputValue, setInputValue] = useState("");
  const [debouncedQuery, setDebouncedQuery] = useState("");
  const [isOpen, setIsOpen] = useState(false);
  const [page, setPage] = useState(1);

  const [data, setData] = useState<UserPage | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const hasQuery = inputValue.trim().length > 0;

  useEffect(() => {
    const trimmed = inputValue.trim();

    if (!trimmed) {
      setDebouncedQuery("");
      setData(null);
      setError(null);
      setIsLoading(false);
      return;
    }

    const timer = window.setTimeout(() => {
      setDebouncedQuery(trimmed);
    }, SEARCH_DEBOUNCE_MS);

    return () => {
      window.clearTimeout(timer);
    };
  }, [inputValue]);

  useEffect(() => {
    if (!debouncedQuery) {
      setData(null);
      setError(null);
      setIsLoading(false);
      return;
    }

    let isCancelled = false;

    setIsLoading(true);
    setError(null);

    void api
      .searchUser({
        query: debouncedQuery,
        page,
        pageSize: SEARCH_PAGE_SIZE,
      })
      .then((result) => {
        if (!isCancelled) {
          setData(result);
        }
      })
      .catch((fetchError) => {
        if (!isCancelled) {
          console.error("[SEARCH PLAYER] Failed to search users:", fetchError);
          setError(fetchError instanceof Error ? fetchError.message : "Failed to search players");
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
  }, [api.searchUser, debouncedQuery, page]);

  const items = hasQuery ? (data?.items ?? []) : [];

  const handleInputChange = useCallback((value: string) => {
    setInputValue(value);
    setPage(1);
    setIsOpen(value.trim().length > 0);
  }, []);

  const handleOpenChange = useCallback(
    (nextOpen: boolean) => {
      setIsOpen(nextOpen && inputValue.trim().length > 0);
    },
    [inputValue]
  );

  const handleSelectionChange = useCallback(
    (key: Key | null) => {
      if (key === null) {
        return;
      }

      const selectedUser = items.find((item) => item.id === String(key));
      if (!selectedUser) {
        return;
      }

      onSelectPlayer({
        id: selectedUser.id,
        name: getUserDisplayName(selectedUser),
      });
      setInputValue("");
      setDebouncedQuery("");
      setData(null);
      setError(null);
      setPage(1);
      setIsOpen(false);

      if (document.activeElement instanceof HTMLElement) {
        document.activeElement.blur();
      }
    },
    [items, onSelectPlayer]
  );

  return (
    <ComboBox
      aria-label="Search player"
      items={items}
      inputValue={inputValue}
      onInputChange={handleInputChange}
      value={null}
      onChange={handleSelectionChange}
      onOpenChange={handleOpenChange}
      allowsEmptyCollection
      menuTrigger="input"
      className={className}
    >
      <ComboBox.InputGroup className="flex items-center bg-black/45 px-2.5 border border-light/20 focus-within:border-light/45 rounded-xl h-10 text-light outline-none! ring-0! transition-colors">
        <Input
          placeholder={placeholder}
          className="bg-transparent! shadow-none! pl-1! pr-1! py-0! border-none! rounded-none! caret-light outline-none! ring-0! focus:outline-none! focus:ring-0! data-[focused]:outline-none! data-[focused]:ring-0! data-[focus-visible]:outline-none! data-[focus-visible]:ring-0! w-full min-w-0 text-light! placeholder:text-light/50! text-xs!"
        />
        <ComboBox.Trigger
          isDisabled={!hasQuery}
          className="text-light/65 pointer-events-none shrink-0"
        >
          {isLoading ? (
            <Spinner size="sm" color="current" className="size-3.5 text-light/70" />
          ) : (
            <IconSearch size={15} />
          )}
        </ComboBox.Trigger>
      </ComboBox.InputGroup>

      <ComboBox.Popover
        isOpen={isOpen && hasQuery}
        placement="bottom end"
        className="bg-light shadow-xl p-0 border border-dark/20 rounded-xl w-72 overflow-hidden text-dark"
      >
        {error ? (
          <div className="p-3 text-danger text-xs text-center">{error}</div>
        ) : (
          <ListBox
            items={items}
            className="p-1 max-h-64 overflow-y-auto"
            renderEmptyState={() => (
              <div className="flex justify-center items-center py-6 text-dark/70 text-xs">
                {isLoading ? (
                  <div className="flex items-center gap-2">
                    <Spinner size="sm" color="current" />
                    <span>Searching...</span>
                  </div>
                ) : (
                  <span>No players found</span>
                )}
              </div>
            )}
          >
            {(user: RankedUser) => {
              const displayName = getUserDisplayName(user);

              return (
                <ListBox.Item
                  id={user.id}
                  key={user.id}
                  textValue={`${displayName} ${user.username}`}
                  className="flex items-center gap-2.5 px-2 py-1.5 rounded-lg outline-hidden tab-button cursor-pointer"
                >
                  <Avatar className="size-7 shrink-0">
                    <Avatar.Image alt={displayName} src={user.avatar ?? undefined} />
                    <Avatar.Fallback className="bg-dark font-bold text-[10px] text-light">
                      {displayName.slice(0, 2).toUpperCase()}
                    </Avatar.Fallback>
                  </Avatar>
                  <div className="flex flex-col min-w-0 text-left">
                    <span className="font-bold text-xs truncate">{displayName}</span>
                    {user.username && user.username !== displayName ? (
                      <span className="opacity-70 text-[11px] truncate">@{user.username}</span>
                    ) : null}
                  </div>
                </ListBox.Item>
              );
            }}
          </ListBox>
        )}

        {data && data.totalCount > 0 ? (
          <div
            className="flex justify-between items-center gap-2 bg-dark/10 px-2.5 py-1.5 border-t border-dark/15 text-dark text-xs"
            onMouseDown={(event) => event.preventDefault()}
          >
            <span className="font-medium text-dark/75">
              Page {data.page} / {Math.max(data.totalPages, 1)} ({data.totalCount})
            </span>
            <div className="flex items-center gap-1">
              <Button
                size="sm"
                variant="secondary"
                isIconOnly
                isDisabled={!data.hasPreviousPage || isLoading}
                aria-label="Previous search page"
                onPress={() => setPage((current) => Math.max(1, current - 1))}
                className="bg-dark/10 hover:bg-dark hover:text-light disabled:opacity-40 rounded-md w-6 h-6 min-w-6 text-dark cursor-pointer"
              >
                <IconChevronLeft size={14} />
              </Button>
              <Button
                size="sm"
                variant="secondary"
                isIconOnly
                isDisabled={!data.hasNextPage || isLoading}
                aria-label="Next search page"
                onPress={() => setPage((current) => Math.min(data.totalPages, current + 1))}
                className="bg-dark/10 hover:bg-dark hover:text-light disabled:opacity-40 rounded-md w-6 h-6 min-w-6 text-dark cursor-pointer"
              >
                <IconChevronRight size={14} />
              </Button>
            </div>
          </div>
        ) : null}
      </ComboBox.Popover>
    </ComboBox>
  );
}

