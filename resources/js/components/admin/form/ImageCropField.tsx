// Port of eraCmsPhp admin/inputs/cropper.blade.php in container_media.blade.php, with admin/cropper-fields.ts,
// AdminCropperPreview.vue and the `cropper` destination of AdminFileUpload.vue: the dropzone hands the chosen image to
// Cropper.js, and the crop leaves with the save as a data URI under the field's `cropped` key. The crop already stored
// stays shown below until the save replaces it.
import 'cropperjs/dist/cropper.css';
import 'filepond/dist/filepond.min.css';
import Cropper from 'cropperjs';
import FilePondPluginFileValidateType from 'filepond-plugin-file-validate-type';
import { useEffect, useRef, useState } from 'react';
import { FilePond, registerPlugin } from 'react-filepond';
import { useTranslation } from 'react-i18next';
import AdminImagePreview from '../AdminImagePreview';
import SavedFile, { dropzoneLabel } from './SavedFile';
import { controlClass, text, type FieldProps, type StoredFile } from './types';

registerPlugin(FilePondPluginFileValidateType);

const LIST_SEPARATOR = ', ';
const ZOOM_STEP = 0.1;
/** eraCms PHP `DataCropper` stores a JPEG. */
const CROP_TYPE = 'image/jpeg';
const BASE64_MARKER = ';base64,';
const TOOLBAR_BUTTON = 'btn btn-outline';
/** The image being cropped is the Cropper.js canvas's source: the preview names it. */
const DECORATIVE = '';

/** The crop as the server reads it, the chosen file's name carried as the data URI's `name` parameter. */
function withName(dataUrl: string, name: string): string {
    return dataUrl.replace(BASE64_MARKER, `;name=${encodeURIComponent(name)}${BASE64_MARKER}`);
}

export default function ImageCropField({ field, id, labelId, value, onChange, error, paired }: FieldProps) {
    const { t } = useTranslation('admin');
    const extensions = field.extensions ?? [];
    const settings = field.cropper!;
    const [stored, setStored] = useState<StoredFile | null>(value === null ? null : (field.stored ?? null));
    const [cropping, setCropping] = useState(false);
    const [loadError, setLoadError] = useState(false);
    const pond = useRef<FilePond>(null);
    const image = useRef<HTMLImageElement>(null);
    const cropper = useRef<Cropper | null>(null);
    const objectUrl = useRef<string | null>(null);
    const loading = useRef(false);
    const latest = useRef({ onCrop: paired?.onChange });
    useEffect(() => {
        latest.current = { onCrop: paired?.onChange };
    });

    function release() {
        cropper.current?.destroy();
        cropper.current = null;
        if (objectUrl.current) URL.revokeObjectURL(objectUrl.current);
        objectUrl.current = null;
    }

    useEffect(() => release, []);

    useEffect(() => {
        const form = image.current?.closest('form');
        function guardSubmit(event: Event) {
            if (loading.current) event.preventDefault();
        }
        form?.addEventListener('submit', guardSubmit, true);
        return () => form?.removeEventListener('submit', guardSubmit, true);
    }, []);

    // FilePond names its file input after the drop text: the field label names it instead, as AdminFileUpload.vue.
    useEffect(() => {
        document.getElementById(id)?.querySelector('input[type="file"]')?.setAttribute('aria-labelledby', labelId);
    });

    function select(file: File) {
        release();
        loading.current = true;
        setCropping(false);
        setLoadError(false);
        latest.current.onCrop?.(null);
        const img = image.current!;
        objectUrl.current = URL.createObjectURL(file);
        img.src = objectUrl.current;
        const crop = () => {
            if (loading.current) return;
            const canvas = cropper.current?.getCroppedCanvas({
                width: settings.width,
                height: settings.height,
                fillColor: settings.fillColor,
                imageSmoothingEnabled: true,
                imageSmoothingQuality: 'high',
            });
            if (canvas) latest.current.onCrop?.(withName(canvas.toDataURL(CROP_TYPE), file.name));
        };
        cropper.current = new Cropper(img, {
            aspectRatio: settings.aspectRatio,
            viewMode: 0,
            dragMode: 'move',
            ready: () => {
                loading.current = false;
                crop();
                setCropping(true);
            },
            crop,
        });
    }

    function failToLoad() {
        if (!loading.current) return;
        release();
        image.current?.removeAttribute('src');
        loading.current = false;
        setLoadError(true);
    }

    /** Delete only clears the value: the save deletes the file. A crop waiting to be saved still replaces it. */
    function remove() {
        setStored(null);
        onChange(null);
    }

    return (
        <div className={controlClass(field, `media-field${error || paired?.error ? ' border-destructive' : ''}`)}>
            <div className="media-dropzone">
                <FilePond
                    id={id}
                    ref={pond}
                    labelIdle={dropzoneLabel(t('media.drop'), t('media.browse'), extensions, 'fa-crop-simple')}
                    acceptedFileTypes={field.accept}
                    labelFileTypeNotAllowed={t('media.wrongType', { extensions: extensions.join(LIST_SEPARATOR) })}
                    fileValidateTypeLabelExpectedTypes={t('media.expectedTypes', {
                        extensions: extensions.join(LIST_SEPARATOR),
                    })}
                    allowMultiple={false}
                    maxFiles={1}
                    instantUpload={false}
                    onaddfile={(failure, item) => {
                        if (!failure) select(item.file as File);
                        pond.current?.removeFile(item.id);
                    }}
                />
                {cropping && (
                    <div className="my-[0.5em] flex flex-wrap gap-[5px] [&>button]:flex-1">
                        <button
                            type="button"
                            className={TOOLBAR_BUTTON}
                            onClick={() => cropper.current?.zoom(ZOOM_STEP)}
                        >
                            <i className="fa-solid fa-plus" aria-hidden="true" />
                            {t('cropper.zoomIn')}
                        </button>
                        <button
                            type="button"
                            className={TOOLBAR_BUTTON}
                            onClick={() => cropper.current?.zoom(-ZOOM_STEP)}
                        >
                            <i className="fa-solid fa-minus" aria-hidden="true" />
                            {t('cropper.zoomOut')}
                        </button>
                        <AdminImagePreview
                            src={text(paired?.value ?? null)}
                            title={t('cropper.preview')}
                            label={t('cropper.preview')}
                            closeLabel={t('media.close')}
                            trigger={{
                                className: TOOLBAR_BUTTON,
                                content: (
                                    <>
                                        <i className="fa-solid fa-eye" aria-hidden="true" />
                                        {t('cropper.preview')}
                                    </>
                                ),
                            }}
                        />
                    </div>
                )}
                <div className="max-h-[60vh] [&:not(:has(img[src]))]:hidden">
                    <img
                        ref={image}
                        id={`cropper-container-${field.key}`}
                        className="w-full"
                        alt={DECORATIVE}
                        onError={failToLoad}
                    />
                </div>
                {loadError && (
                    <p role="alert" className="text-destructive">
                        {t('cropper.invalid')}
                    </p>
                )}
                {paired?.error}
                {error}
            </div>
            {stored && <SavedFile stored={stored} onDelete={remove} />}
        </div>
    );
}
