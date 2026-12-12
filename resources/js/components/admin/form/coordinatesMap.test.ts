import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { I18nextProvider } from 'react-i18next';
import { describe, expect, it } from 'vite-plus/test';
import { createAdminI18n } from '../../../i18n/admin';
import CoordinatesField from './CoordinatesField';
import {
    DEFAULT_CENTER,
    POSITION_ZOOM,
    mountCoordinatesMap,
    type Coordinates,
    type GoogleMaps,
    type LatLng,
    type SearchFailure,
} from './coordinatesMap';
import type { FieldProps, FormField } from './types';

type Geocoded = { results: { geometry: { location: LatLng } }[] | null; status: string };

/** A stand-in for the Maps JavaScript API recording what the picker asks of it. */
function stubMaps(geocoded: Geocoded = { results: null, status: 'ZERO_RESULTS' }) {
    const point = (lat: number, lng: number): LatLng => ({ lat: () => lat, lng: () => lng });
    const state = {
        center: null as LatLng | null,
        zoom: 0,
        marker: null as LatLng | null,
        markerShown: false,
        drag: () => {},
        geocoded,
        defer: false,
        replies: [] as ((response: Geocoded) => void)[],
        queries: [] as string[],
    };
    const maps: GoogleMaps = {
        LatLng: class {
            constructor(lat: number, lng: number) {
                return point(lat, lng);
            }
        } as unknown as GoogleMaps['LatLng'],
        Map: class {
            constructor(_: HTMLElement, options: { center: LatLng; zoom: number }) {
                state.center = options.center;
                state.zoom = options.zoom;
            }
            setCenter(center: LatLng) {
                state.center = center;
            }
            setZoom(zoom: number) {
                state.zoom = zoom;
            }
        },
        Marker: class {
            setMap(map: unknown) {
                state.markerShown = map !== null;
            }
            setPosition(position: LatLng) {
                state.marker = position;
            }
            getPosition() {
                return state.marker;
            }
            addListener(_: string, listener: () => void) {
                state.drag = listener;
                return { remove: () => (state.drag = () => {}) };
            }
        },
        Geocoder: class {
            geocode(request: { address: string }, callback: (results: Geocoded['results'], status: string) => void) {
                state.queries.push(request.address);
                if (state.defer) state.replies.push(({ results, status }) => callback(results, status));
                else callback(state.geocoded.results, state.geocoded.status);
            }
        },
    };
    return { maps, state, point };
}

function mount(saved: Coordinates | null, stub = stubMaps()) {
    const placed: Coordinates[] = [];
    const failures: (SearchFailure | null)[] = [];
    const map = mountCoordinatesMap(stub.maps, {} as HTMLElement, saved, {
        place: (coordinates) => placed.push(coordinates),
        searchFailed: (failure) => failures.push(failure),
    });
    return { map, placed, failures, ...stub };
}

