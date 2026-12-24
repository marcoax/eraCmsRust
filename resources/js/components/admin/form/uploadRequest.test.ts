import type { TFunction } from 'i18next';
import { describe, expect, it } from 'vite-plus/test';
import { uploadRefusal, uploadServerError } from './uploadRequest';

const t = ((key: string) => key) as TFunction<'admin'>;

describe('the upload refusal', () => {
    it('prefers the file error and falls back to another field error', () => {
        expect(uploadServerError({ errors: { category: ['media.unknownCategory'] } })).toBe('media.unknownCategory');
        expect(uploadServerError({ errors: { file: ['media.tooLarge'], category: ['media.unknownCategory'] } })).toBe(
            'media.tooLarge',
        );
    });

    it('translates a stale category refusal', () => {
        expect(uploadRefusal(t, 'media.unknownCategory', { extensions: ['jpg'], maxKilobytes: 2048 })).toBe(
            'media.unknownCategory',
        );
    });
});
