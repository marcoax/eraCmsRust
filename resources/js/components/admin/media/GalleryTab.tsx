// Port of eraCmsPhp admin/helper/form_media_upload, media_category, media_images, media_docs, media_actions and
// resources/js/admin/media-gallery.ts: the Media tab of a saved record. Every action is saved at once, apart from the
// form's own save.
import 'filepond/dist/filepond.min.css';
import type { ProcessServerConfigFunction } from 'filepond';
import FilePondPluginFileValidateType from 'filepond-plugin-file-validate-type';
import { type ChangeEvent, type ReactNode, useEffect, useMemo, useRef, useState } from 'react';
import { FilePond, registerPlugin } from 'react-filepond';
import { useTranslation } from 'react-i18next';
import Sortable from 'sortablejs';
import AdminImagePreview from '../AdminImagePreview';
import { notifyAdmin, useAdminConfirm } from '../AdminNotifier';
import ModalForm, { loadModalForm, type ModalFormData } from '../form/ModalForm';
import { dropzoneLabel, fileSize } from '../form/SavedFile';
import { LIST_SEPARATOR, UPLOAD_FIELD, uploadRefusal, uploadRequest } from '../form/uploadRequest';
import { leaveIfSessionEnded } from '../leaveIfSessionEnded';
import { xsrfToken } from '../xsrfToken';
import {
    documentIcon,
    type Galleries,
    type Gallery,
    type GalleryItem,
    humanSize,
    inOrder,
    moveVisible,
} from './gallery';

registerPlugin(FilePondPluginFileValidateType);

type Kind = keyof Galleries;

/** The thumbnail only decorates the button, which `label` names. */
const DECORATIVE = '';
const SIZE_SEPARATOR = ' · ';

/** No category, the value of the first chip. */
const NO_CATEGORY = null;

async function send(method: 'PUT' | 'PATCH' | 'DELETE', url: string, body?: object): Promise<boolean> {
    try {
        const response = await fetch(url, {
            method,
            headers: { Accept: 'application/json', 'Content-Type': 'application/json', 'X-XSRF-TOKEN': xsrfToken() },
            body: body && JSON.stringify(body),
        });
        leaveIfSessionEnded(response.status);
        return response.ok;
    } catch {
        return false;
    }
}

