// Port of eraCmsPhp components/admin/AdminMapField.vue (GeoMap): an address search over a Google map with a draggable
// marker, the picked latitude and longitude posted under the field's key and its `lng` key. The clear action, which PHP
// lacks, removes both together.
import { useEffect, useEffectEvent, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import {
    loadGoogleMaps,
    mountCoordinatesMap,
    type Coordinates,
    type CoordinatesMap,
    type SearchFailure,
} from './coordinatesMap';
import { text, type FieldProps } from './types';

/** Between the latitude and the longitude under the map, as AdminMapField.vue shows them. */
const PAIR_SEPARATOR = ', ';

export default function CoordinatesField(props: FieldProps) {
    const { t } = useTranslation('admin');
    const lngField = props.end!;
    const lat = text(props.value);
    const lng = text(lngField.value);
    const hasPosition = lat !== '' && lng !== '';
    const mapsKey = props.field.mapsKey ?? null;
    const [address, setAddress] = useState('');
    const [unavailable, setUnavailable] = useState(mapsKey === null);
    const [failure, setFailure] = useState<SearchFailure | null>(null);
    const canvas = useRef<HTMLDivElement>(null);
    const map = useRef<CoordinatesMap | null>(null);
    const place = useEffectEvent((coordinates: Coordinates) => {
        props.onChange(coordinates.lat);
        lngField.onChange(coordinates.lng);
    });
    const saved = useRef<Coordinates | null>(hasPosition ? { lat, lng } : null);

    useEffect(() => {
        if (mapsKey === null || !canvas.current) return;
        const element = canvas.current;
        let disposed = false;
        const authFailure = () => setUnavailable(true);
        window.gm_authFailure = authFailure;
        loadGoogleMaps(mapsKey).then(
            (maps) => {
                if (disposed) return;
                map.current = mountCoordinatesMap(maps, element, saved.current, {
                    place,
                    searchFailed: setFailure,
                });
            },
            () => {
                if (!disposed) setUnavailable(true);
            },
        );
        return () => {
            disposed = true;
            map.current?.dispose();
            map.current = null;
            if (window.gm_authFailure === authFailure) delete window.gm_authFailure;
        };
    }, [mapsKey]);

    function clear() {
        map.current?.clear();
        setFailure(null);
        props.onChange(null);
        lngField.onChange(null);
    }

    const message = unavailable ? t('map.unavailable') : failure && t(`map.${failure}`);

    return (
        <div
            className="@container flex min-w-0 flex-col gap-3"
            role="group"
            aria-labelledby={props.labelId}
            aria-describedby={[props.errorId, lngField.errorId].filter(Boolean).join(' ') || undefined}
        >
            <div className="flex min-w-0 flex-col gap-2 @sm:flex-row @sm:items-end">
                <div className="flex min-w-0 flex-1 flex-col gap-2">
                    <label htmlFor={props.id} className="form-label mb-0">
                        {t('map.address')}
                    </label>
                    <input
                        id={props.id}
                        aria-invalid={props.invalid || lngField.invalid || undefined}
                        className="form-control h-[44px]"
                        type="text"
                        value={address}
                        placeholder={t('map.address')}
                        onChange={(event) => setAddress(event.target.value)}
                        onKeyDown={(event) => {
                            if (event.key !== 'Enter') return;
                            event.preventDefault();
                            map.current?.search(address);
                        }}
                    />
                </div>
                <button
                    type="button"
                    className="btn btn-outline h-[44px] w-full @sm:w-auto"
                    onClick={() => map.current?.search(address)}
                >
                    <i className="fa fa-search" aria-hidden="true" /> {t('map.search')}
                </button>
            </div>
            {message && (
                <p role="alert" className="mt-1 text-[13px] text-destructive">
                    {message}
                </p>
            )}
            <div
                ref={canvas}
                hidden={unavailable}
                className="w-full min-w-0 overflow-hidden rounded-lg border border-input bg-muted"
                style={{ height: 300 }}
            />
            {hasPosition && (
                <div className="flex min-w-0 flex-wrap items-center gap-3">
                    <small className="break-all font-mono text-[12px] leading-relaxed text-muted-foreground">
                        {[lat, lng].join(PAIR_SEPARATOR)}
                    </small>
                    <button type="button" className="btn btn-outline" onClick={clear}>
                        <i className="fa fa-times" aria-hidden="true" /> {t('map.clear')}
                    </button>
                </div>
            )}
            {props.error}
            {lngField.error}
        </div>
    );
}
