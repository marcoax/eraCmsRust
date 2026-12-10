// Port of eraCmsPhp admin/inputs/container_media.blade.php with components/admin/form/media-field and saved-file.blade.php,
// the dropzone of AdminFileUpload.vue and the XHR of composable/useFilePondAction.ts: one card, the dropzone above and
// the stored file below. An upload is stored at once and its media id goes into the form; the stored file stays shown
// until the save, and nothing is deleted before it. An image field previews the upload in the dropzone and, on a phone,
// offers the camera button of AdminFileUpload.vue; its stored image shows its thumbnail, and the thumbnail and the eye
// preview it in a dialog. Documents open in a new tab.
import 'filepond/dist/filepond.min.css';
import 'filepond-plugin-image-preview/dist/filepond-plugin-image-preview.min.css';
import type { ProcessServerConfigFunction } from 'filepond';
import FilePondPluginFileValidateType from 'filepond-plugin-file-validate-type';
import FilePondPluginImagePreview from 'filepond-plugin-image-preview';
import { type ChangeEvent, useEffect, useMemo, useRef, useState } from 'react';
import { FilePond, registerPlugin } from 'react-filepond';
import { useTranslation } from 'react-i18next';
import AdminImagePreview from '../AdminImagePreview';
import type { FieldProps, StoredFile } from './types';

registerPlugin(FilePondPluginFileValidateType, FilePondPluginImagePreview);

const KILOBYTES_PER_MEGABYTE = 1024;
const UPLOAD_FIELD = 'file';
const XSRF_COOKIE = 'XSRF-TOKEN';
const EXTENSION_SEPARATOR = ' · ';
const LIST_SEPARATOR = ', ';

