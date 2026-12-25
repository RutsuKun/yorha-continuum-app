import { IconCode, IconCrownFilled, IconShieldFilled } from "@tabler/icons-react";
import classNames from "classnames";

interface RoleAvatarBadgeProps {
  hasPatreonRole?: boolean;
  hasDeveloperRole?: boolean;
  hasModeratorRole?: boolean;
  roles?: string[];
  size?: number;
  className?: string;
}

export function RoleAvatarBadge({
  hasPatreonRole,
  hasDeveloperRole,
  hasModeratorRole,
  roles,
  size = 14,
  className,
}: RoleAvatarBadgeProps) {
  const isPatreon = Boolean(hasPatreonRole || roles?.includes("patreon"));
  const isDeveloper = Boolean(hasDeveloperRole || roles?.includes("dev"));
  const isModerator = Boolean(hasModeratorRole || roles?.includes("moderator"));

  if (isPatreon) {
    return (
      <div
        title="Supporter"
        className={classNames(
          "right-0 bottom-0 z-10 absolute bg-yellow-600 shadow-md p-0.5 rounded-full",
          className
        )}
      >
        <IconCrownFilled className="text-yellow-50" size={size} />
      </div>
    );
  }

  if (isDeveloper) {
    return (
      <div
        title="Developer"
        className={classNames(
          "right-0 bottom-0 z-10 absolute bg-dark shadow-md p-0.5 rounded-full",
          className
        )}
      >
        <IconCode className="text-light" size={size} />
      </div>
    );
  }

  if (isModerator) {
    return (
      <div
        title="Moderator"
        className={classNames(
          "right-0 bottom-0 z-10 absolute bg-emerald-600 shadow-md p-0.5 rounded-full",
          className
        )}
      >
        <IconShieldFilled className="text-emerald-50" size={size} />
      </div>
    );
  }

  return null;
}

interface RoleBadgesProps {
  hasPatreonRole?: boolean;
  hasDeveloperRole?: boolean;
  hasModeratorRole?: boolean;
  roles?: string[];
  variant?: "light" | "dark";
  className?: string;
}

export default function RoleBadges({
  hasPatreonRole,
  hasDeveloperRole,
  hasModeratorRole,
  roles,
  variant = "light",
  className,
}: RoleBadgesProps) {
  const isPatreon = Boolean(hasPatreonRole || roles?.includes("patreon"));
  const isDeveloper = Boolean(hasDeveloperRole || roles?.includes("dev"));
  const isModerator = Boolean(hasModeratorRole || roles?.includes("moderator"));

  if (!isPatreon && !isDeveloper && !isModerator) {
    return null;
  }

  return (
    <div className={classNames("flex flex-wrap items-center gap-1.5", className)}>
      {isPatreon ? (
        <span className="inline-flex items-center gap-1 bg-yellow-600 px-2 py-0.5 rounded-full font-bold text-[10px] text-yellow-50 leading-tight">
          <IconCrownFilled size={11} />
          Supporter
        </span>
      ) : null}
      {isDeveloper ? (
        <span
          className={classNames(
            "inline-flex items-center gap-1 px-2 py-0.5 rounded-full font-bold text-[10px] leading-tight",
            variant === "dark" ? "bg-light text-dark" : "bg-dark text-light"
          )}
        >
          <IconCode size={11} />
          Developer
        </span>
      ) : null}
      {isModerator ? (
        <span className="inline-flex items-center gap-1 bg-emerald-600 px-2 py-0.5 rounded-full font-bold text-[10px] text-emerald-50 leading-tight">
          <IconShieldFilled size={11} />
          Moderator
        </span>
      ) : null}
    </div>
  );
}
