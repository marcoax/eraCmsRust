// Port of eraCmsPhp components/admin/form/saved-file.blade.php, the file an upload field's record holds, and of the drop
// text of AdminFileUpload.vue: shared by the upload and the image crop fields.
import { useTranslation } from 'react-i18next';
import AdminImagePreview from '../AdminImagePreview';
import type { StoredFile } from './types';

const EXTENSION_SEPARATOR = ' · ';

function escapeHtml(text: string): string {
    return text.replace(/[&<>"']/g, (character) => `&#${character.charCodeAt(0)};`);
}

const KILOBYTES_PER_MEGABYTE = 1024;

/** An upload limit in whole megabytes when it is one, in kilobytes otherwise: 1000 KiB is not shown as 0.98 MB. */
export function fileSize(kilobytes: number): string {
    return kilobytes % KILOBYTES_PER_MEGABYTE === 0 ? `${kilobytes / KILOBYTES_PER_MEGABYTE} MB` : `${kilobytes} KB`;
}

/** FilePond's idle label: the `icon` (a Font Awesome name), the drop text, the accepted types and, when given, the
 * size limit. eraCms PHP shows the types only. */
export function dropzoneLabel(
    drop: string,
    browse: string,
    extensions: string[],
    icon: string,
    limit?: string,
): string {
    const types = [...extensions, ...(limit ? [limit] : [])];
    return `<span class="media-dropzone-label">
        <span class="media-dropzone-icon" aria-hidden="true"><i class="fa-solid ${icon}"></i></span>
        <span class="flex min-w-0 flex-col gap-0.5">
            <span class="font-medium text-foreground">${escapeHtml(drop)} <span class="filepond--label-action">${escapeHtml(browse)}</span></span>
            <span class="font-mono text-xs uppercase">${escapeHtml(types.join(EXTENSION_SEPARATOR))}</span>
        </span>
    </span>`;
}

/** The stored file with its View and Delete: an image shows its thumbnail and previews in a dialog. */
export default function SavedFile({ stored, onDelete }: { stored: StoredFile; onDelete: () => void }) {
    const { t } = useTranslation('admin');

    return (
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
                    onClick={onDelete}
                >
                    <i className="fa-solid fa-trash" aria-hidden="true" />
                </button>
            </div>
        </div>
    );
}
