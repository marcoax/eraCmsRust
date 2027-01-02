# Screenshots

An agent takes the screenshots of the documentation by following this recipe, and the maintainer approves them in the pull request. There is no capture script. An image belongs on a page only where it adds to the text.

## Format

- WebP, from a 1440×900 window at double density (2880×1800). A single field or dialog may be cropped, at the same density.
- Light theme only, also for readers of the dark site.
- Admin in English, Dummy content, fictional users. No browser chrome, local addresses, personal information or developer tools.

## Prepare the installation

Use a disposable database with the Dummy profile and the development accounts, as the `running-the-app` skill describes under "Prepare the database". Check that the admin language of the account is English.

## Images

Paths are relative to `docs/`. "magutti.com" marks the images the product page keeps a copy of.

| File | Screen | State to show | Used by | magutti.com |
| --- | --- | --- | --- | --- |
| `images/dashboard.webp` | Dashboard | Search box, group buttons and a card with an item count for each section | Installation, Product tour, README | yes |
| `images/news-list.webp` | News list | Filters by date, title and tag; Active switch and Sort field on each row | Product tour, README | yes |
| `images/pages-new.webp` | New page | Empty Content tab with the EN and IT switch | Product tour | no |
| `images/pages-editor.webp` | Edit the page About eraCmsRust | Content tab with the EN and IT switch, title, slug and description | Languages and translations, Product tour, README | yes |
| `images/pages-media.webp` | Edit the page About eraCmsRust | Media tab: media type, upload area, two gallery images and a PDF | Product tour, README | yes |
| `images/pages-seo.webp` | Edit the page About eraCmsRust | SEO tab in English with an example title and description, their counters, and the switch that hides the page off | Product tour, README | yes |
| `images/settings-modal.webp` | Settings list | Dialog of `MENU_TYPE` in the `website` domain | Configuration, Product tour | no |
| `images/admin-roles.webp` | Admins list | Dialog of `operator@example.com` with the Role menu open | Product tour | no |
| `images/website-home.webp` | Public homepage in English | First slide, language switch, menu button and welcome section. Taller than the window (2880×2208) | Product tour | no |
| `images/website-languages.webp` | Public contact page | English and Italian side by side (2880×1280) | Languages and translations | no |
| `images/events-video.webp` | Frame of the walkthrough video | The request typed in Claude Code, with its caption (1920×1080) | Full example: Events, README | no |
| `walkthroughs/images/events-list.webp` | Events list of the walkthrough | Two events matching the date range filter | Full example: Events | no |
| `walkthroughs/images/events-form-refused.webp` | New event | Required errors on title and event date | Full example: Events | no |
| `walkthroughs/images/events-form-edit.webp` | Edit the event Autumn Book Fair | One panel for each language | Full example: Events | no |

The Events images come from the section built in the walkthrough, which the repository does not include: redo them only in a checkout where that section exists.

## When to capture again

- In the pull request that visibly changes a screen listed here. Visible means the image contradicts the text or the admin: a field, button or menu item added, removed or moved. Small color or spacing differences and the version number do not count.
- Before every release, compare the images with the admin and redo the ones that were missed.
- CI does not check the images.

A new image gets its row in the same pull request.

## Copies on magutti.com

At every release, if one of the images marked "yes" changed, whoever makes the release, or an agent on request, opens a pull request for the magutti.com product page with the new files under the same names. Nothing is copied between releases.