export default function GalleryTab({ gallery }: { gallery: Gallery }) {
    const { t } = useTranslation('admin');
    const confirm = useAdminConfirm();
    const [lists, setLists] = useState(gallery.lists);
    const [category, setCategory] = useState<number | null>(NO_CATEGORY);
    const [filtered, setFiltered] = useState(false);
    const [saving, setSaving] = useState<Record<Kind, boolean>>({ images: false, documents: false });
    const [publishing, setPublishing] = useState<number[]>([]);
    const [editing, setEditing] = useState<{ url: string; form: ModalFormData } | null>(null);
    const opening = useRef(false);

    function change(kind: Kind, update: (items: GalleryItem[]) => GalleryItem[]) {
        setLists((current) => ({ ...current, [kind]: update(current[kind]) }));
    }

    /** Adds what an upload stored, keeping the order and the switches as they are on screen. */
    function added(response: Galleries) {
        for (const kind of ['images', 'documents'] as const) {
            change(kind, (items) => [
                ...items,
                ...response[kind].filter((item) => !items.some((known) => known.id === item.id)),
            ]);
        }
    }

    async function reorder(kind: Kind, url: string, visible: number[], from: number, to: number) {
        const before = lists[kind].map((item) => item.id);
        const after = moveVisible(before, visible, from, to);
        change(kind, (items) => inOrder(items, after));
        setSaving((current) => ({ ...current, [kind]: true }));
        if (!(await send('PUT', url, { media: after }))) {
            change(kind, (items) => inOrder(items, before));
            notifyAdmin(t('media.orderNotSaved'), 'error');
        }
        setSaving((current) => ({ ...current, [kind]: false }));
    }

    async function publish(image: GalleryItem) {
        const set = (published: boolean) =>
            change('images', (items) => items.map((item) => (item.id === image.id ? { ...item, published } : item)));
        set(!image.published);
        setPublishing((current) => [...current, image.id]);
        if (!(await send('PATCH', image.actionUrl, { is_active: !image.published }))) {
            set(image.published);
            notifyAdmin(t('media.publicationNotSaved'), 'error');
        }
        setPublishing((current) => current.filter((id) => id !== image.id));
    }

    async function edit({ actionUrl: url }: GalleryItem) {
        if (opening.current) return;
        opening.current = true;
        const form = await loadModalForm(url);
        opening.current = false;
        if (form) setEditing({ url, form });
        else notifyAdmin(t('media.error'), 'error');
    }

    async function remove(kind: Kind, media: GalleryItem) {
        const accepted = await confirm({
            title: t('media.deleteTitle'),
            text: t('media.deleteConfirm', { name: media.title }),
            yes: t('list.delete'),
            no: t('list.cancel'),
            destructive: true,
        });
        if (!accepted) return;
        if (await send('DELETE', media.actionUrl)) {
            change(kind, (items) => items.filter((item) => item.id !== media.id));
            notifyAdmin(t('media.deleted'));
        } else {
            notifyAdmin(t('media.error'), 'error');
        }
    }

    function list(kind: Kind, orderUrl: string) {
        const isImages = kind === 'images';
        const shown = lists[kind].filter((item) => !filtered || item.categoryId === category);
        const visible = shown.map((item) => item.id);
        const move = (from: number, to: number) => void reorder(kind, orderUrl, visible, from, to);
        const actions = (media: GalleryItem, index: number) => (
            <MediaActions
                media={media}
                isImage={isImages}
                busy={saving[kind]}
                onUp={index === 0 ? null : () => move(index, index - 1)}
                onDown={index === shown.length - 1 ? null : () => move(index, index + 1)}
                onEdit={() => void edit(media)}
                onDelete={() => void remove(kind, media)}
            />
        );

        return (
            <section className="media-section">
                <h2 className="media-section-title">{t(isImages ? 'media.imageGallery' : 'media.documentGallery')}</h2>
                <SortableList
                    className={isImages ? 'media-gallery' : 'media-doc-list'}
                    busy={saving[kind]}
                    onMove={move}
                >
                    {lists[kind].map((media) => {
                        const index = visible.indexOf(media.id);
                        const hidden = index < 0;

                        return isImages ? (
                            <li key={media.id} data-media-id={media.id} className="media-tile" hidden={hidden}>
                                <div className="relative aspect-square">
                                    {media.url && (
                                        <AdminImagePreview
                                            src={media.url}
                                            title={media.title}
                                            label={t('media.preview')}
                                            closeLabel={t('media.close')}
                                            trigger={{
                                                className: 'block size-full cursor-zoom-in overflow-hidden rounded-md',
                                                content: (
                                                    <img
                                                        src={media.thumbnail ?? media.url}
                                                        alt={DECORATIVE}
                                                        className="size-full object-cover"
                                                    />
                                                ),
                                            }}
                                        />
                                    )}
                                    <DragHandle className="absolute top-1.5 left-1.5" />
                                </div>
                                <div className="flex min-w-0 flex-col gap-0.5 px-0.5">
                                    <div className="min-h-5 truncate text-sm font-medium">
                                        {media.title !== media.fileName && media.title}
                                    </div>
                                    <div className="min-h-4 truncate text-xs text-muted-foreground">
                                        {media.category}
                                    </div>
                                </div>
                                {gallery.canPublish && (
                                    <div className="media-publication">
                                        <span id={`media_${media.id}_publication_label`}>{t('media.published')}</span>
                                        <button
                                            type="button"
                                            role="switch"
                                            className="list-switch"
                                            aria-labelledby={`media_${media.id}_publication_label`}
                                            aria-checked={media.published}
                                            data-pending={publishing.includes(media.id) || undefined}
                                            onClick={() => !publishing.includes(media.id) && void publish(media)}
                                        />
                                    </div>
                                )}
                                {actions(media, index)}
                            </li>
                        ) : (
                            <li key={media.id} data-media-id={media.id} className="media-doc-row" hidden={hidden}>
                                <DragHandle />
                                <span
                                    className="inline-flex size-9 shrink-0 items-center justify-center rounded-md bg-accent text-primary"
                                    aria-hidden="true"
                                >
                                    <i className={`fa-solid fa-${documentIcon(media.extension)}`} />
                                </span>
                                <div className="flex min-w-0 flex-1 flex-col">
                                    <div className="truncate font-medium">{media.title}</div>
                                    <div className="truncate font-mono text-xs text-muted-foreground">
                                        {[media.extension.toUpperCase(), humanSize(media.size)].join(SIZE_SEPARATOR)}
                                    </div>
                                </div>
                                {actions(media, index)}
                            </li>
                        );
                    })}
                    {shown.length === 0 && (
                        <li className="media-empty">
                            <i
                                className={`fa-solid fa-${isImages ? 'images' : 'file-lines'} text-2xl`}
                                aria-hidden="true"
                            />
                            {filtered
                                ? t('media.noCategoryMatches')
                                : t(isImages ? 'media.noImages' : 'media.noDocuments')}
                        </li>
                    )}
                </SortableList>
            </section>
        );
    }

    return (
        <div className="flex flex-col gap-6">
            <div className="flex flex-col gap-4">
                {gallery.categories && (
                    <fieldset className="flex min-w-0 flex-col gap-2">
                        <legend className="mb-2 text-sm font-medium">{t('media.type')}</legend>
                        <div className="flex min-w-0 flex-col gap-2 sm:flex-row sm:items-center">
                            <button
                                type="button"
                                className="media-filter-toggle self-end sm:order-2 sm:self-auto"
                                aria-pressed={filtered}
                                aria-label={t('media.filterCategory')}
                                title={t('media.filterHelp')}
                                onClick={() => setFiltered((current) => !current)}
                            >
                                <i className="fa-solid fa-filter" aria-hidden="true" />
                            </button>
                            <div className="flex w-full min-w-0 gap-1.5 overflow-x-auto px-1 py-1 sm:w-auto sm:flex-1 sm:flex-wrap">
                                {[{ id: NO_CATEGORY, title: t('media.noCategory') }, ...gallery.categories].map(
                                    (option) => (
                                        <label key={option.id ?? ''} className="chip">
                                            <input
                                                type="radio"
                                                name="media_category"
                                                className="sr-only"
                                                checked={category === option.id}
                                                onChange={() => setCategory(option.id)}
                                            />
                                            {option.title}
                                        </label>
                                    ),
                                )}
                            </div>
                        </div>
                    </fieldset>
                )}
                <GalleryDropzone gallery={gallery} category={category} onUploaded={added} />
            </div>
            {gallery.imagesOrderUrl && list('images', gallery.imagesOrderUrl)}
            {gallery.documentsOrderUrl && list('documents', gallery.documentsOrderUrl)}
            {editing && (
                <ModalForm<Galleries>
                    {...editing}
                    model={t('form.media')}
                    onSaved={setLists}
                    onClose={() => setEditing(null)}
                />
            )}
        </div>
    );
}