function escapeHtml(text: string): string {
    return text.replace(/[&<>"']/g, (character) => `&#${character.charCodeAt(0)};`);
}

/** The CSRF token the server leaves in its cookie, sent back in `X-XSRF-TOKEN` as the Inertia client does. */
function xsrfToken(): string {
    const cookie = document.cookie.split('; ').find((entry) => entry.startsWith(`${XSRF_COOKIE}=`));
    return cookie ? decodeURIComponent(cookie.slice(XSRF_COOKIE.length + 1)) : '';
}

export default function MediaUploadField({ field, id, labelId, value, onChange, errorId, invalid }: FieldProps) {
    const { t } = useTranslation('admin');
    const isImage = field.kind === 'imageUpload';
    const extensions = field.extensions ?? [];
    const maxKilobytes = field.maxKilobytes ?? 0;
    const initial = useRef(value);
    const [stored, setStored] = useState<StoredFile | null>(value === null ? null : (field.stored ?? null));
    const uploaded = useRef(false);
    const [uploadError, setUploadError] = useState('');
    const pond = useRef<FilePond>(null);

    // FilePond names its file input after the drop text: the field label names it instead, as AdminFileUpload.vue.
    useEffect(() => {
        const input = document.getElementById(id)?.querySelector('input[type="file"]');
        if (!input) return;
        input.setAttribute('aria-labelledby', labelId);
        const describedBy = [uploadError && `${id}-upload-error`, errorId].filter(Boolean).join(' ');
        if (describedBy) input.setAttribute('aria-describedby', describedBy);
        else input.removeAttribute('aria-describedby');
    });

    /** The server's refusal, a Label key such as `media.wrongType`, in the Admin Locale. */
    function refusal(message: unknown): string {
        switch (message) {
            case 'media.wrongType':
                return t('media.wrongType', { extensions: extensions.join(LIST_SEPARATOR) });
            case 'media.tooLarge':
                return t('media.tooLarge', { megabytes: maxKilobytes / KILOBYTES_PER_MEGABYTE });
            case 'media.tooWide':
                return t('media.tooWide', { pixels: field.maxDimension ?? 0 });
            default:
                return t('media.error');
        }
    }

    const process: ProcessServerConfigFunction = (fieldName, file, _metadata, load, error, progress, abort) => {
        setUploadError('');
        const body = new FormData();
        body.append(fieldName, file, file.name);
        const request = new XMLHttpRequest();
        request.open('POST', field.uploadUrl ?? '');
        request.setRequestHeader('Accept', 'application/json');
        request.setRequestHeader('X-XSRF-TOKEN', xsrfToken());
        request.upload.onprogress = (event) => progress(event.lengthComputable, event.loaded, event.total);
        const fail = (message: string) => {
            setUploadError(message);
            error(message);
        };
        request.onerror = () => fail(t('media.error'));
        request.ontimeout = () => fail(t('media.error'));
        request.onload = () => {
            let response: { id?: unknown; errors?: Record<string, unknown[]> } | null = null;
            try {
                response = JSON.parse(request.responseText);
            } catch {
                response = null;
            }
            if (request.status < 200 || request.status >= 300 || typeof response?.id !== 'number') {
                fail(refusal(response?.errors?.[UPLOAD_FIELD]?.[0]));
                return;
            }
            uploaded.current = true;
            load(String(response.id));
            onChange(response.id);
        };
        request.send(body);

        return {
            abort: () => {
                request.abort();
                abort();
            },
        };
    };

    /** The × on the uploaded item: the stored file is the value again, nothing was saved yet. */
    function onRemoved() {
        if (!uploaded.current) return;
        uploaded.current = false;
        onChange(stored === null ? null : initial.current);
    }

    // FilePond keeps the options it was given: stable wrappers reach this render's handlers.
    const latest = useRef({ process, onRemoved });
    useEffect(() => {
        latest.current = { process, onRemoved };
    });
    const server = useMemo(
        () => ({
            process: ((...args) => latest.current.process(...args)) as ProcessServerConfigFunction,
            revert: null,
            fetch: null,
            restore: null,
            load: null,
        }),
        [],
    );

    /** Hands the photos picked through the phone button to FilePond, which uploads them like a dropped file. */
    function addPhotos(event: ChangeEvent<HTMLInputElement>) {
        const files = Array.from(event.target.files ?? []);
        event.target.value = '';
        if (files.length > 0) void pond.current?.addFiles(files);
    }

    /** Delete only clears the value: the save deletes the file. An upload waiting in the dropzone stays the value. */
    function remove() {
        setStored(null);
        if (!uploaded.current) onChange(null);
    }

    const dropLabel = `<span class="media-dropzone-label">
        <span class="media-dropzone-icon" aria-hidden="true"><i class="fa-solid fa-cloud-arrow-up"></i></span>
        <span class="flex min-w-0 flex-col gap-0.5">
            <span class="font-medium text-foreground">${escapeHtml(t('media.drop'))} <span class="filepond--label-action">${escapeHtml(t('media.browse'))}</span></span>
            <span class="font-mono text-xs uppercase">${escapeHtml(extensions.join(EXTENSION_SEPARATOR))}</span>
        </span>
    </span>`;

    return (
        <div className={`media-field${invalid ? ' border-destructive' : ''}`}>
            <div className="media-dropzone">
                {isImage && (
                    <label className="btn btn-primary mb-3 w-full normal-case tracking-normal sm:hidden">
                        <i className="fa-solid fa-camera" aria-hidden="true" />
                        {t('media.takePhotos')}
                        <input type="file" accept="image/*" className="sr-only" onChange={addPhotos} />
                    </label>
                )}
                {/* One upload at a time: the server picks a free file name before writing. */}
                <FilePond
                    id={id}
                    ref={pond}
                    name={UPLOAD_FIELD}
                    labelIdle={dropLabel}
                    acceptedFileTypes={field.accept}
                    labelFileTypeNotAllowed={t('media.wrongType', { extensions: extensions.join(LIST_SEPARATOR) })}
                    fileValidateTypeLabelExpectedTypes={t('media.expectedTypes', {
                        extensions: extensions.join(LIST_SEPARATOR),
                    })}
                    allowImagePreview={isImage}
                    allowMultiple={false}
                    maxFiles={1}
                    maxParallelUploads={1}
                    instantUpload
                    server={server}
                    onaddfile={(error) => {
                        if (!error) setUploadError('');
                    }}
                    onerror={(error) => {
                        const main = (error as { main?: string } | null)?.main;
                        if (error && !uploadError) setUploadError(main || error.body || t('media.error'));
                    }}
                    onremovefile={() => latest.current.onRemoved()}
                />
                {uploadError && (
                    <p id={`${id}-upload-error`} className="mt-1 text-[13px] text-destructive">
                        {uploadError}
                    </p>
                )}
            </div>
            {stored && (
                <div className="media-field-saved">
                    {stored.thumbnail && stored.url ? (
                        <AdminImagePreview
                            src={stored.url}
                            thumbnail={stored.thumbnail}
                            title={stored.name}
                            label={t('media.view')}
                            closeLabel={t('media.close')}
                        />
                    ) : (
                        <span
                            className="inline-flex size-9 shrink-0 items-center justify-center rounded-md bg-accent text-primary"
                            aria-hidden="true"
                        >
                            <i className="fa-solid fa-file-lines" />
                        </span>
                    )}
                    <div className="min-w-0 flex-1 truncate font-medium">{stored.name}</div>
                    <div className="media-actions">
                        {stored.thumbnail && stored.url ? (
                            <AdminImagePreview
                                src={stored.url}
                                title={stored.name}
                                label={t('media.view')}
                                closeLabel={t('media.close')}
                            />
                        ) : stored.url ? (
                            <a
                                href={stored.url}
                                target="_blank"
                                rel="noreferrer"
                                aria-label={t('media.view')}
                                title={t('media.view')}
                            >
                                <i className="fa-solid fa-eye" aria-hidden="true" />
                            </a>
                        ) : null}
                        <button
                            type="button"
                            data-clear-file
                            aria-label={t('media.delete')}
                            title={t('media.delete')}
                            onClick={remove}
                        >
                            <i className="fa-solid fa-trash" aria-hidden="true" />
                        </button>
                    </div>
                </div>
            )}
        </div>
    );
}
