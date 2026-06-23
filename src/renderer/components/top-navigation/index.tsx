import { Avatar, Button, DropdownItem, DropdownSection, Image, Input, ModalBody, ModalContent, ModalHeader, useDisclosure } from "@nextui-org/react";
import classNames from "classnames";
import useOsType from "@hooks/use-os-type";

import appIcon from '@assets/app-icon.svg';
import SideNavigationMenu from "./menu";
import useApi, { CheckDiscordUser } from "@hooks/use-api";
import { IconBrandDiscordFilled, IconCode, IconCrownFilled, IconKey, IconUserFilled, IconX } from "@tabler/icons-react";
import { Controller, useForm } from "react-hook-form";
import { toast } from "sonner";
import { useLogto } from "@logto/react";
import { useEffect } from "react";
import { core } from "@electron/api";
import { PlayableModManifest } from "@/renderer/interfaces";
import { SpatialDropdown, SpatialDropdownMenu, SpatialDropdownTrigger } from "@components/spatial-dropdown";
import SpatialModal from "@components/spatial-modal";

interface ProfileForm {
    name: string;
    username: string;
}

function getSignOutRedirectUri(): string {
    return window.location.origin;
}

interface Props {
    currentManifest: PlayableModManifest;
    isLoading: boolean;
    createAuthWindow: (flow?: "sign-in" | "sign-out") => Promise<unknown>;
    discordUser: CheckDiscordUser;
}