describe('the Coordinates map', () => {
    it('opens at the default center without a marker for an empty pair', () => {
        const { state } = mount(null);
        expect([state.center?.lat(), state.center?.lng(), state.zoom]).toEqual([
            DEFAULT_CENTER.lat,
            DEFAULT_CENTER.lng,
            DEFAULT_CENTER.zoom,
        ]);
        expect(state.markerShown).toBe(false);
    });

    it('shows a saved position with its marker', () => {
        const { state } = mount({ lat: '0.0000000', lng: '-180.0000000' });
        expect([state.marker?.lat(), state.marker?.lng(), state.zoom]).toEqual([0, -180, POSITION_ZOOM]);
        expect(state.markerShown).toBe(true);
    });

    it('places the marker on a found address and writes both coordinates with seven decimals', () => {
        const stub = stubMaps();
        stub.state.geocoded = { results: [{ geometry: { location: stub.point(45.69518221234, 9.6) } }], status: 'OK' };
        const { map, placed, failures, state } = mount(null, stub);
        map.search('  Bergamo  ');
        expect(state.queries).toEqual(['Bergamo']);
        expect(placed).toEqual([{ lat: '45.6951822', lng: '9.6000000' }]);
        expect(failures).toEqual([null]);
        expect([state.center?.lat(), state.zoom, state.markerShown]).toEqual([45.69518221234, POSITION_ZOOM, true]);
    });

    it('keeps the current pair when a search finds nothing or fails', () => {
        for (const [status, failure] of [
            ['ZERO_RESULTS', 'notFound'],
            ['OVER_QUERY_LIMIT', 'searchFailed'],
            ['REQUEST_DENIED', 'searchFailed'],
        ] as const) {
            const stub = stubMaps({ results: null, status });
            const { map, placed, failures, state } = mount({ lat: '1.0000000', lng: '2.0000000' }, stub);
            map.search('Nowhere');
            expect(placed).toEqual([]);
            expect(failures).toEqual([failure]);
            expect([state.marker?.lat(), state.marker?.lng()]).toEqual([1, 2]);
        }
    });

    it('searches nothing for a blank address', () => {
        const { map, state } = mount(null);
        map.search('   ');
        expect(state.queries).toEqual([]);
    });

    it('writes the dragged marker position with seven decimals', () => {
        const { placed, failures, state, point } = mount({ lat: '1.0000000', lng: '2.0000000' });
        state.marker = point(-89.123456789, 179.99999999);
        state.drag();
        expect(placed).toEqual([{ lat: '-89.1234568', lng: '180.0000000' }]);
        expect(failures).toEqual([null]);
    });

    it('ignores a search result after clearing the saved position', () => {
        const { map, state, placed, point } = mount({ lat: '1', lng: '2' });
        state.defer = true;
        map.search('Bergamo');
        map.clear();
        state.replies[0]({ results: [{ geometry: { location: point(3, 4) } }], status: 'OK' });
        expect(state.markerShown).toBe(false);
        expect(placed).toEqual([]);
    });

    it('keeps a drag made while a search was pending', () => {
        const { map, state, placed, point } = mount({ lat: '1', lng: '2' });
        state.defer = true;
        map.search('Bergamo');
        state.marker = point(5, 6);
        state.drag();
        state.replies[0]({ results: [{ geometry: { location: point(3, 4) } }], status: 'OK' });
        expect(placed).toEqual([{ lat: '5.0000000', lng: '6.0000000' }]);
        expect(state.marker?.lat()).toBe(5);
    });

    it('ignores a late failure from an older search', () => {
        const { map, state, placed, failures, point } = mount(null);
        state.defer = true;
        map.search('Nowhere');
        map.search('Bergamo');
        state.replies[1]({ results: [{ geometry: { location: point(3, 4) } }], status: 'OK' });
        state.replies[0]({ results: null, status: 'ZERO_RESULTS' });
        expect(placed).toEqual([{ lat: '3.0000000', lng: '4.0000000' }]);
        expect(failures).toEqual([null]);
    });

    it('takes the marker off the map when the position is cleared, and stops after disposal', () => {
        const stub = stubMaps();
        stub.state.geocoded = { results: [{ geometry: { location: stub.point(3, 4) } }], status: 'OK' };
        const { map, placed, state } = mount({ lat: '1.0000000', lng: '2.0000000' }, stub);
        map.clear();
        expect(state.markerShown).toBe(false);
        map.dispose();
        state.drag();
        map.search('Bergamo');
        expect(placed).toEqual([]);
    });
});

const FIELD: FormField = {
    key: 'lat',
    kind: 'coordinates',
    label: 'field.position',
    required: false,
    perLocale: false,
    width: 'col-span-12 sm:col-span-10',
    modalWidth: null,
    rowItem: null,
    tab: 'content',
    lng: 'lng',
    mapsKey: null,
};

function render(field: FormField, lat: string | null, lng: string | null): string {
    const props: FieldProps = {
        field,
        name: 'lat',
        id: 'field-lat',
        labelId: 'field-lat-label',
        label: 'Position',
        value: lat,
        onChange: () => {},
        required: false,
        invalid: false,
        paired: { name: 'lng', id: 'field-lng', value: lng, onChange: () => {}, invalid: false, error: null },
    };
    return renderToStaticMarkup(
        createElement(I18nextProvider, { i18n: createAdminI18n() }, createElement(CoordinatesField, props)),
    );
}

describe('the Coordinates field', () => {
    it('warns without a key and keeps the map, saved position and clear action visible', () => {
        const html = render(FIELD, '45.6951822', '-9.0000000');
        expect(html).toContain('Missing or invalid Google Maps key.');
        expect(html).toContain('45.6951822, -9.0000000');
        expect(html).toContain('Clear position');
        expect(html).toContain('height:300px');
        expect(html).not.toContain('hidden=""');
    });

    it('with a maps key shows no unavailable message before the map loads', () => {
        const html = render({ ...FIELD, mapsKey: 'browser-key' }, null, null);
        expect(html).not.toContain('role="alert"');
        expect(html).not.toContain('Clear position');
        expect(html).toContain('Address');
    });
});
