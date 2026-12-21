import { describe, expect, it } from 'vitest';
import { dropzoneLabel, fileSize } from './SavedFile';

describe('fileSize', () => {
    it('shows whole megabytes and keeps any other limit in kilobytes', () => {
        expect(fileSize(2048)).toBe('2 MB');
        expect(fileSize(10240)).toBe('10 MB');
        expect(fileSize(1000)).toBe('1000 KB');
    });
});

describe('dropzoneLabel', () => {
    it('lists the size limit after the accepted types', () => {
        expect(dropzoneLabel('Drop', 'browse', ['png'], 'fa-cloud-arrow-up', 'max 1000 KB')).toContain(
            'png · max 1000 KB',
        );
    });

    it('lists only the types without a limit', () => {
        expect(dropzoneLabel('Drop', 'browse', ['jpeg', 'png'], 'fa-crop-simple')).toContain('>jpeg · png</span>');
    });
});
