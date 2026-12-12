// Port of eraCmsPhp resources/js/components/admin/AdminTooltip.vue and ui/tooltip/TooltipContent.vue.
import { useRef, useState, type FocusEvent, type PointerEvent } from 'react';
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

/**
 * A tooltip on one `side` of its trigger (`bottom` unless given, as in PHP): spread `triggerProps` on the trigger
 * and render `tooltip` anywhere. Pointer hover opens it after a delay, keyboard focus at once, as with the reka
 * tooltip of the PHP admin.
 */
export function useAdminTooltip(
    text: string,
    { side = 'bottom', disabled = false }: { side?: TooltipSide; disabled?: boolean } = {},
) {
    const [position, setPosition] = useState<Position | null>(null);
    const timer = useRef<number | undefined>(undefined);

    function show(trigger: Element) {
        setPosition(anchorOf(trigger.getBoundingClientRect(), side));
    }

    function hide() {
        window.clearTimeout(timer.current);
        setPosition(null);
    }

    const triggerProps = disabled
        ? {}
        : {
              onPointerEnter: (event: PointerEvent<HTMLElement>) => {
                  const trigger = event.currentTarget;
                  timer.current = window.setTimeout(() => show(trigger), DELAY_MS);
              },
              onPointerLeave: hide,
              onFocus: (event: FocusEvent<HTMLElement>) => show(event.currentTarget),
              onBlur: hide,
              onClick: hide,
          };

    const tooltip =
        !disabled &&
        position &&
        createPortal(
            <div
                role="tooltip"
                data-side={side}
                className={`fixed z-[1100] max-w-xs rounded-md bg-primary px-3 py-1.5 text-xs text-primary-foreground shadow-md ${CONTENT_CLASS[side]}`}
                style={position}
            >
                {text}
                <span className={`absolute ${ARROW_CLASS[side]}`} aria-hidden="true" />
            </div>,
            document.body,
        );

    return { triggerProps, tooltip };
}