/** Drags by the handle only; React, not Sortable, owns the order of the rows. */
function SortableList({
    className,
    busy,
    onMove,
    children,
}: {
    className: string;
    busy: boolean;
    onMove: (from: number, to: number) => void;
    children: ReactNode;
}) {
    const list = useRef<HTMLUListElement>(null);
    const sortable = useRef<Sortable>(null);
    const move = useRef(onMove);
    useEffect(() => {
        move.current = onMove;
    });

    useEffect(() => {
        if (!list.current) return;
        sortable.current = Sortable.create(list.current, {
            draggable: 'li[data-media-id]:not([hidden])',
            handle: '.media-drag-handle',
            animation: 150,
            onEnd: ({ item, from, oldIndex, oldDraggableIndex, newDraggableIndex }) => {
                if (oldIndex === undefined || oldDraggableIndex === undefined || newDraggableIndex === undefined)
                    return;
                if (oldDraggableIndex === newDraggableIndex) return;
                // Puts the row back where React left it.
                from.removeChild(item);
                from.insertBefore(item, from.children[oldIndex] ?? null);
                move.current(oldDraggableIndex, newDraggableIndex);
            },
        });
        return () => sortable.current?.destroy();
    }, []);

    useEffect(() => {
        sortable.current?.option('disabled', busy);
    }, [busy]);

    return (
        <ul ref={list} className={className} aria-busy={busy}>
            {children}
        </ul>
    );
}

function DragHandle({ className = '' }: { className?: string }) {
    const { t } = useTranslation('admin');

    return (
        <span className={`media-drag-handle ${className}`} title={t('media.dragToReorder')}>
            <i className="fa-solid fa-grip-vertical" aria-hidden="true" />
        </span>
    );
}

