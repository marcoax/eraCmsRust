// eraCms PHP `components/website/media/thumbnail.blade.php`, with its lightbox.
import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { SlideButtons, useSlides } from './ArticleMedia';

export interface GalleryImage {
    src: string;
    thumbnail: string;
    title: string | null;
    alt: string;
}

/** A modal `<dialog>`: the browser keeps the focus inside, closes it on Escape and gives the focus back. */
function Lightbox({ images, start, onClose }: { images: GalleryImage[]; start: number; onClose: () => void }) {
    const { t } = useTranslation('website');
    const dialog = useRef<HTMLDialogElement>(null);
    const { index, step, onKeyDown } = useSlides(images.length, start);
    const image = images[index];

    useEffect(() => {
        dialog.current?.showModal();
    }, []);

    return (
        <dialog ref={dialog} className="lightbox" onClose={onClose} onKeyDown={onKeyDown}>
            <figure className="relative m-0">
                <img src={image.src} alt={image.alt} />
                {image.title && <figcaption>{image.title}</figcaption>}
                {images.length > 1 && <SlideButtons step={step} />}
            </figure>
            <button
                type="button"
                className="slide-button top-3 right-3 translate-y-0"
                aria-label={t('article.close')}
                onClick={() => dialog.current?.close()}
            >
                <i className="fa-solid fa-xmark" aria-hidden="true" />
            </button>
        </dialog>
    );
}

export default function ImageGrid({ images }: { images: GalleryImage[] }) {
    const { t } = useTranslation('website');
    const [opened, setOpened] = useState<number>();

    return (
        <section className="page-section">
            <div className="home-container">
                <h2 className="eyebrow pb-5 text-ink-600">{t('article.gallery')}</h2>
                <ul className="m-0 grid list-none grid-cols-1 gap-4 p-0 sm:grid-cols-2 lg:grid-cols-4">
                    {images.map((image, index) => (
                        <li key={image.src}>
                            <button type="button" className="thumbnail-item" onClick={() => setOpened(index)}>
                                <img
                                    src={image.thumbnail}
                                    alt={image.alt || image.title || t('article.enlarge', { number: index + 1 })}
                                    loading="lazy"
                                />
                                {image.title && <span className="thumbnail-caption">{image.title}</span>}
                            </button>
                        </li>
                    ))}
                </ul>
            </div>
            {opened !== undefined && <Lightbox images={images} start={opened} onClose={() => setOpened(undefined)} />}
        </section>
    );
}
