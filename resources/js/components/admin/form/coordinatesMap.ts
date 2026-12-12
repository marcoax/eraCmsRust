// The Google map behind the Coordinates Field Kind, ported from eraCmsPhp components/admin/AdminMapField.vue: an address
// search and a draggable marker, each writing the picked position with seven decimal places.

export type LatLng = { lat(): number; lng(): number };
type GoogleMap = { setCenter(center: LatLng): void; setZoom(zoom: number): void };
type GoogleMarker = {
    setMap(map: GoogleMap | null): void;
    setPosition(position: LatLng): void;
    getPosition(): LatLng | null | undefined;
    addListener(event: string, listener: () => void): { remove(): void };
};
type GeocoderResult = { geometry: { location: LatLng } };

/** The part of the Maps JavaScript API the picker uses. */
export type GoogleMaps = {
    LatLng: new (lat: number, lng: number) => LatLng;
    Map: new (element: HTMLElement, options: { center: LatLng; zoom: number }) => GoogleMap;
    Marker: new (options: { draggable: boolean }) => GoogleMarker;
    Geocoder: new () => {
        geocode(
            request: { address: string },
            callback: (results: GeocoderResult[] | null, status: string) => void,
        ): void;
    };
};

declare global {
    interface Window {
        google?: { maps?: GoogleMaps };
        /** Called by Google when it rejects the API key. */
        gm_authFailure?: () => void;
    }
}

/** A position as its two fields post it. */
export type Coordinates = { lat: string; lng: string };

/** Why an address search placed nothing: the current position stays. */
export type SearchFailure = 'notFound' | 'searchFailed';

/** Where the map opens when the record has no position yet, as in eraCms PHP. */
export const DEFAULT_CENTER = { lat: 45.6951822, lng: 9.6714131, zoom: 8 };
export const POSITION_ZOOM = 14;

/** Seven places match the `decimal(10, 7)` columns, about a centimetre. */
export function coordinatesOf(position: LatLng): Coordinates {
    return { lat: position.lat().toFixed(7), lng: position.lng().toFixed(7) };
}

export type CoordinatesMap = {
    search(address: string): void;
    /** Takes the marker off the map, as the position is cleared. */
    clear(): void;
    dispose(): void;
};

/** Draws the map in `canvas`, its marker on the `saved` position if any. */
export function mountCoordinatesMap(
    maps: GoogleMaps,
    canvas: HTMLElement,
    saved: Coordinates | null,
    on: { place(coordinates: Coordinates): void; searchFailed(failure: SearchFailure | null): void },
): CoordinatesMap {
    const center = saved
        ? new maps.LatLng(Number(saved.lat), Number(saved.lng))
        : new maps.LatLng(DEFAULT_CENTER.lat, DEFAULT_CENTER.lng);
    const map = new maps.Map(canvas, { center, zoom: saved ? POSITION_ZOOM : DEFAULT_CENTER.zoom });
    const marker = new maps.Marker({ draggable: true });
    let disposed = false;
    let searchId = 0;
    const dragListener = marker.addListener('dragend', () => {
        const position = marker.getPosition();
        if (!position) return;
        searchId++;
        on.searchFailed(null);
        on.place(coordinatesOf(position));
    });
    if (saved) {
        marker.setPosition(center);
        marker.setMap(map);
    }

    return {
        search(address) {
            const query = address.trim();
            if (disposed || query === '') return;
            const id = ++searchId;
            new maps.Geocoder().geocode({ address: query }, (results, status) => {
                if (disposed || id !== searchId) return;
                if (status !== 'OK' || !results?.length) {
                    on.searchFailed(status === 'ZERO_RESULTS' ? 'notFound' : 'searchFailed');
                    return;
                }
                const location = results[0].geometry.location;
                on.searchFailed(null);
                map.setCenter(location);
                map.setZoom(POSITION_ZOOM);
                marker.setPosition(location);
                marker.setMap(map);
                on.place(coordinatesOf(location));
            });
        },
        clear() {
            searchId++;
            marker.setMap(null);
        },
        dispose() {
            disposed = true;
            dragListener.remove();
            marker.setMap(null);
        },
    };
}

let loading: Promise<GoogleMaps> | null = null;

/** Shares the pending Maps script request and allows a retry after a load failure. */
export function loadGoogleMaps(key: string): Promise<GoogleMaps> {
    const loaded = window.google?.maps;
    if (loaded) return Promise.resolve(loaded);
    loading ??= new Promise<GoogleMaps>((resolve, reject) => {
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
    return loading;
}
