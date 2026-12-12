// Port of eraCmsPhp resources/js/components/admin/AdminTooltip.vue and ui/tooltip/TooltipContent.vue.
import { useLayoutEffect, useRef, useState, type FocusEvent, type PointerEvent } from 'react';
import { createPortal } from 'react-dom';

const DELAY_MS = 300;
const SIDE_OFFSET_PX = 4;
const ARROW_PX = 5;
// Reka adds the arrow height to the side offset, so the arrow tip, not the body, is SIDE_OFFSET_PX from the trigger.
const GAP_PX = SIDE_OFFSET_PX + ARROW_PX;

export type TooltipSide = 'top' | 'right' | 'bottom' | 'left';

type Position = { left: number; top: number };

const CONTENT_CLASS: Record<TooltipSide, string> = {
    top: '-translate-x-1/2 -translate-y-full',
    right: '-translate-y-1/2',
    bottom: '-translate-x-1/2',
    left: '-translate-x-full -translate-y-1/2',
};

const ARROW_CLASS: Record<TooltipSide, string> = {
    top: 'top-full left-1/2 -translate-x-1/2 border-x-[5px] border-t-[5px] border-x-transparent border-t-primary',
    right: 'top-1/2 right-full -translate-y-1/2 border-y-[5px] border-r-[5px] border-y-transparent border-r-primary',
    bottom: 'bottom-full left-1/2 -translate-x-1/2 border-x-[5px] border-b-[5px] border-x-transparent border-b-primary',
    left: 'top-1/2 left-full -translate-y-1/2 border-y-[5px] border-l-[5px] border-y-transparent border-l-primary',
};

/** The point of the trigger's `side` edge the tooltip is anchored to, `GAP_PX` away from it. */
function anchorOf(rect: DOMRect, side: TooltipSide): Position {
    const centerX = rect.left + rect.width / 2;
    const centerY = rect.top + rect.height / 2;
    switch (side) {
        case 'top':
            return { left: centerX, top: rect.top - GAP_PX };
        case 'right':
            return { left: rect.right + GAP_PX, top: centerY };
        case 'bottom':
            return { left: centerX, top: rect.bottom + GAP_PX };
        case 'left':
            return { left: rect.left - GAP_PX, top: centerY };
    }
}

const SIDE_ORDER: Record<TooltipSide, TooltipSide[]> = {
    left: ['left', 'right', 'bottom', 'top'],
    right: ['right', 'left', 'bottom', 'top'],
    top: ['top', 'bottom', 'right', 'left'],
    bottom: ['bottom', 'top', 'right', 'left'],
};

function placement(rect: DOMRect, body: DOMRect, preferred: TooltipSide) {
    const space = {
        left: rect.left - body.width,
        right: window.innerWidth - rect.right - body.width,
        top: rect.top - body.height,
        bottom: window.innerHeight - rect.bottom - body.height,
    };
    const side = SIDE_ORDER[preferred].find((candidate) => space[candidate] >= GAP_PX) ?? preferred;
    const horizontal = side === 'left' || side === 'right';
    const position = anchorOf(rect, side);

    // Keep the arrow over the trigger when the body shifts along the viewport edge.
    const axis = horizontal ? 'top' : 'left';
    const half = (horizontal ? body.height : body.width) / 2;
    const limit = horizontal ? window.innerHeight : window.innerWidth;
    const center = position[axis];
    position[axis] = Math.max(half, Math.min(center, limit - half));
    const arrow = { [axis]: Math.max(ARROW_PX, Math.min(half * 2 - ARROW_PX, half + center - position[axis])) };
    return { position, side, arrow };
}

function Tooltip({ trigger, preferred, text }: { trigger: Element; preferred: TooltipSide; text: string }) {
    const ref = useRef<HTMLDivElement>(null);
    const [layout, setLayout] = useState<ReturnType<typeof placement>>();

    useLayoutEffect(() => {
        function update() {
            setLayout(placement(trigger.getBoundingClientRect(), ref.current!.getBoundingClientRect(), preferred));
        }
        update();
        window.addEventListener('resize', update);
        window.addEventListener('scroll', update, true);
        return () => {
            window.removeEventListener('resize', update);
            window.removeEventListener('scroll', update, true);
        };
    }, [trigger, preferred, text]);

    const side = layout?.side ?? preferred;
    return (
        <div
            ref={ref}
            role="tooltip"
            data-side={side}
            className={`fixed z-[1100] w-max max-w-[min(20rem,100vw)] rounded-md bg-primary px-3 py-1.5 text-xs text-primary-foreground shadow-md ${CONTENT_CLASS[side]}`}
            style={layout?.position}
        >
            {text}
            <span className={`absolute ${ARROW_CLASS[side]}`} style={layout?.arrow} aria-hidden="true" />
        </div>
    );
}

/**
 * A tooltip on one `side` of its trigger (`bottom` unless given, as in PHP): spread `triggerProps` on the trigger
 * and render `tooltip` anywhere. Pointer hover opens it after a delay, keyboard focus at once, as with the reka
 * tooltip of the PHP admin.
 */
export function useAdminTooltip(
    text: string,
    { side = 'bottom', disabled = false }: { side?: TooltipSide; disabled?: boolean } = {},
) {
    const [trigger, setTrigger] = useState<Element | null>(null);
    const timer = useRef<number | undefined>(undefined);

    useLayoutEffect(() => {
        return () => window.clearTimeout(timer.current);
    }, []);

    function hide() {
        window.clearTimeout(timer.current);
        setTrigger(null);
    }

    const triggerProps = disabled
        ? {}
        : {
              onPointerEnter: (event: PointerEvent<HTMLElement>) => {
                  const target = event.currentTarget;
                  timer.current = window.setTimeout(() => setTrigger(target), DELAY_MS);
              },
              onPointerLeave: hide,
              onFocus: (event: FocusEvent<HTMLElement>) => setTrigger(event.currentTarget),
              onBlur: hide,
              onClickCapture: hide,
          };

    const tooltip =
        !disabled && trigger && createPortal(<Tooltip trigger={trigger} preferred={side} text={text} />, document.body);

    return { triggerProps, tooltip };
}
