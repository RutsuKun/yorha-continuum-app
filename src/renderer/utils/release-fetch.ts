const NO_CACHE_RELEASES_HOST = "releases.yasupa.de";
const NO_CACHE_MANIFESTS_URL = "https://gitlab.yasupa.de/nams/releases/-/raw/v5-temp/manifests.json";
const CACHE_BUSTER_PARAM = "_t";

export const withFreshReleaseRequest = (url: string, init: RequestInit = {}): [string, RequestInit] => {
    let requestUrl: URL;

    try {
        requestUrl = new URL(url, window.location.href);
    } catch {
        return [url, init];
    }

    if (requestUrl.hostname !== NO_CACHE_RELEASES_HOST && requestUrl.toString() !== NO_CACHE_MANIFESTS_URL) {
        return [url, init];
    }

    requestUrl.searchParams.set(CACHE_BUSTER_PARAM, Date.now().toString());

    return [
        requestUrl.toString(),
        {
            ...init,
            cache: "no-store"
        }
    ];
};
