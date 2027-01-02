# Third-party notices

The [MIT License](LICENSE.md) covers the eraCmsRust source. Third-party components retain their own licenses.

- **CKEditor 5** and the **CKEditor 5 React integration** are used under GPL-2.0-or-later. When redistributing the compiled admin JavaScript that includes CKEditor, distribute it under GPL terms and meet the GPL requirements for notices and corresponding source. [CKEditor 5 licensing](https://ckeditor.com/docs/ckeditor5/latest/getting-started/licensing/license-and-legal.html) · [React integration license](https://github.com/ckeditor/ckeditor5-react/blob/master/LICENSE.md)
- **Font Awesome Free** by Fonticons, Inc. licenses its icons in SVG and JavaScript files under CC BY 4.0, its fonts under SIL OFL 1.1 and its other code under MIT. Preserve the applicable notices when redistributing its assets. [Font Awesome Free license](https://fontawesome.com/license/free)
- **cssparser** and **dtoa-short**, compiled into the server executable through the `ammonia` HTML sanitizer, are under MPL-2.0. When redistributing the executable, tell recipients where to get their source: [cssparser](https://github.com/servo/rust-cssparser) · [dtoa-short](https://github.com/upsuper/dtoa-short)
- **AWS-LC**, compiled into the server executable for TLS through `aws-lc-rs`, combines code under ISC, Apache-2.0, MIT and BSD-3-Clause. Include its [license file](https://github.com/aws/aws-lc/blob/main/LICENSE) when redistributing the executable.

Most other bundled components, such as React, Inertia, FilePond, Cropper.js, flatpickr, SortableJS, i18next and Sonner in the browser assets and Laravel for Rust in the executable, are under MIT, Apache-2.0, ISC, BSD or similar licenses, which also require their notices to be kept. Preserve the notices and license texts shipped with the resolved packages. The [npm lockfile](package-lock.json) and [Cargo lockfile](Cargo.lock) identify the versions used by the build.

[Follow the evaluation of an MIT-licensed rich-text editor.](https://github.com/marcoax/eraCmsRust/issues/406)
