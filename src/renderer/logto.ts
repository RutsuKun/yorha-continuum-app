import { LogtoConfig, UserScope, ReservedScope } from '@logto/react';

export const logtoConfig: LogtoConfig = {
    endpoint: import.meta.env.VITE_LOGTO_ENDPOINT,
    appId: import.meta.env.VITE_LOGTO_APP_ID,
    scopes: [
        ReservedScope.OpenId,
        ReservedScope.OfflineAccess,
        UserScope.Email,
        UserScope.CustomData,
        UserScope.Identities,
        UserScope.Organizations,
        UserScope.Roles
    ],
};