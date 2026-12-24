/** The Media tab's data, as `GalleryTab` in src/admin_form/gallery.rs sends it. */
export type GalleryItem = {
    id: number;
    title: string;
    fileName: string;
    extension: string;
    size: number;
    categoryId: number | null;
    category: string | null;
    published: boolean;
    url: string | null;
    thumbnail: string | null;
    actionUrl: string;
};

export type Galleries = { images: GalleryItem[]; documents: GalleryItem[] };

export type Gallery = {
    uploadUrl: string;
    imagesOrderUrl: string | null;
    documentsOrderUrl: string | null;
    accept: string[];
    extensions: string[];
    maxKilobytes: number;
    maxDimension: number | null;
    /** `null` when the section's media have no category. */
    categories: { id: number; title: string }[] | null;
    canPublish: boolean;
    lists: Galleries;
};

/** `all` with the visible id at `from` moved to `to`; hidden ids keep their places, as PHP `replaceVisibleOrder`. */
export function moveVisible(all: number[], visible: number[], from: number, to: number): number[] {
    const moved = [...visible];
    moved.splice(to, 0, ...moved.splice(from, 1));
    const shown = new Set(visible);
    let next = 0;
    return all.map((id) => (shown.has(id) ? moved[next++] : id));
}

/** `items` in the order of `ids`; those `ids` does not name, such as a later upload, stay at the end. */
export function inOrder<Item extends { id: number }>(items: Item[], ids: number[]): Item[] {
    const position = (item: Item) => (ids.includes(item.id) ? ids.indexOf(item.id) : ids.length);
    return [...items].sort((a, b) => position(a) - position(b));
}

const UNITS = ['B', 'KB', 'MB', 'GB'];

/** A size as PHP `StringHelper::humanReadableFileSize` writes it. */
export function humanSize(bytes: number): string {
    let size = bytes;
    let unit = 0;
    while (size >= 1024 && unit < UNITS.length - 1) {
        size /= 1024;
        unit++;
    }
    return `${Math.round(size * 100) / 100} ${UNITS[unit]}`;
}

const DOCUMENT_ICONS: Record<string, string> = { pdf: 'file-pdf', doc: 'file-word', zip: 'file-zipper' };

export function documentIcon(extension: string): string {
    return DOCUMENT_ICONS[extension.toLowerCase()] ?? 'file-lines';
}
