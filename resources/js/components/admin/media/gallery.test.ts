import { describe, expect, it } from 'vite-plus/test';
import { humanSize, inOrder, moveVisible } from './gallery';

describe('the gallery order', () => {
    it('keeps hidden media in their places', () => {
        expect(moveVisible([1, 2, 3, 4], [1, 3, 4], 2, 0)).toEqual([4, 2, 1, 3]);
    });

    it('leaves media the saved order does not name at the end', () => {
        expect(inOrder([{ id: 3 }, { id: 1 }, { id: 2 }], [1, 2]).map((item) => item.id)).toEqual([1, 2, 3]);
    });

    it('writes sizes in the largest unit that fits', () => {
        expect([humanSize(900), humanSize(1536)]).toEqual(['900 B', '1.5 KB']);
    });
});
