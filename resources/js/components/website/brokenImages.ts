/** What eraCms PHP `ImageGenerator` serves for a missing image. */
export const PLACEHOLDER_IMAGE = '/website/images/placeholder.png';

/** Shows the placeholder for every image that cannot load, the ones inside the HTML of a text too. */
export function replaceBrokenImages(root: Document) {
    const onError = (event: Event) => {
        if (event.target instanceof HTMLImageElement) {
            showPlaceholder(event.target);
        }
    };

    root.addEventListener('error', onError, true);
    // The images of the first page may have failed before this runs, and their event is gone...
    root.querySelectorAll('img').forEach((image) => {
        if (image.hasAttribute('src') && image.complete && image.naturalWidth === 0) {
            showPlaceholder(image);
        }
    });

    return () => root.removeEventListener('error', onError, true);
}

function showPlaceholder(image: HTMLImageElement) {
    if (image.getAttribute('src') === PLACEHOLDER_IMAGE) {
        return;
    }
    image
        .closest('picture')
        ?.querySelectorAll('source')
        .forEach((source) => source.remove());
    image.removeAttribute('srcset');
    image.src = PLACEHOLDER_IMAGE;
}
