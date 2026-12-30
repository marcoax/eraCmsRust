// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { afterEach, beforeEach, expect, it, vi } from 'vite-plus/test';
import { createAdminI18n } from '../../../i18n/admin';
import type { ModalFormData } from '../form/ModalForm';
import GalleryTab from './GalleryTab';
import type { Galleries, Gallery, GalleryItem } from './gallery';

vi.mock('react-filepond', () => ({ registerPlugin: () => {}, FilePond: () => null }));
vi.mock('filepond-plugin-file-validate-type', () => ({ default: {} }));
vi.mock('sortablejs', () => ({ default: { create: () => ({ destroy: () => {}, option: () => {} }) } }));
const notify = vi.hoisted(() => vi.fn());
const ask = vi.hoisted(() => vi.fn(async () => true));
vi.mock('../AdminNotifier', () => ({
    useAdminConfirm: () => ask,
    notifyAdmin: (...args: unknown[]) => notify(...args),
}));

const i18n = createAdminI18n();
const url = '/admin-era/edit/articles/7/gallery/4';
const item: GalleryItem = {
    id: 4,
    title: 'Lake',
    fileName: 'lake.jpg',
    extension: 'jpg',
    size: 1024,
    categoryId: null,
    category: null,
    published: true,
    url: null,
    thumbnail: null,
    actionUrl: url,
};
const gallery: Gallery = {
    uploadUrl: '/admin-era/edit/articles/7/gallery',
    imagesOrderUrl: '/admin-era/edit/articles/7/gallery/order/images',
    documentsOrderUrl: null,
    accept: ['image/*'],
    extensions: ['jpg'],
    maxKilobytes: 1000,
    maxDimension: null,
    categories: null,
    canPublish: false,
    lists: { images: [item], documents: [] },
};
const form: ModalFormData = {
    fields: [
        {
            key: 'title',
            kind: 'input',
            label: 'field.title',
            required: true,
            perLocale: true,
            width: null,
            modalWidth: null,
            tab: 'content',
        },
    ],
    values: { title: 'Lake', secondary: { it: { title: 'Lago' } } },
    locales: ['en', 'it'],
};
const saved: Galleries = { images: [{ ...item, title: 'Pier' }], documents: [] };

let root: Root;
const request = vi.fn<typeof fetch>();
const dialog = () => document.querySelector<HTMLElement>('[role="dialog"]')!;
const editButton = () => document.querySelector<HTMLButtonElement>('[data-role="edit-media"]')!;
const saveButton = () =>
    [...dialog().querySelectorAll<HTMLButtonElement>('button')].find((button) => button.textContent === 'Save')!;

beforeEach(() => {
    vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true);
    vi.stubGlobal('fetch', request);
    root = createRoot(document.body.appendChild(document.createElement('div')));
    act(() =>
        root.render(
            <I18nextProvider i18n={i18n}>
                <GalleryTab gallery={gallery} />
            </I18nextProvider>,
        ),
    );
});

afterEach(() => {
    act(() => root.unmount());
    document.body.replaceChildren();
    vi.clearAllMocks();
    vi.unstubAllGlobals();
});

it('opens the media form from the edit button and shows the saved media in the gallery', async () => {
    request.mockImplementation(async (_url, options) =>
        options?.method === 'PUT' ? Response.json(saved) : Response.json(form),
    );

    act(() => editButton().click());
    await vi.waitFor(() => expect(dialog()).not.toBeNull());

    expect(request.mock.calls[0]).toEqual([url, { headers: { Accept: 'application/json' } }]);
    expect(document.querySelector<HTMLInputElement>('[name="title"]')?.value).toBe('Lake');

    act(() => saveButton().click());
    await vi.waitFor(() => expect(document.querySelector('[data-media-id="4"]')?.textContent).toContain('Pier'));

    const [putUrl, options] = request.mock.calls[1];
    expect(putUrl).toBe(url);
    expect(options?.method).toBe('PUT');
    expect(JSON.parse(options?.body as string)).toEqual(form.values);
    expect(dialog()).not.toBeNull();
});

it('reports when the media form cannot be loaded', async () => {
    request.mockResolvedValue(new Response('Server failure', { status: 500 }));

    act(() => editButton().click());
    await vi.waitFor(() => expect(notify).toHaveBeenCalledWith(i18n.t('admin:media.error'), 'error'));

    expect(dialog()).toBeNull();
});
