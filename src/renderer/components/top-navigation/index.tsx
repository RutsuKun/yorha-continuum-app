import appIcon from "@assets/app-icon.svg";
import ProfileManageModal from "@components/profile-manage-modal";
import RoleBadges, { RoleAvatarBadge } from "@components/role-badges";
import {
  SpatialDropdown,
  SpatialDropdownMenu,
  SpatialDropdownTrigger,
} from "@components/spatial-dropdown";
import { core } from "@electron/api";
import { Avatar, Button, Dropdown, Header, Label, useOverlayState } from "@heroui/react";
import useApi, { CheckDiscordUser } from "@hooks/use-api";
import useOsType from "@hooks/use-os-type";
import { useLogto } from "@logto/react";
import { IconBrandDiscord, IconKey, IconLogout, IconUser } from "@tabler/icons-react";
import classNames from "classnames";

import { PlayableModManifest } from "@/renderer/interfaces";

import SideNavigationMenu from "./menu";

function getSignOutRedirectUri(): string {
  return window.location.origin;
}

interface Props {
  currentManifest: PlayableModManifest;
  isLoading: boolean;
  createAuthWindow: (
    flow?: "sign-in" | "sign-in-discord" | "sign-out" | "re-auth"
  ) => Promise<unknown>;
  discordUser: CheckDiscordUser;
}

export default function TopNavigation({
  currentManifest,
  isLoading,
  discordUser,
  createAuthWindow,
}: Props) {
  const osType = useOsType();
  const api = useApi();
  const { clearAllTokens, signOut } = useLogto();

  const profileModal = useOverlayState();

  const handleSignOut = async () => {
    if (core.isElectron()) {
      await clearAllTokens();
      await createAuthWindow("sign-out");
      return;
    }

    await signOut(getSignOutRedirectUri());
  };

  const accountName = api.user
    ? api.user.name
      ? api.user.name
      : api.user.username
    : discordUser?.user.name
      ? discordUser?.user.name
      : discordUser?.user.username;

  const avatarSrc = (api.user ? api.user.picture : discordUser?.user?.avatar) ?? undefined;

  return (
    <>
      <div
        className={classNames("top-navigation", {
          "pt-8": osType === "macos",
        })}
      >
        <div className="logo">
          <img alt="YoRHa: Continuum" src={appIcon} data-electron-drag-region />
        </div>

        <SideNavigationMenu currentManifest={currentManifest} isLoading={isLoading} />

        <div className="flex flex-col justify-center items-center gap-3 ml-auto">
          {!api.user && !discordUser ? (
            <Button
              className="rounded-full w-12 h-10 tab-button"
              isIconOnly
              onPress={() => void createAuthWindow()}
            >
              <IconKey size={18} />
            </Button>
          ) : (
            <SpatialDropdown
              placement="bottom start"
              popoverClassName={classNames("bg-light p-0 rounded-xl")}
            >
              <SpatialDropdownTrigger focusKey="top-navigation-account">
                <Button
                  className={classNames("nav-button border-light border-2! pl-0! h-10!")}
                  variant="primary"
                  key="account-button"
                >
                  <div className="relative">
                    <Avatar className="relative size-9 transition-transform">
                      <Avatar.Image alt={accountName ?? "User avatar"} src={avatarSrc} />
                      <Avatar.Fallback>
                        {(accountName ?? "U").slice(0, 2).toUpperCase()}
                      </Avatar.Fallback>
                    </Avatar>
                    <RoleAvatarBadge
                      hasPatreonRole={discordUser?.hasPatreonRole}
                      hasDeveloperRole={discordUser?.hasDeveloperRole}
                      hasModeratorRole={discordUser?.hasModeratorRole}
                      size={12}
                    />
                  </div>
                  {accountName}
                </Button>
              </SpatialDropdownTrigger>
              <SpatialDropdownMenu aria-label="Profile Actions" className="p-1">
                <Dropdown.Section>
                  <Header className="px-2 py-1 font-bold! text-dark text-xs">YoRHa Account</Header>
                  {api.user ? (
                    <>
                      <Dropdown.Item
                        id="profile-settings"
                        key="profile-settings"
                        textValue="Profile"
                        className="outline-hidden text-left tab-button rounded-md!"
                        onAction={profileModal.open}
                      >
                        <Label className="flex items-center gap-1.5 font-bold">
                          <IconUser size={14} />
                          Profile
                        </Label>
                      </Dropdown.Item>
                      <Dropdown.Item
                        id="logout"
                        key="logout"
                        textValue="Logout"
                        className="outline-hidden text-left tab-button rounded-md!"
                        onAction={() => void handleSignOut()}
                      >
                        <Label className="flex items-center gap-1.5 font-bold">
                          <IconLogout size={14} />
                          Logout
                        </Label>
                      </Dropdown.Item>
                    </>
                  ) : (
                    <>
                      <Dropdown.Item
                        id="signin"
                        key="signin"
                        textValue="Sign in"
                        className="outline-hidden text-left tab-button rounded-md!"
                        onAction={() => void createAuthWindow()}
                      >
                        <Label className="flex items-center gap-1.5 font-bold">
                          <IconKey size={14} />
                          Login
                        </Label>
                      </Dropdown.Item>
                      {discordUser ? (
                        <Dropdown.Item
                          id="signin-discord"
                          key="signin-discord"
                          textValue="Login with Discord"
                          className="outline-hidden text-left tab-button rounded-md!"
                          onAction={() => void createAuthWindow("sign-in-discord")}
                        >
                          <Label className="flex items-center gap-1.5 font-bold">
                            <IconBrandDiscord size={14} />
                            Login with Discord
                          </Label>
                        </Dropdown.Item>
                      ) : null}
                    </>
                  )}
                </Dropdown.Section>

                {discordUser ? (
                  <Dropdown.Section className="mb-0">
                    <Header className="gap-1 px-2 py-1 font-bold! text-dark text-xs">
                      Discord Account
                    </Header>
                    <Dropdown.Item
                      id="discord-info"
                      key="discord-info"
                      textValue={`${discordUser.user.name} (${discordUser.user.username})`}
                      className="flex-col items-start gap-1 hover:bg-transparent! border-none text-dark cursor-default"
                    >
                      <span>
                        {discordUser.user.name} ({discordUser.user.username})
                      </span>
                      <RoleBadges
                        hasPatreonRole={discordUser.hasPatreonRole}
                        hasDeveloperRole={discordUser.hasDeveloperRole}
                        hasModeratorRole={discordUser.hasModeratorRole}
                        className="mt-1"
                      />
                    </Dropdown.Item>
                  </Dropdown.Section>
                ) : null}
              </SpatialDropdownMenu>
            </SpatialDropdown>
          )}
        </div>
      </div>

      <ProfileManageModal
        isOpen={profileModal.isOpen}
        onOpenChange={profileModal.setOpen}
        onClose={profileModal.close}
        discordUser={discordUser}
      />
    </>
  );
}
