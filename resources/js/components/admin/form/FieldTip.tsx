// Port of eraCmsPhp the hint of admin/inputs/label.blade.php: an info icon opening BasePopOver.vue (vue3-popper, shown on
// hover, below the icon, with an arrow), and the same text for screen readers.
import { useState } from 'react';

export default function FieldTip({ id, text }: { id: string; text: string }) {
    const [open, setOpen] = useState(false);

    return (
        <>
            <div className="flex justify-end pe-1">
                <div
                    className="form-label-info relative inline-block"
                    onMouseEnter={() => setOpen(true)}
                    onMouseLeave={() => setOpen(false)}
                >
                    <i className="fa-solid fa-circle-info fa-xl cursor-help text-primary" aria-hidden="true" />
                    {open && (
                        <div
                            aria-hidden="true"
                            className="absolute top-full right-1/2 z-[1100] mt-3 w-max max-w-xs translate-x-1/2 rounded-[6px] bg-[#333333] p-3 text-left text-sm font-normal text-white shadow-[0_6px_30px_-6px_rgba(0,0,0,0.25)]"
                        >
                            {text}
                            <span className="absolute bottom-full left-1/2 -translate-x-1/2 border-x-[5px] border-b-[5px] border-x-transparent border-b-[#333333]" />
                        </div>
                    )}
                </div>
            </div>
            <span id={id} className="sr-only">
                {text}
            </span>
        </>
    );
}
