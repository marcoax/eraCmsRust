declare global {
    interface Window {
        google?: { maps?: unknown };
        /** Called by Google when it rejects the API key. */
        gm_authFailure?: () => void;
    }
}

let loading: Promise<unknown> | null = null;

/** Shares the pending Maps script request and allows a retry after a load failure. */
export function loadGoogleMaps<Maps>(key: string): Promise<Maps> {
    const loaded = window.google?.maps as Maps | undefined;
    if (loaded) return Promise.resolve(loaded);
    loading ??= new Promise<unknown>((resolve, reject) => {
        const script = document.createElement('script');
        script.src = `https://maps.googleapis.com/maps/api/js?key=${encodeURIComponent(key)}`;
        script.async = true;
        script.onload = () => {
            const maps = window.google?.maps;
            if (maps) resolve(maps);
            else reject(new Error('Google Maps did not load.'));
        };
        script.onerror = () => {
            script.remove();
            reject(new Error('Google Maps did not load.'));
        };
        document.head.append(script);
    }).catch((error: unknown) => {
        loading = null;
        throw error;
    });
    return loading as Promise<Maps>;
}
