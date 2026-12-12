// @vitest-environment jsdom
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { afterEach, expect, it, vi } from 'vite-plus/test';
import { useAdminTooltip, type TooltipSide } from './AdminTooltip';

const LABEL = 'Clear';

function Trigger(props: { side?: TooltipSide }) {
    const { triggerProps, tooltip } = useAdminTooltip(LABEL, { side: props.side });
    return (
        <>
            <button type="button" aria-label={LABEL} {...triggerProps} />
            {tooltip}
        </>
    );
}

const container = document.body.appendChild(document.createElement('div'));
const root = createRoot(container);
afterEach(() => {
    flushSync(() => root.render(null));
    vi.restoreAllMocks();
});

function focusTrigger(side?: TooltipSide, rect = new DOMRect(100, 200, 40, 20)) {
    flushSync(() => root.render(<Trigger side={side} />));
    const button = container.querySelector('button')!;
    button.getBoundingClientRect = () => rect;
    flushSync(() => button.focus());
    return document.querySelector<HTMLElement>('[role="tooltip"]')!;
}

it.each([
    ['top', { left: '120px', top: '191px' }, '-translate-y-full', 'top-full'],
    ['right', { left: '149px', top: '210px' }, '-translate-y-1/2', 'right-full'],
    ['bottom', { left: '120px', top: '229px' }, '-translate-x-1/2', 'bottom-full'],
    ['left', { left: '91px', top: '210px' }, '-translate-x-full', 'left-full'],
] as const)('opens on the %s side with its arrow pointing at the trigger', (side, position, shift, arrow) => {
    const tooltip = focusTrigger(side);
    expect(tooltip.dataset.side).toBe(side);
    expect(tooltip.style.left).toBe(position.left);
    expect(tooltip.style.top).toBe(position.top);
    expect(tooltip.classList).toContain(shift);
    expect(tooltip.querySelector('span')!.classList).toContain(arrow);
});

it('opens at the bottom when no side is given', () => {
    expect(focusTrigger().dataset.side).toBe('bottom');
});

it.each([
    ['left', 'right', 30, 200],
    ['right', 'left', window.innerWidth - 70, 200],
    ['top', 'bottom', 100, 15],
    ['bottom', 'top', 100, window.innerHeight - 35],
] as const)('flips from %s to %s when the body would be clipped', (side, opposite, x, y) => {
    vi.spyOn(HTMLDivElement.prototype, 'getBoundingClientRect').mockReturnValue(new DOMRect(0, 0, 90, 28));
    const tooltip = focusTrigger(side, new DOMRect(x, y, 40, 20));
    expect(tooltip.dataset.side).toBe(opposite);
});

it('shifts the body at a corner while keeping the arrow on the trigger', () => {
    vi.spyOn(HTMLDivElement.prototype, 'getBoundingClientRect').mockReturnValue(new DOMRect(0, 0, 90, 28));
    const tooltip = focusTrigger('top', new DOMRect(0, 0, 40, 20));
    expect(tooltip.dataset.side).toBe('bottom');
    expect(tooltip.style.left).toBe('45px');
    expect(tooltip.querySelector('span')!.style.left).toBe('20px');
});

it('uses a vertical side when neither horizontal side fits', () => {
    vi.spyOn(HTMLDivElement.prototype, 'getBoundingClientRect').mockReturnValue(new DOMRect(0, 0, 180, 28));
    vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(320);
    const tooltip = focusTrigger('left', new DOMRect(140, 50, 40, 20));
    expect(tooltip.dataset.side).toBe('bottom');
});