export default function TopNavigation({ currentManifest, isLoading, discordUser, createAuthWindow }: Props) {
    const osType = useOsType();
    const api = useApi();
    const { clearAllTokens, signOut } = useLogto();

    const {
        isOpen: isProfileOpen,
        onOpen: onProfileOpen,
        onClose: onProfileClose,
        onOpenChange: onProfileOpenChange
    } = useDisclosure();

    const { control, setValue, watch, handleSubmit, reset } = useForm<ProfileForm>({
        criteriaMode: "firstError",
        mode: "onChange"
    });

    const updateForm = () => {
        if (api.user) {
            reset();
            setValue("name", api.user.name ?? "");
            setValue("username", api.user.username ?? "");
        }
    }

    useEffect(() => {
        updateForm();
    }, [api.user, discordUser]);

    const handleSignOut = async () => {
        if (core.isElectron()) {
            await clearAllTokens();
            await createAuthWindow("sign-out");
            location.reload();
            return;
        }

        await signOut(getSignOutRedirectUri());
    };

    return (
        <>
            <div className={classNames("top-navigation", {
                "pt-8": osType === "macos"
            })}>

                <div className='logo'>
                    <Image radius='none' src={appIcon} data-electron-drag-region />
                </div>

                <SideNavigationMenu currentManifest={currentManifest} isLoading={isLoading} />

                <div className="ml-auto flex flex-col justify-center items-center gap-3">
                    {
                        (!api.user && !discordUser) ? (
                            <Button className='rounded-full w-12 tab-button' isIconOnly radius='sm' onPress={() => createAuthWindow()}>
                                <IconKey size={18} />
                            </Button>
                        ) : (
                            <SpatialDropdown
                                placement="bottom-start"
                                className={classNames("bg-light p-0 ")}
                            >
                                <SpatialDropdownTrigger focusKey="top-navigation-account">
                                    <Button
                                        className={classNames("nav-button border-light !border-2 !pl-0")}
                                        variant="solid"
                                        // isDisabled={isDisabled}
                                        // onPress={onPress}
                                        key="account-button"
                                        radius='sm'
                                    // onSpatialFocus={onPress}
                                    >
                                        <div className='relative'>
                                            <Avatar
                                                className="relative w-10 h-10 transition-transform"
                                                src={api.user ? api.user.picture : discordUser?.user?.avatar}
                                            />
                                            {
                                                discordUser && discordUser.hasPatreonRole ? (
                                                    <div className='right-0 bottom-0 z-10 absolute bg-yellow-600 shadow-lg p-0.5 rounded-full'>
                                                        <IconCrownFilled className='text-yellow-50' size={16} />
                                                    </div>
                                                ) : discordUser && discordUser.hasDeveloperRole ? (
                                                    (
                                                        <div className='right-0 bottom-0 z-10 absolute bg-light shadow-lg p-0.5 rounded-full'>
                                                            <IconCode className='text-dark' size={16} />
                                                        </div>
                                                    )
                                                ) : null
                                            }
                                        </div>
                                        {api.user ? api.user.name ? api.user.name : api.user.username : discordUser.user.username}
                                    </Button>
                                </SpatialDropdownTrigger>
                                <SpatialDropdownMenu aria-label="Profile Actions" variant="faded">
                                    <DropdownSection
                                        // @ts-ignore
                                        title={<>
                                            <IconUserFilled size={12} /> YoRHa Account
                                        </>}
                                        classNames={{
                                            heading: "flex gap-1 items-center text-dark !font-bold"
                                        }}
                                    >
                                        {
                                            api.user ? (
                                                <>
                                                    <DropdownItem
                                                        as={Button}
                                                        className="outline-none text-left tab-button !rounded-md"
                                                        onPress={onProfileOpen}
                                                        key="profile-settings"
                                                    >
                                                        <b>Profile</b>
                                                    </DropdownItem>
                                                    <DropdownItem
                                                        as={Button}
                                                        className="outline-none text-left tab-button !rounded-md"
                                                        onPress={() => void handleSignOut()}
                                                        key="logout"
                                                    >
                                                        <b>Logout</b>
                                                    </DropdownItem>
                                                </>
                                            ) : (
                                                <DropdownItem
                                                    as={Button}
                                                    className="outline-none text-left tab-button !rounded-md"
                                                    onPress={() => createAuthWindow()}
                                                    key="signin"
                                                >
                                                    <b>Sign in</b>
                                                </DropdownItem>
                                            )
                                        }
                                    </DropdownSection>

                                    {
                                        discordUser ? (
                                            <DropdownSection
                                                // @ts-ignore
                                                title={<>
                                                    <IconBrandDiscordFilled size={12} /> Discord Account
                                                </>}
                                                classNames={{
                                                    base: "mb-0",
                                                    heading: "flex gap-1 items-center text-dark !font-bold"
                                                }}
                                            >
                                                <DropdownItem
                                                    key="discord-info"
                                                    className="gap-2 hover:!bg-transparent border-none cursor-default text-dark"
                                                >
                                                    {discordUser.user.name} ({discordUser.user.username})
                                                    {
                                                        discordUser.hasPatreonRole ? (
                                                            <p className="flex items-center gap-1 bg-yellow-600 mt-2 px-2 py-1 rounded-full w-max font-bold text-yellow-50">
                                                                <IconCrownFilled className='text-yellow-50' size={16} />
                                                                Supporter
                                                            </p>
                                                        ) : null
                                                    }

                                                    {
                                                        discordUser.hasDeveloperRole ? (
                                                            <p className="flex items-center gap-1 bg-dark mt-2 px-2 py-1 rounded-full w-max font-bold text-light">
                                                                <IconCode className='text-light' size={16} />
                                                                Developer
                                                            </p>
                                                        ) : null
                                                    }
                                                </DropdownItem>
                                            </DropdownSection>
                                        ) : null
                                    }
                                </SpatialDropdownMenu>
                            </SpatialDropdown>
                        )
                    }
                </div>
            </div>

            {/* PROFILE MODAL */}
            <SpatialModal
                className="nier-automata"
                classNames={{ base: "modal !my-2" }}
                isOpen={isProfileOpen}
                onOpenChange={onProfileOpenChange}
                onClose={() => { onProfileClose(); api.fetchUser(); }}
                scrollBehavior="inside"
                size='xs'
                closeButton={
                    <Button
                        variant="bordered"
                        size="sm"
                        isIconOnly
                        className='top-2 right-2 z-50 absolute'
                        style={{ zIndex: "16" }}
                    >
                        <IconX />
                    </Button>
                }
                focusKey="profile-modal"
            >
                <ModalContent>
                    {() => (
                        <>
                            <ModalHeader className="flex flex-col justify-center items-center gap-1 p-2 h-12">
                                <span className="h-6">Profile</span>
                            </ModalHeader>
                            <ModalBody className="gap-1 p-4 pt-2">

                                <Controller
                                    control={control}
                                    name='name'
                                    render={({ field }) => (
                                        <Input
                                            label="Name"
                                            size='sm'
                                            type='text'
                                            description={<span className='font-bold text-dark'>Name overwrites the username</span>}
                                            {...field}
                                        />
                                    )}
                                />

                                <Controller
                                    control={control}
                                    name='username'
                                    rules={{
                                        required: {
                                            value: true,
                                            message: "Username is required"
                                        }
                                    }}
                                    render={({ field, fieldState }) => (
                                        <Input
                                            label="Username"
                                            size='sm'
                                            type='text'
                                            isRequired
                                            isInvalid={fieldState.invalid}
                                            errorMessage={fieldState.error?.message}
                                            {...field}
                                        />
                                    )}
                                />

                                <Button
                                    size='sm'
                                    className='mt-3 active tab-button'
                                    // isDisabled={!formState.isValid}
                                    onPress={
                                        () => handleSubmit(async () => {
                                            await api.updateUser(watch());
                                            onProfileClose();
                                            toast.success("Profile updated successfully");
                                        },
                                            (errors) => {
                                                if (errors.username) {
                                                    toast.error(errors.username.message);
                                                }
                                            })()
                                    }
                                >
                                    Save
                                </Button>
                            </ModalBody>
                        </>
                    )}
                </ModalContent>
            </SpatialModal>
        </>
    )
}
