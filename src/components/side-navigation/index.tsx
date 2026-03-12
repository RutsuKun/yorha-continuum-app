import { Avatar, Button, Dropdown, DropdownItem, DropdownMenu, DropdownSection, DropdownTrigger, Image, Input, Modal, ModalBody, ModalContent, ModalHeader, useDisclosure } from "@nextui-org/react";
import classNames from "classnames";
import useOsType from "../../hooks/use-os-type";

import appIcon from './../../assets/app-icon.svg';
import SideNavigationMenu from "./menu";
import useApi, { CheckDiscordUser } from "../../hooks/use-api";
import { IconBrandDiscordFilled, IconCode, IconCrownFilled, IconKey, IconUserFilled, IconX } from "@tabler/icons-react";
import { Controller, useForm } from "react-hook-form";
import { toast } from "sonner";
import { useLogto } from "@logto/react";
import { useEffect } from "react";

interface ProfileForm {
    name: string;
    username: string;
}

interface Props {
    isLoading: boolean;
    createAuthWindow: () => void;
    discordUser: CheckDiscordUser;
}

export default function SideNavigation({ isLoading, discordUser, createAuthWindow }: Props) {
    const osType = useOsType();
    const api = useApi();
    const { signOut } = useLogto();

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

    return (
        <>
            <div className={classNames("side-navigation", {
                "pt-8": osType === "macos"
            })}>

                <div className='logo'>
                    <Image radius='none' src={appIcon} data-tauri-drag-region />

                    {/* {import.meta.env.MODE !== "production" ? (
                            <div
                                className='flex justify-center items-center p-[5px_5px] rounded-lg w-full font-bold text-sm'
                                style={{
                                    fontFamily: "Open Sans",
                                    background: "repeating-linear-gradient(-45deg, rgba(243, 104, 18, 0.90), rgba(243, 104, 18, 0.90) 6px, rgba(243, 104, 18, 0.70) 6px, rgba(243, 104, 18, 0.70) 12px)"
                                }}
                            >
                                <IconExclamationMark />
                                {import.meta.env.MODE.toUpperCase()}
                                <IconExclamationMark />
                            </div>
                        ) : null} */}
                </div>

                <SideNavigationMenu isLoading={isLoading} />

                <div className="bottom-4 absolute flex flex-col justify-center items-center gap-3 w-full">
                    {
                        (!api.user && !discordUser) ? (
                            <Button className='rounded-full w-12 tab-button' isIconOnly radius='sm' onPress={() => createAuthWindow()}>
                                <IconKey size={18} />
                            </Button>
                        ) : (
                            <Dropdown
                                placement="bottom-end"
                                className='bg-dark'
                            >
                                <DropdownTrigger>
                                    <div className='relative'>
                                        <Avatar
                                            as="button"
                                            className="relative w-12 h-12 transition-transform"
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
                                </DropdownTrigger>
                                <DropdownMenu aria-label="Profile Actions" variant="flat">
                                    <DropdownSection
                                        // @ts-ignore
                                        title={<>
                                            <IconUserFilled size={12} /> NAO Account
                                        </>}
                                        classNames={{
                                            heading: "flex gap-1 items-center text-white !font-semibold"
                                        }}
                                    >
                                        {
                                            api.user ? (
                                                <>
                                                    <DropdownItem key="nao-profile-username" onPress={onProfileOpen}>
                                                        {api.user ? api.user.name ? api.user.name : api.user.username : discordUser.user.username}
                                                    </DropdownItem>
                                                    <DropdownItem key="profile-settings" onPress={onProfileOpen}>Profile</DropdownItem>
                                                    <DropdownItem key="logout" onPress={() => signOut(import.meta.env.PROD ? "http://tauri.localhost" : "http://localhost:1420")}>Logout</DropdownItem>
                                                </>
                                            ) : (
                                                <DropdownItem key="signin" onPress={() => createAuthWindow()}>Sign in</DropdownItem>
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
                                                    heading: "flex gap-1 items-center text-white !font-semibold"
                                                }}
                                            >
                                                <DropdownItem key="discord-info" className="gap-2 hover:!bg-transparent cursor-default">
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
                                                            <p className="flex items-center gap-1 bg-light mt-2 px-2 py-1 rounded-full w-max font-bold text-dark">
                                                                <IconCode className='text-dark' size={16} />
                                                                Developer
                                                            </p>
                                                        ) : null
                                                    }
                                                </DropdownItem>
                                            </DropdownSection>
                                        ) : null
                                    }
                                </DropdownMenu>
                            </Dropdown>
                        )
                    }
                </div>
            </div>

            {/* PROFILE MODAL */}
            <Modal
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
            </Modal>
        </>
    )
}