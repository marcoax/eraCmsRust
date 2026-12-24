import { useEffect, useRef } from 'react';
import { loadGoogleMaps } from '../loadGoogleMaps';

export interface ContactMapPosition {
    key: string;
    lat: number;
    lng: number;
}

/** The part of the Maps JavaScript API the map uses. */
type GoogleMaps = {
    Map: new (element: HTMLElement, options: { center: { lat: number; lng: number }; zoom: number }) => object;
    Marker: new (options: {
        position: { lat: number; lng: number };
        map: object;
        title: string;
        icon: string;
        animation?: unknown;
    }) => { addListener(event: 'click', listener: () => void): void };
    InfoWindow: new (options: { content: HTMLElement }) => { open(map: object, marker: object): void };
    BicyclingLayer: new () => { setMap(map: object): void };
    Animation?: { DROP: unknown };
};

const ZOOM = 12;
const MARKER_ICON = '/website/images/map_marker.png';

/** The popup of the marker, built as elements so that no company detail is read as HTML. */
function popup(name: string, lines: string[]) {
    const content = document.createElement('div');
    content.className = 'mapPop';
    const title = document.createElement('b');
    title.textContent = name;
    content.append(title);
    for (const line of lines) {
        const text = document.createElement('div');
        text.textContent = line;
        content.append(text);
    }
    return content;
}

/** eraCms PHP `resources/js/plugins/gmaps.js`, with the company as its one marker. */
export default function ContactMap({
    position,
    name,
    lines,
}: {
    position: ContactMapPosition;
    name: string;
    lines: string[];
}) {
    const canvas = useRef<HTMLDivElement>(null);
    const { key, lat, lng } = position;
    const details = lines.join('\n');

    useEffect(() => {
        let disposed = false;
        loadGoogleMaps<GoogleMaps>(key).then(
            (maps) => {
                if (disposed || !canvas.current) return;
                const center = { lat, lng };
                const map = new maps.Map(canvas.current, { center, zoom: ZOOM });
                const marker = new maps.Marker({
                    position: center,
                    map,
                    title: name,
                    icon: MARKER_ICON,
                    animation: maps.Animation?.DROP,
                });
                const info = new maps.InfoWindow({ content: popup(name, details === '' ? [] : details.split('\n')) });
                marker.addListener('click', () => info.open(map, marker));
                new maps.BicyclingLayer().setMap(map);
            },
            // Without the script the page stands on its address.
            () => {},
        );
        return () => {
            disposed = true;
        };
    }, [key, lat, lng, name, details]);

    return (
        <div className="contact-map-wrap">
            <div id="map" ref={canvas} />
        </div>
    );
}
