// @vitest-environment jsdom
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { I18nextProvider } from 'react-i18next';
import { createAdminI18n } from '../../../i18n/admin';
import { describe, expect, it } from 'vite-plus/test';
import AdminForm, { firstError } from './AdminForm';
import type { FormField, FormTab } from './types';

function field(key: string, perLocale: boolean, tab: FormTab = 'content'): FormField {
    return {
        key,
        kind: 'input',
        label: `field.${key}`,
        required: false,
        perLocale,
        width: null,
        modalWidth: null,
        tab,
    };
}

const FIELDS = [
    field('parent_id', false),
    field('title', true),
    field('slug', true),
    field('is_active', false),
    field('seo_title', true, 'seo'),
];
const LOCALES = ['en', 'it'];

describe('firstError', () => {
    it('opens the Secondary Locale panel holding a refused secondary field', () => {
        expect(firstError(FIELDS, LOCALES, { 'secondary.it.title': 'required' })).toEqual({
            tab: 'content',
            locale: 'it',
            id: 'field-secondary.it.title',
        });
    });
    it('opens the panel of the refused locale among several Secondary Locales', () => {
        expect(
            firstError(FIELDS, ['en', 'it', 'fr'], {
                'secondary.fr.title': 'required',
            }),
        ).toEqual({
            tab: 'content',
            locale: 'fr',
            id: 'field-secondary.fr.title',
        });
    });

    it('takes the first refused field in page order, Primary Locale panel before Secondary', () => {
        expect(
            firstError(FIELDS, LOCALES, {
                'secondary.it.title': 'required',
                slug: 'taken',
            }),
        ).toEqual({
            tab: 'content',
            locale: 'en',
            id: 'field-slug',
        });
    });

    it('shows the SEO tab when only an SEO field is refused', () => {
        expect(firstError(FIELDS, LOCALES, { 'secondary.it.seo_title': 'too long' })).toEqual({
            tab: 'seo',
            locale: 'it',
            id: 'field-secondary.it.seo_title',
        });
    });

    it('opens no panel for a field outside them, or with a single Website Locale', () => {
        expect(firstError(FIELDS, LOCALES, { is_active: 'invalid' })).toEqual({
            tab: 'content',
            locale: null,
            id: 'field-is_active',
        });
        expect(firstError(FIELDS, ['en'], { title: 'required' })).toEqual({
            tab: 'content',
            locale: null,
            id: 'field-title',
        });
    });

    it('focuses the end date of a range refused only on its end', () => {
        const range: FormField = {
            ...field('date_start', false),
            kind: 'dateRange',
            end: 'date_end',
        };
        expect(firstError([...FIELDS, range], LOCALES, { date_end: 'reversed' })).toEqual({
            tab: 'content',
            locale: null,
            id: 'field-date_end',
        });
    });

    it('focuses the address search of a position refused only on its longitude', () => {
        const position: FormField = {
            ...field('lat', false),
            kind: 'coordinates',
            lng: 'lng',
        };
        expect(firstError([...FIELDS, position], LOCALES, { lng: 'incomplete' })).toEqual({
            tab: 'content',
            locale: null,
            id: 'field-lat',
        });
    });
});

function renderForm(fields: FormField[], values: Record<string, string> = {}, errors: Record<string, string> = {}) {
    const form = createElement(AdminForm, {
        tab: 'content',
        fields,
        values,
        errors,
        locales: ['en'],
        active: 'en',
        onLocaleChange: () => {},
        onChange: () => {},
    });
    const container = document.createElement('div');
    container.innerHTML = renderToStaticMarkup(createElement(I18nextProvider, { i18n: createAdminI18n() }, form));
    return container;
}

describe('explicit rows', () => {
    it('spans the entire cell including label, hint, input and error', () => {
        const name = {
            ...field('name', false),
            row: 0,
            span: 6,
            extraMsg: 'field.datePickerTip',
        };
        const other = { ...field('display_name', false), row: 0, span: 6 };
        const form = renderForm([name, other], {}, { name: 'Invalid name' });
        const cells = form.querySelectorAll<HTMLElement>('.cssRow > div');
        expect(cells).toHaveLength(2);
        expect(cells[0].style.getPropertyValue('--span')).toBe('6');
        expect(cells[0].querySelector('label[for="field-name"] .extraMsg')).not.toBeNull();
        expect(cells[0].querySelector('#field-name')?.getAttribute('aria-describedby')).toBe('name-error');
        expect(cells[0].querySelector('#name-error')?.textContent).toBe('Invalid name');
        expect(cells[1].querySelector('#field-display_name')).not.toBeNull();
    });

    it('keeps neighbouring rows separate when their boundary cells are hidden', () => {
        const cells = [0, 0, 2, 2].map((row, i) => ({
            ...field(String(i), false),
            row,
            span: 6,
        }));
        const form = renderForm([cells[0], cells[3]]);
        expect(form.querySelectorAll('.cssRow')).toHaveLength(2);
    });
});

it('populates each pair and places errors by its own second key', () => {
    const fields: FormField[] = [
        {
            ...field('booking_date_start', false),
            kind: 'dateRange',
            end: 'booking_date_end',
            endLabel: 'field.dateEnd',
        },
        {
            ...field('valid_from', false),
            kind: 'dateRange',
            end: 'valid_until',
            endLabel: 'field.dateEnd',
        },
        {
            ...field('departure_lat', false),
            kind: 'coordinates',
            lng: 'departure_lng',
        },
        { ...field('north', false), kind: 'coordinates', lng: 'east' },
    ];
    const form = renderForm(
        fields,
        {
            booking_date_start: '01-01-2027',
            booking_date_end: '02-01-2027',
            valid_from: '01-04-2027',
            valid_until: '31-03-2027',
            departure_lat: '45',
            departure_lng: '8',
            north: '40',
            east: '181',
        },
        { valid_until: 'Reversed', east: 'Out of range' },
    );
    expect(form.querySelector<HTMLInputElement>('#field-booking_date_end')?.value).toBe('02-01-2027');
    const end = form.querySelector<HTMLInputElement>('#field-valid_until');
    expect(end?.value).toBe('31-03-2027');
    expect(end?.getAttribute('aria-describedby')).toBe('valid_until-error');
    const maps = form.querySelectorAll('[role="group"]');
    expect(maps[0].textContent).toContain('45, 8');
    expect(maps[0].textContent).not.toContain('Out of range');
    expect(maps[1].textContent).toContain('40, 181');
    expect(maps[1].querySelector('#east-error')?.textContent).toBe('Out of range');
});
