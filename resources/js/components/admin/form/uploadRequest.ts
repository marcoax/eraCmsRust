// The XHR of every admin upload, after eraCms PHP composable/useFilePondAction.ts.
import type { ProcessServerConfigFunction } from 'filepond';
import type { TFunction } from 'i18next';
import { leaveIfSessionEnded } from '../leaveIfSessionEnded';
import { xsrfToken } from '../xsrfToken';
import { fileSize } from './SavedFile';

export const UPLOAD_FIELD = 'file';
export const LIST_SEPARATOR = ', ';

type UploadLimits = { extensions: string[]; maxKilobytes: number; maxDimension?: number | null };

/** The server's refusal, a Label key such as `media.wrongType`, in the Admin Locale. */
export function uploadRefusal(t: TFunction<'admin'>, message: unknown, limits: UploadLimits): string {
    switch (message) {
        case 'media.wrongType':
            return t('media.wrongType', { extensions: limits.extensions.join(LIST_SEPARATOR) });
        case 'media.tooLarge':
            return t('media.tooLarge', { size: fileSize(limits.maxKilobytes) });
        case 'media.tooWide':
            return t('media.tooWide', { pixels: limits.maxDimension ?? 0 });
        case 'media.unknownCategory':
            return t('media.unknownCategory');
        default:
            return t('media.error');
    }
}

/** The refusal to show: the file's own error, or another field's such as a stale category. */
export function uploadServerError(response: { errors?: Record<string, unknown[]> } | null): unknown {
    const errors = response?.errors;

    return errors?.[UPLOAD_FIELD]?.[0] ?? Object.values(errors ?? {}).flat()[0];
}

type Upload = {
    url: string;
    /** Fields sent beside the file. */
    fields?: Record<string, string>;
    args: Parameters<ProcessServerConfigFunction>;
    /** The server id of an accepted upload, or `null` when the answer is not one. */
    accept: (response: unknown) => string | null;
    /** `message` is the server's refusal of the file, when it gave one. */
    refuse: (message: unknown) => string;
};

export function uploadRequest({ url, fields = {}, args, accept, refuse }: Upload) {
    const [fieldName, file, , load, error, progress, abort] = args;
    const body = new FormData();
    body.append(fieldName, file, file.name);
    Object.entries(fields).forEach(([name, value]) => body.append(name, value));
    const request = new XMLHttpRequest();
    request.open('POST', url);
    request.setRequestHeader('Accept', 'application/json');
    request.setRequestHeader('X-XSRF-TOKEN', xsrfToken());
    request.upload.onprogress = (event) => progress(event.lengthComputable, event.loaded, event.total);
    request.onerror = () => error(refuse(undefined));
    request.ontimeout = () => error(refuse(undefined));
    request.onload = () => {
        if (leaveIfSessionEnded(request.status)) return;
        let response: { errors?: Record<string, unknown[]> } | null = null;
        try {
            response = JSON.parse(request.responseText);
        } catch {
            response = null;
        }
        const id = request.status >= 200 && request.status < 300 ? accept(response) : null;
        if (id === null) {
            error(refuse(uploadServerError(response)));
            return;
        }
        load(id);
    };
    request.send(body);

    return {
        abort: () => {
            request.abort();
            abort();
        },
    };
}
