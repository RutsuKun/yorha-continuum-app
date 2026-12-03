import SpatialModal from "@components/spatial-modal";
import {
  Avatar,
  Button,
  Description,
  Input,
  Label,
  Modal,
  Spinner,
  TextField,
} from "@heroui/react";
import useApi, { CheckDiscordUser } from "@hooks/use-api";
import {
  IconBrandDiscordFilled,
  IconCheck,
  IconCode,
  IconCrownFilled,
  IconTrash,
  IconUpload,
  IconUserFilled,
} from "@tabler/icons-react";
import { ChangeEvent, useCallback, useEffect, useRef, useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { toast } from "sonner";

const MAX_AVATAR_FILE_BYTES = 8 * 1024 * 1024;
const ALLOWED_AVATAR_MIME_TYPES = new Set(["image/png", "image/jpeg", "image/webp", "image/gif"]);

interface ProfileForm {
  name: string;
  avatar: string;
}

interface ProfileManageModalProps {
  isOpen: boolean;
  onOpenChange: (isOpen: boolean) => void;
  onClose: () => void;
  discordUser?: CheckDiscordUser | null;
}

export default function ProfileManageModal({
  isOpen,
  onOpenChange,
  onClose,
  discordUser,
}: ProfileManageModalProps) {
  const api = useApi();
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const [isSaving, setIsSaving] = useState(false);
  const [pendingAvatarFile, setPendingAvatarFile] = useState<File | null>(null);
  const [previewObjectUrl, setPreviewObjectUrl] = useState<string | null>(null);

  const {
    control,
    watch,
    setValue,
    handleSubmit,
    reset,
    formState: { isDirty, dirtyFields },
  } = useForm<ProfileForm>({
    criteriaMode: "firstError",
    mode: "onChange",
    defaultValues: {
      name: api.user?.name ?? "",
      avatar: api.user?.picture ?? "",
    },
  });

  useEffect(() => {
    if (!pendingAvatarFile) {
      setPreviewObjectUrl(null);
      return;
    }

    const objectUrl = URL.createObjectURL(pendingAvatarFile);
    setPreviewObjectUrl(objectUrl);

    return () => {
      URL.revokeObjectURL(objectUrl);
    };
  }, [pendingAvatarFile]);

  useEffect(() => {
    if (isOpen && api.user) {
      reset({
        name: api.user.name ?? "",
        avatar: api.user.picture ?? "",
      });
      setPendingAvatarFile(null);
    }
  }, [api.user, isOpen, reset]);

  const handleClose = useCallback(() => {
    setPendingAvatarFile(null);
    onClose();
    void api.fetchUser();
  }, [api, onClose]);

  const handleFileInputChange = useCallback((event: ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    event.target.value = "";

    if (!file) {
      return;
    }

    if (!ALLOWED_AVATAR_MIME_TYPES.has(file.type)) {
      toast.error("Please select a PNG, JPG, WEBP, or GIF image.");
      return;
    }

    if (file.size > MAX_AVATAR_FILE_BYTES) {
      toast.error("Avatar image must be 8 MB or smaller.");
      return;
    }

    setPendingAvatarFile(file);
  }, []);

  const handleUseDiscordProfile = useCallback(() => {
    if (!discordUser?.user) {
      return;
    }

    const discordName = discordUser.user.name || discordUser.user.username;
    if (discordName) {
      setValue("name", discordName, { shouldDirty: true, shouldValidate: true });
    }

    if (discordUser.user.avatar) {
      setPendingAvatarFile(null);
      setValue("avatar", discordUser.user.avatar, { shouldDirty: true, shouldValidate: true });
    }
  }, [discordUser, setValue]);

  const handleRemoveAvatar = useCallback(() => {
    setPendingAvatarFile(null);
    setValue("avatar", "", { shouldDirty: true, shouldValidate: true });
  }, [setValue]);

  const onSubmit = handleSubmit(
    async (values) => {
      try {
        setIsSaving(true);

        const payload: { name?: string; avatar?: string | null } = {};

        if (dirtyFields.name) {
          payload.name = values.name.trim();
        }

        if (pendingAvatarFile) {
          payload.avatar = await api.uploadAvatar(pendingAvatarFile);
        } else if (dirtyFields.avatar) {
          payload.avatar = values.avatar.trim() || null;
        }

        const result = await api.updateUser(payload);

        if (result.stepUpRequired) {
          onClose();
          toast.info("Please confirm your identity to complete profile update.");
          return;
        }

        setPendingAvatarFile(null);
        onClose();
        toast.success("Profile updated successfully");
      } catch (error) {
        toast.error(error instanceof Error ? error.message : "Failed to update profile");
      } finally {
        setIsSaving(false);
      }
    },
    (errors) => {
      if (errors.name?.message) {
        toast.error(errors.name.message);
      }
    }
  );

  const draftName = watch("name")?.trim();
  const draftAvatar = watch("avatar")?.trim();
  const displayName = draftName || api.user?.name || api.user?.username || "YoRHa User";
  const username = api.user?.username;
  const avatarSrc = previewObjectUrl ?? (draftAvatar || undefined);
  const hasChanges = isDirty || pendingAvatarFile !== null;

  return (
    <SpatialModal
      isOpen={isOpen}
      onOpenChange={onOpenChange}
      onClose={handleClose}
      isCloseDisabled={isSaving}
      scroll="inside"
      size="sm"
      focusKey="profile-modal"
      icon={<IconUserFilled size={18} />}
      title="Profile Settings"
      subtitle="Customize how your YoRHa account appears in-game and on leaderboards."
    >
      <form onSubmit={(event) => void onSubmit(event)}>
        <Modal.Body className="flex flex-col gap-4 p-5">
          <div className="flex items-center gap-3.5 bg-dark/10 p-3.5 border border-dark/15 rounded-xl">
            <div className="relative shrink-0">
              <Avatar className="size-13 border-2 border-dark/25">
                <Avatar.Image alt={displayName} src={avatarSrc} />
                <Avatar.Fallback className="bg-dark font-bold text-light text-sm">
                  {displayName.slice(0, 2).toUpperCase()}
                </Avatar.Fallback>
              </Avatar>
              {discordUser?.hasPatreonRole ? (
                <div className="right-0 bottom-0 z-10 absolute bg-yellow-600 shadow-md p-0.5 rounded-full">
                  <IconCrownFilled className="text-yellow-50" size={14} />
                </div>
              ) : discordUser?.hasDeveloperRole ? (
                <div className="right-0 bottom-0 z-10 absolute bg-dark shadow-md p-0.5 rounded-full">
                  <IconCode className="text-light" size={14} />
                </div>
              ) : null}
            </div>

            <div className="flex flex-col flex-1 gap-0.5 min-w-0">
              <span className="font-bold text-dark text-sm truncate">{displayName}</span>
              {username ? <span className="text-dark/65 text-xs truncate">@{username}</span> : null}
              <div className="flex flex-wrap items-center gap-1.5 mt-1">
                {discordUser?.hasPatreonRole ? (
                  <span className="inline-flex items-center gap-1 bg-yellow-600 px-2 py-0.5 rounded-full font-bold text-[10px] text-yellow-50">
                    <IconCrownFilled size={11} />
                    Supporter
                  </span>
                ) : null}
                {discordUser?.hasDeveloperRole ? (
                  <span className="inline-flex items-center gap-1 bg-dark px-2 py-0.5 rounded-full font-bold text-[10px] text-light">
                    <IconCode size={11} />
                    Developer
                  </span>
                ) : null}
              </div>
            </div>

            {discordUser?.user ? (
              <Button
                size="sm"
                variant="outline"
                isDisabled={isSaving}
                className="gap-1.5 px-2.5 border-dark/30 rounded-lg h-8 font-semibold text-dark text-xs shrink-0 cursor-pointer"
                onPress={handleUseDiscordProfile}
              >
                <IconBrandDiscordFilled size={14} />
                Use Discord
              </Button>
            ) : null}
          </div>

          <Controller
            control={control}
            name="name"
            render={({ field }) => (
              <TextField fullWidth name={field.name} type="text" isDisabled={isSaving}>
                <Label className="font-bold text-dark text-xs uppercase tracking-wider">
                  Display Name
                </Label>
                <Input
                  {...field}
                  value={field.value ?? ""}
                  placeholder={username || "Enter display name"}
                  variant="secondary"
                  className="bg-white/85 border border-dark/30 focus:border-dark rounded-lg h-10 text-dark text-sm"
                />
                <Description className="text-dark/70 text-xs">
                  Overwrites your username in-game and on PvP leaderboards.
                </Description>
              </TextField>
            )}
          />

          <div className="flex-col gap-2 hidden">
            <span className="font-bold text-dark text-xs uppercase tracking-wider">Avatar</span>

            <input
              ref={fileInputRef}
              type="file"
              accept="image/png,image/jpeg,image/webp,image/gif"
              onChange={handleFileInputChange}
              className="hidden"
            />

            <div className="flex flex-wrap items-center gap-2">
              <Button
                size="sm"
                variant="outline"
                isDisabled={isSaving}
                className="gap-1.5 bg-white/70 hover:bg-white px-3 border-dark/30 rounded-lg h-9 font-semibold text-dark text-xs cursor-pointer"
                onPress={() => fileInputRef.current?.click()}
              >
                <IconUpload size={14} />
                {pendingAvatarFile ? "Change image" : "Upload image"}
              </Button>

              {avatarSrc ? (
                <Button
                  size="sm"
                  variant="outline"
                  isDisabled={isSaving}
                  className="gap-1.5 px-3 border-dark/30 rounded-lg h-9 font-semibold text-dark text-xs cursor-pointer"
                  onPress={handleRemoveAvatar}
                >
                  <IconTrash size={14} />
                  Remove
                </Button>
              ) : null}
            </div>

            <span className="text-dark/70 text-xs truncate">
              {pendingAvatarFile
                ? `Selected: ${pendingAvatarFile.name}`
                : "PNG, JPG, WEBP, or GIF up to 8 MB. Uploaded directly to Logto."}
            </span>
          </div>
        </Modal.Body>

        <Modal.Footer className="flex justify-end items-center gap-2 p-4 pt-2 border-t border-dark/15">
          <Button
            size="sm"
            variant="outline"
            isDisabled={isSaving}
            className="px-4 border-dark/30 rounded-lg font-semibold text-dark cursor-pointer hover:bg-dark hover:text-light!"
            onPress={handleClose}
          >
            Cancel
          </Button>
          <Button
            size="sm"
            type="submit"
            isDisabled={isSaving || !hasChanges}
            className="gap-1.5 px-4 rounded-lg active tab-button cursor-pointer not-disabled:hover:bg-dark/90!"
          >
            {isSaving ? (
              <>
                <Spinner size="sm" color="current" className="size-3.5" />
                Saving...
              </>
            ) : (
              <>
                <IconCheck size={15} />
                Save Changes
              </>
            )}
          </Button>
        </Modal.Footer>
      </form>
    </SpatialModal>
  );
}