function MediaActions({
    media,
    isImage,
    busy,
    onUp,
    onDown,
    onEdit,
    onDelete,
}: {
    media: GalleryItem;
    isImage: boolean;
    busy: boolean;
    /** `null` at the edge of the list. */
    onUp: (() => void) | null;
    onDown: (() => void) | null;
    onEdit: () => void;
    onDelete: () => void;
}) {
    const { t } = useTranslation('admin');
    const moves = [
        { move: onUp, icon: 'arrow-up', label: t('media.moveUp') },
        { move: onDown, icon: 'arrow-down', label: t('media.moveDown') },
    ];

    return (
        <div className="media-actions">
            {moves.map(({ move, icon, label }) => (
                <button
                    key={icon}
                    type="button"
                    data-role="move-media"
                    className="sm:hidden"
                    aria-label={label}
                    aria-disabled={busy || !move}
                    aria-busy={busy}
                    onClick={() => !busy && move?.()}
                >
                    <i className={`fa-solid fa-${icon}`} aria-hidden="true" />
                </button>
            ))}
            <button
                type="button"
                data-role="edit-media"
                aria-label={t('list.edit')}
                title={t('list.edit')}
                onClick={onEdit}
            >
                <i className="fa-solid fa-pen" aria-hidden="true" />
            </button>
            {media.url &&
                (isImage ? (
                    <AdminImagePreview
                        src={media.url}
                        title={media.title}
                        label={t('media.preview')}
                        closeLabel={t('media.close')}
                    />
                ) : (
                    <a
                        href={media.url}
                        target="_blank"
                        rel="noreferrer"
                        aria-label={t('media.view')}
                        title={t('media.view')}
                    >
                        <i className="fa-solid fa-eye" aria-hidden="true" />
                    </a>
                ))}
            <button
                type="button"
                data-role="delete-media"
                aria-label={t('media.delete')}
                title={t('media.delete')}
                onClick={onDelete}
            >
                <i className="fa-solid fa-trash" aria-hidden="true" />
            </button>
        </div>
    );
}

function GalleryDropzone({
    gallery,
    category,
    onUploaded,
}: {
    gallery: Gallery;
    category: number | null;
    onUploaded: (lists: Galleries) => void;
}) {
    const { t } = useTranslation('admin');
    const [uploadError, setUploadError] = useState('');
    const pond = useRef<FilePond>(null);
    const { extensions, maxKilobytes, maxDimension } = gallery;

    const process: ProcessServerConfigFunction = (...args) => {
        setUploadError('');
        return uploadRequest({
            url: gallery.uploadUrl,
            fields: category === null ? {} : { category: String(category) },
            args,
            accept: (response) => {
                if (!response) return null;
                onUploaded(response as Galleries);
                return args[1].name;
            },
            refuse: (message) => {
                const refusal = uploadRefusal(t, message, { extensions, maxKilobytes, maxDimension });
                setUploadError(refusal);
                return refusal;
            },
        });
    };

    // FilePond keeps the options it was given: a stable wrapper reaches this render's category.
    const latest = useRef(process);
    useEffect(() => {
        latest.current = process;
    });
    const server = useMemo(
        () => ({
            process: ((...args) => latest.current(...args)) as ProcessServerConfigFunction,
            revert: null,
            fetch: null,
            restore: null,
            load: null,
        }),
        [],
    );

    function addPhotos(event: ChangeEvent<HTMLInputElement>) {
        const files = Array.from(event.target.files ?? []);
        event.target.value = '';
        if (files.length > 0) void pond.current?.addFiles(files);
    }

    return (
        <div className="media-dropzone">
            {gallery.imagesOrderUrl && (
                <label className="btn btn-primary mb-3 w-full normal-case tracking-normal sm:hidden">
                    <i className="fa-solid fa-camera" aria-hidden="true" />
                    {t('media.takePhotos')}
                    <input type="file" accept="image/*" multiple className="sr-only" onChange={addPhotos} />
                </label>
            )}
            {/* One upload at a time: the server picks a free file name before writing. */}
            <FilePond
                ref={pond}
                name={UPLOAD_FIELD}
                labelIdle={dropzoneLabel(
                    t('media.drop'),
                    t('media.browse'),
                    extensions,
                    'fa-cloud-arrow-up',
                    t('media.maxSize', { size: fileSize(maxKilobytes) }),
                )}
                acceptedFileTypes={gallery.accept}
                labelFileTypeNotAllowed={t('media.wrongType', { extensions: extensions.join(LIST_SEPARATOR) })}
                fileValidateTypeLabelExpectedTypes={t('media.expectedTypes', {
                    extensions: extensions.join(LIST_SEPARATOR),
                })}
                allowMultiple
                allowImagePreview={false}
                maxParallelUploads={1}
                instantUpload
                server={server}
                onerror={(error) => {
                    const main = (error as { main?: string } | null)?.main;
                    if (error) setUploadError((current) => current || main || error.body || t('media.error'));
                }}
            />
            {uploadError && <p className="mt-1 text-[13px] text-destructive">{uploadError}</p>}
        </div>
    );
}
