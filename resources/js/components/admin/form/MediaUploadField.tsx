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
import SavedFile, { dropzoneLabel, fileSize } from './SavedFile';
import { controlClass, type FieldProps, type StoredFile } from './types';
import { LIST_SEPARATOR, UPLOAD_FIELD, uploadRefusal, uploadRequest } from './uploadRequest';

registerPlugin(FilePondPluginFileValidateType, FilePondPluginImagePreview);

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

    const process: ProcessServerConfigFunction = (...args) => {
        setUploadError('');
        return uploadRequest({
            url: field.uploadUrl ?? '',
            args,
            accept: (response) => {
                const media = (response as { id?: unknown } | null)?.id;
                if (typeof media !== 'number') return null;
                uploaded.current = true;
                onChange(media);
                return String(media);
            },
            refuse: (message) => {
                const refusal = uploadRefusal(t, message, {
                    extensions,
                    maxKilobytes,
                    maxDimension: field.maxDimension,
                });
                setUploadError(refusal);
                return refusal;
            },
        });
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

    const dropLabel = dropzoneLabel(
        t('media.drop'),
        t('media.browse'),
        extensions,
        'fa-cloud-arrow-up',
        t('media.maxSize', { size: fileSize(maxKilobytes) }),
    );

    return (
        <div className={controlClass(field, `media-field${invalid ? ' border-destructive' : ''}`)}>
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
            {stored && <SavedFile stored={stored} onDelete={remove} />}
        </div>
    );
}
