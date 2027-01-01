// @vitest-environment jsdom
import { act, type FormEvent } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { afterEach, beforeEach, expect, it, vi } from 'vite-plus/test';
import { createAdminI18n } from '../../../i18n/admin';
import ModalForm, { type ModalFormData } from './ModalForm';
import type { FormField } from './types';

const field = (key: string, kind: FormField['kind'], perLocale = false): FormField => ({
    key,
    kind,
    label: `field.${key === 'is_active' ? 'isActive' : key}`,
    required: key === 'title',
    perLocale,
    width: null,
    modalWidth: null,
    tab: 'content',
});

const FORM: ModalFormData = {
    fields: [field('title', 'input', true), field('sort', 'integer'), field('is_active', 'checkbox')],
    values: { title: 'Lake', sort: 10, is_active: true, secondary: { it: { title: 'Lago' } } },
    locales: ['en', 'it'],
};

let root: Root;
let opener: HTMLButtonElement;
const onSaved = vi.fn();
const onClose = vi.fn();
const onPageSubmit = vi.fn((event: FormEvent) => event.preventDefault());
const request = vi.fn<typeof fetch>();

const dialog = () => document.querySelector<HTMLElement>('[role="dialog"]')!;
const control = (name: string) => dialog().querySelector<HTMLInputElement>(`[name="${name}"]`)!;
const button = (label: string) =>
    [...dialog().querySelectorAll('button')].find(
        (candidate) => (candidate.getAttribute('aria-label') ?? candidate.textContent) === label,
    )!;
const press = (key: string, shiftKey = false) =>
    act(() => {
        (document.activeElement ?? document.body).dispatchEvent(
            new KeyboardEvent('keydown', { key, shiftKey, bubbles: true, cancelable: true }),
        );
    });

function type(name: string, value: string) {
    act(() => {
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(control(name), value);
        control(name).dispatchEvent(new Event('input', { bubbles: true }));
    });
}

beforeEach(() => {
    vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true);
    vi.stubGlobal('fetch', request);
    opener = document.body.appendChild(document.createElement('button'));
    opener.focus();
    root = createRoot(document.body.appendChild(document.createElement('div')));
    act(() =>
        root.render(
            <I18nextProvider i18n={createAdminI18n()}>
                <form onSubmit={onPageSubmit}>
                    <ModalForm form={FORM} url="/media/4" model="Media" onSaved={onSaved} onClose={onClose} />
                </form>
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

const save = () => act(async () => button('Save').click());

it('saves its values in both locales without submitting the form of the page', async () => {
    request.mockResolvedValue(Response.json({ images: [] }));
    type('title', 'Pier');
    act(() => button('it').click());
    type('secondary.it.title', 'Molo');
    act(() => control('is_active').click());

    await save();

    const [url, options] = request.mock.calls[0];
    expect(url).toBe('/media/4');
    expect(options?.method).toBe('PUT');
    expect(JSON.parse(options?.body as string)).toEqual({
        title: 'Pier',
        sort: 10,
        is_active: false,
        secondary: { it: { title: 'Molo' } },
    });
    expect(onSaved).toHaveBeenCalledExactlyOnceWith({ images: [] });
    expect(onPageSubmit).not.toHaveBeenCalled();
    expect(onClose).not.toHaveBeenCalled();
});

it('keeps the entered values of a refused save and focuses the first error in its locale', async () => {
    request.mockResolvedValue(
        Response.json({ message: '', errors: { 'secondary.it.title': ['list.titleRequired'] } }, { status: 422 }),
    );
    type('title', 'Pier');

    await save();

    const refused = control('secondary.it.title');
    expect(document.activeElement).toBe(refused);
    expect(document.getElementById(refused.getAttribute('aria-describedby')!)?.textContent).toBe(
        'The title field is required.',
    );
    expect(onSaved).not.toHaveBeenCalled();
    act(() => button('en').click());
    expect(control('title').value).toBe('Pier');
});

it('closes on Escape, Cancel and Close, saving nothing', () => {
    press('Escape');
    act(() => button('Cancel').click());
    act(() => button('Close').click());

    expect(onClose).toHaveBeenCalledTimes(3);
    expect(request).not.toHaveBeenCalled();
});

it('keeps the focus inside while open and gives it back when closed', () => {
    expect(document.activeElement).toBe(dialog());
    press('Tab', true);
    expect(document.activeElement).toBe(button('Expand modal'));
    press('Tab');
    expect(document.activeElement).toBe(button('en'));

    act(() => opener.focus());
    press('Tab');
    expect(document.activeElement).toBe(button('en'));

    act(() => root.render(null));
    expect(document.activeElement).toBe(opener);
});

it('blocks dismissal and a second submission while it saves, and restores the controls on failure', async () => {
    let answer: (response: Response) => void = () => {};
    request.mockReturnValue(new Promise((resolve) => (answer = resolve)));
    type('title', 'Pier');
    await save();

    expect(button('Save').disabled && button('Cancel').disabled && button('Close').disabled).toBe(true);
    press('Escape');
    const backdrop = document.querySelector('.vue-modal-backdrop')!;
    act(() => {
        backdrop.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }));
        backdrop.dispatchEvent(new MouseEvent('click', { bubbles: true }));
    });
    act(() => {
        dialog()
            .querySelector('form')!
            .dispatchEvent(new Event('submit', { bubbles: true, cancelable: true }));
    });
    expect(onClose).not.toHaveBeenCalled();
    expect(request).toHaveBeenCalledOnce();

    await act(async () => answer(new Response(null, { status: 500 })));
    expect(button('Save').disabled || button('Cancel').disabled || button('Close').disabled).toBe(false);
    expect(control('title').value).toBe('Pier');
    press('Escape');
    expect(onClose).toHaveBeenCalledOnce();
});

it('saves a copy as a new record and names its source', async () => {
    request.mockResolvedValue(Response.json({}));
    act(() =>
        root.render(
            <I18nextProvider i18n={createAdminI18n()}>
                <ModalForm
                    key="copy"
                    form={FORM}
                    url="/create/domains"
                    action="copy"
                    model="Domains"
                    recordTitle="Lake"
                    onSaved={onSaved}
                    onClose={onClose}
                />
            </I18nextProvider>,
        ),
    );
    expect(dialog().querySelector('h5')?.textContent).toBe('COPY - Domains: Lake');
    await save();
    expect(request.mock.calls[0][1]?.method).toBe('POST');
});
