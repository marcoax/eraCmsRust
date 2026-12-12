// @vitest-environment jsdom
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { afterEach, expect, it } from 'vite-plus/test';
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
afterEach(() => flushSync(() => root.render(null)));

function focusTrigger(side?: TooltipSide) {
    flushSync(() => root.render(<Trigger side={side} />));
    const button = container.querySelector('button')!;
    button.getBoundingClientRect = () => new DOMRect(100, 200, 40, 20);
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
