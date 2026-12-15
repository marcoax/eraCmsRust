import { describe, expect, it } from 'vite-plus/test';
import { firstError } from './AdminForm';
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
        rowItem: null,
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
        expect(firstError(FIELDS, LOCALES, { 'secondary.title': 'required' })).toEqual({
            tab: 'content',
            locale: 'it',
            id: 'field-secondary.title',
        });
    });

    it('takes the first refused field in page order, Primary Locale panel before Secondary', () => {
        expect(firstError(FIELDS, LOCALES, { 'secondary.title': 'required', slug: 'taken' })).toEqual({
            tab: 'content',
            locale: 'en',
            id: 'field-slug',
        });
    });

    it('shows the SEO tab when only an SEO field is refused', () => {
        expect(firstError(FIELDS, LOCALES, { 'secondary.seo_title': 'too long' })).toEqual({
            tab: 'seo',
            locale: 'it',
            id: 'field-secondary.seo_title',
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
        const range: FormField = { ...field('date_start', false), kind: 'dateRange', end: 'date_end' };
        expect(firstError([...FIELDS, range], LOCALES, { date_end: 'reversed' })).toEqual({
            tab: 'content',
            locale: null,
            id: 'field-date_end',
        });
    });

    it('focuses the address search of a position refused only on its longitude', () => {
        const position: FormField = { ...field('lat', false), kind: 'coordinates', lng: 'lng' };
        expect(firstError([...FIELDS, position], LOCALES, { lng: 'incomplete' })).toEqual({
            tab: 'content',
            locale: null,
            id: 'field-lat',
        });
    });
});
