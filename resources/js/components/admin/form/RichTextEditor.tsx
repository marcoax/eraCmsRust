// CKEditor 5 with the toolbar of the eraCms PHP Article page (admin/cms.js TinyMCE `toolbar`), loaded by RichTextField.
import { CKEditor } from '@ckeditor/ckeditor5-react';
import {
    AutoLink,
    Bold,
    ClassicEditor,
    Essentials,
    Heading,
    Indent,
    Italic,
    Link,
    List,
    Paragraph,
    SourceEditing,
    type EditorConfig,
} from 'ckeditor5';
import 'ckeditor5/ckeditor5.css';
import { useEffect, useMemo, useState } from 'react';
import { text, type FieldProps } from './types';

/** `undo redo | styleselect | bold italic | bullist numlist outdent indent | link | code`; PHP's `insertfile` and
 * `pagebreak` have no counterpart here: uploads come with Media, and the sanitizer drops a page break's markup. */
const TOOLBAR = [
    'undo',
    'redo',
    '|',
    'heading',
    '|',
    'bold',
    'italic',
    '|',
    'bulletedList',
    'numberedList',
    'outdent',
    'indent',
    '|',
    'link',
    '|',
    'sourceEditing',
];

const PLUGINS = [Essentials, Paragraph, Heading, Bold, Italic, List, Indent, Link, AutoLink, SourceEditing];

export default function RichTextEditor({
    id,
    labelId,
    label,
    value,
    onChange,
    required,
    invalid,
    errorId,
}: FieldProps) {
    const [editor, setEditor] = useState<ClassicEditor | null>(null);
    // The editor reads its configuration once, when it is created.
    const config = useMemo<EditorConfig>(
        () => ({
            licenseKey: 'GPL',
            plugins: PLUGINS,
            toolbar: { items: TOOLBAR, shouldNotGroupWhenFull: true },
            root: { label },
        }),
        [label],
    );

    // The editing area stands for the field: it carries the field id, so the page can focus it on an error.
    useEffect(() => {
        if (!editor) return;
        editor.editing.view.change((writer) => {
            const root = editor.editing.view.document.getRoot();
            if (!root) return;
            writer.setAttribute('id', id, root);
            writer.setAttribute('aria-required', String(required), root);
            writer.setAttribute('aria-invalid', String(invalid), root);
            if (errorId) writer.setAttribute('aria-describedby', errorId, root);
            else writer.removeAttribute('aria-describedby', root);
        });
    }, [editor, id, required, invalid, errorId]);

    // As in PHP, the field label is not a `<label for>` target: a click on it focuses the editor.
    useEffect(() => {
        const caption = document.getElementById(labelId);
        if (!editor || !caption) return;
        const focus = () => editor.editing.view.focus();
        caption.addEventListener('click', focus);
        return () => caption.removeEventListener('click', focus);
    }, [editor, labelId]);

    return (
        <CKEditor
            editor={ClassicEditor}
            config={config}
            data={text(value)}
            onReady={setEditor}
            onAfterDestroy={() => setEditor(null)}
            onChange={(_event, changed) => onChange(changed.getData())}
        />
    );
}
