import { Pagination } from "@heroui/react";
import { IconChevronLeft, IconChevronRight } from "@tabler/icons-react";
import classNames from "classnames";

interface PvpPaginationProps {
  page: number;
  pageSize: number;
  totalCount: number;
  totalPages: number;
  hasPreviousPage: boolean;
  hasNextPage: boolean;
  isLoading?: boolean;
  onPageChange: (page: number) => void;
}

type PageToken = number | "ellipsis-left" | "ellipsis-right";

function buildPageTokens(currentPage: number, totalPages: number): PageToken[] {
  if (totalPages <= 7) {
    return Array.from({ length: totalPages }, (_, index) => index + 1);
  }

  const tokens: PageToken[] = [1];

  const start = Math.max(2, currentPage - 1);
  const end = Math.min(totalPages - 1, currentPage + 1);

  if (start > 2) {
    tokens.push("ellipsis-left");
  }

  for (let pageNumber = start; pageNumber <= end; pageNumber += 1) {
    tokens.push(pageNumber);
  }

  if (end < totalPages - 1) {
    tokens.push("ellipsis-right");
  }

  tokens.push(totalPages);

  return tokens;
}

export default function PvpPagination({
  page,
  pageSize,
  totalCount,
  totalPages,
  hasPreviousPage,
  hasNextPage,
  isLoading = false,
  onPageChange,
}: PvpPaginationProps) {
  if (totalCount === 0) {
    return null;
  }

  const startItem = (page - 1) * pageSize + 1;
  const endItem = Math.min(page * pageSize, totalCount);
  const tokens = buildPageTokens(page, Math.max(totalPages, 1));

  return (
    <Pagination
      size="sm"
      className="flex flex-wrap justify-between items-center gap-3 px-4 py-3 border-t border-light/15 w-full text-light"
    >
      <Pagination.Summary className="text-light/75 text-xs">
        Showing {startItem}–{endItem} of {totalCount}
      </Pagination.Summary>

      {totalPages > 1 ? (
        <Pagination.Content className="flex items-center gap-1">
          <Pagination.Item>
            <Pagination.Previous
              isDisabled={!hasPreviousPage || isLoading}
              onPress={() => onPageChange(Math.max(1, page - 1))}
              className="hover:bg-light/15 disabled:opacity-40 px-2 rounded-lg h-8 text-light cursor-pointer"
            >
              <Pagination.PreviousIcon>
                <IconChevronLeft size={15} />
              </Pagination.PreviousIcon>
            </Pagination.Previous>
          </Pagination.Item>

          {tokens.map((token) =>
            typeof token === "number" ? (
              <Pagination.Item key={token}>
                <Pagination.Link
                  isActive={token === page}
                  isDisabled={isLoading}
                  onPress={() => onPageChange(token)}
                  className={classNames(
                    "px-2.5 rounded-lg min-w-8 h-8 font-semibold text-xs cursor-pointer",
                    token === page
                      ? "bg-light text-dark"
                      : "text-light/85 hover:bg-light/15"
                  )}
                >
                  {token}
                </Pagination.Link>
              </Pagination.Item>
            ) : (
              <Pagination.Item key={token}>
                <Pagination.Ellipsis className="text-light/60" />
              </Pagination.Item>
            )
          )}

          <Pagination.Item>
            <Pagination.Next
              isDisabled={!hasNextPage || isLoading}
              onPress={() => onPageChange(Math.min(totalPages, page + 1))}
              className="hover:bg-light/15 disabled:opacity-40 px-2 rounded-lg h-8 text-light cursor-pointer"
            >
              <Pagination.NextIcon>
                <IconChevronRight size={15} />
              </Pagination.NextIcon>
            </Pagination.Next>
          </Pagination.Item>
        </Pagination.Content>
      ) : null}
    </Pagination>
  );
}
